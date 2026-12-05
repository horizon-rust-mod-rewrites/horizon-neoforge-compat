//! Exact-baseline extensible-enum equality task, not enum extension.
//! The local inventory must come from the actual host, never copied from the peer.
//! No global default, class loading, enum mutation or game semantics.
//!
//! Wire layout is the NeoForge 21.1.248 `ExtensibleEnumDataPayload` collection of
//! `CheckExtensibleEnums.EnumEntry`: class name `S`, `NetworkCheck` name `S`,
//! optional `ExtensionData` (`V` vanilla, `V` total, list of added constant `S`).
//! The ack is a unit codec (zero bytes). Bounds and a few malformed shapes are
//! stricter than Java; rejecting input never skips the task.
use crate::{
    codec::{Id, Phase, Reader, Writer, MAX_BODY, MAX_STRING},
    negotiation::{Direction, Registration},
    Error, Result,
};
use std::collections::{BTreeMap, BTreeSet};

pub const DATA_CHANNEL: &str = "neoforge:extensible_enum_data";
pub const ACK_CHANNEL: &str = "neoforge:extensible_enum_ack";
/// Local cap on classes in one payload. Not a NeoForge limit.
pub const MAX_ENUMS: usize = 256;
/// Local cap on added constants of one class. Not a NeoForge limit.
pub const MAX_ADDED: usize = 256;
/// Local cap on each of `vanillaCount` and `totalCount`.
pub const MAX_ENUM_CONSTANTS: i32 = 4_096;

/// `NetworkedEnum.NetworkCheck` names, encoded with `STRING_UTF8` then `valueOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkCheck {
    Clientbound,
    Serverbound,
    Bidirectional,
}
impl NetworkCheck {
    fn as_str(self) -> &'static str {
        match self {
            Self::Clientbound => "CLIENTBOUND",
            Self::Serverbound => "SERVERBOUND",
            Self::Bidirectional => "BIDIRECTIONAL",
        }
    }
    fn parse(name: &str) -> Result<Self> {
        match name {
            "CLIENTBOUND" => Ok(Self::Clientbound),
            "SERVERBOUND" => Ok(Self::Serverbound),
            "BIDIRECTIONAL" => Ok(Self::Bidirectional),
            _ => Err(Error::Invalid("extensible enum network check")),
        }
    }
}

/// Added constants only, in declaration order. Length is `total - vanilla`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionData {
    pub vanilla_count: u32,
    pub total_count: u32,
    pub entries: Vec<String>,
}

/// One networked enum class. Absence of `data` is Java's not-extended entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumEntry {
    pub network_check: NetworkCheck,
    pub data: Option<ExtensionData>,
}

/// Class-name keyed inventory. Wire order is not significant; encoding is sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensibleEnumData {
    pub entries: BTreeMap<String, EnumEntry>,
}
impl ExtensibleEnumData {
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader::new(bytes)?;
        let count = r.count(MAX_ENUMS)?;
        let mut entries = BTreeMap::new();
        for _ in 0..count {
            let class_name = parse_class_name(r.string(MAX_STRING)?)?;
            let network_check = NetworkCheck::parse(&r.string(MAX_STRING)?)?;
            let data = match r.byte()? {
                0 => None,
                1 => Some(decode_extension(&mut r)?),
                _ => return Err(Error::Invalid("extensible enum optional")),
            };
            if entries
                .insert(
                    class_name.clone(),
                    EnumEntry {
                        network_check,
                        data,
                    },
                )
                .is_some()
            {
                return Err(Error::Duplicate(class_name));
            }
        }
        r.finish()?;
        Ok(Self { entries })
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = Writer::new();
        w.count(self.entries.len(), MAX_ENUMS)?;
        for (class_name, entry) in &self.entries {
            parse_class_name(class_name.clone())?;
            w.string(class_name, MAX_STRING)?;
            w.string(entry.network_check.as_str(), MAX_STRING)?;
            match &entry.data {
                None => w.byte(0)?,
                Some(data) => {
                    validate_extension(data)?;
                    w.byte(1)?;
                    w.varint(data.vanilla_count as i32)?;
                    w.varint(data.total_count as i32)?;
                    w.count(data.entries.len(), MAX_ADDED)?;
                    for name in &data.entries {
                        parse_constant(name)?;
                        w.string(name, MAX_STRING)?;
                    }
                }
            }
        }
        Ok(w.finish())
    }
}

/// Java `CheckExtensibleEnums.handleClientboundPayload`, as a boolean.
/// Unextended classes may be missing on either side. Network checks are compared
/// only once at least one side is extended. Added names are order-sensitive.
/// This is not permission to finish configuration.
pub fn agrees(local: &BTreeMap<String, EnumEntry>, remote: &BTreeMap<String, EnumEntry>) -> bool {
    let mut names = BTreeSet::new();
    names.extend(local.keys().cloned());
    names.extend(remote.keys().cloned());
    for name in names {
        let local_entry = local.get(&name);
        let remote_entry = remote.get(&name);
        let local_extended = local_entry.is_some_and(|entry| entry.data.is_some());
        let remote_extended = remote_entry.is_some_and(|entry| entry.data.is_some());
        if (local_entry.is_none() && remote_extended) || (remote_entry.is_none() && local_extended)
        {
            return false;
        }
        if !local_extended && !remote_extended {
            continue;
        }
        let (Some(local_entry), Some(remote_entry)) = (local_entry, remote_entry) else {
            return false;
        };
        if local_entry.network_check != remote_entry.network_check
            || local_extended != remote_extended
        {
            return false;
        }
        let (Some(local_data), Some(remote_data)) = (&local_entry.data, &remote_entry.data) else {
            return false;
        };
        if local_data != remote_data {
            return false;
        }
    }
    true
}

/// Unit codec under strict complete-payload framing. Not an acknowledgment sender.
pub fn validate_ack(bytes: &[u8]) -> Result<()> {
    Reader::new(bytes)?.finish()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    AwaitData,
    Checked,
    Failed,
    Closed,
}

/// A successful comparison permits only this task's empty acknowledgment.
/// The host attests that `local` is its complete networked-enum inventory.
/// An empty map is an explicit host assertion, never an inferred fallback.
/// Discard the task on epoch end and on failed ack transport.
pub struct ExtensibleEnumTask {
    local: BTreeMap<String, EnumEntry>,
    state: State,
}
impl ExtensibleEnumTask {
    pub fn new(local: BTreeMap<String, EnumEntry>) -> Result<Self> {
        ExtensibleEnumData {
            entries: local.clone(),
        }
        .encode()?;
        Ok(Self {
            local,
            state: State::AwaitData,
        })
    }
    pub fn state(&self) -> State {
        self.state
    }
    /// Called only after server-selected inbound and outbound channels are active.
    /// Duplicate delivery is refused. Errors are terminal and clear the inventory.
    pub fn receive(&mut self, body: &[u8]) -> Result<Vec<u8>> {
        if self.state != State::AwaitData {
            self.fail();
            return Err(Error::State("extensible enum task ordering"));
        }
        self.state = State::Failed;
        match ExtensibleEnumData::decode(body) {
            Ok(remote) if agrees(&self.local, &remote.entries) => {
                self.state = State::Checked;
                Ok(Vec::new())
            }
            Ok(_) => {
                self.fail();
                Err(Error::Invalid("extensible enum inventory mismatch"))
            }
            Err(error) => {
                self.fail();
                Err(error)
            }
        }
    }
    pub fn fail(&mut self) {
        self.local.clear();
        self.state = State::Failed;
    }
    pub fn close(&mut self) {
        self.local.clear();
        self.state = State::Closed;
    }
}

/// Real wire validators for Loader's private task-backed offers.
pub(crate) fn registrations() -> Result<Vec<Registration>> {
    fn validate_data(body: &[u8]) -> Result<()> {
        ExtensibleEnumData::decode(body).map(|_| ())
    }
    Ok(vec![
        Registration {
            phase: Phase::Configuration,
            id: Id::parse(DATA_CHANNEL)?,
            version: "1".into(),
            direction: Direction::Clientbound,
            optional: true,
            max_body: MAX_BODY,
            receive: Some(validate_data),
            validate_send: None,
        },
        Registration {
            phase: Phase::Configuration,
            id: Id::parse(ACK_CHANNEL)?,
            version: "1".into(),
            direction: Direction::Serverbound,
            optional: true,
            max_body: 0,
            receive: None,
            validate_send: Some(validate_ack),
        },
    ])
}

fn decode_extension(r: &mut Reader<'_>) -> Result<ExtensionData> {
    let vanilla = bounded_count(r.varint()?)?;
    let total = bounded_count(r.varint()?)?;
    if total < vanilla {
        return Err(Error::Invalid("extensible enum counts"));
    }
    let added = (total - vanilla) as usize;
    if added > MAX_ADDED {
        return Err(Error::Limit("enum constants"));
    }
    let count = r.count(added)?;
    if count != added {
        return Err(Error::Invalid("extensible enum entry length"));
    }
    let mut entries = Vec::with_capacity(count);
    let mut seen = BTreeSet::new();
    for _ in 0..count {
        let name = parse_constant(&r.string(MAX_STRING)?)?;
        if !seen.insert(name.clone()) {
            return Err(Error::Duplicate(name));
        }
        entries.push(name);
    }
    Ok(ExtensionData {
        vanilla_count: vanilla,
        total_count: total,
        entries,
    })
}

fn validate_extension(data: &ExtensionData) -> Result<()> {
    if data.vanilla_count > MAX_ENUM_CONSTANTS as u32
        || data.total_count > MAX_ENUM_CONSTANTS as u32
        || data.total_count < data.vanilla_count
    {
        return Err(Error::Invalid("extensible enum counts"));
    }
    let added = (data.total_count - data.vanilla_count) as usize;
    if added > MAX_ADDED || data.entries.len() != added {
        return Err(Error::Invalid("extensible enum entry length"));
    }
    let mut seen = BTreeSet::new();
    for name in &data.entries {
        parse_constant(name)?;
        if !seen.insert(name.clone()) {
            return Err(Error::Duplicate(name.clone()));
        }
    }
    Ok(())
}

fn bounded_count(value: i32) -> Result<u32> {
    if !(0..=MAX_ENUM_CONSTANTS).contains(&value) {
        Err(Error::Limit("enum constants"))
    } else {
        Ok(value as u32)
    }
}

fn parse_class_name(name: String) -> Result<String> {
    if name.is_empty() || name.len() > MAX_STRING {
        return Err(Error::Limit("enum class"));
    }
    if name.split('.').all(valid_segment) {
        Ok(name)
    } else {
        Err(Error::Invalid("extensible enum class name"))
    }
}

fn parse_constant(name: &str) -> Result<String> {
    if name.is_empty() || name.len() > MAX_STRING || !valid_segment(name) {
        return Err(Error::Invalid("extensible enum constant"));
    }
    Ok(name.to_owned())
}

fn valid_segment(segment: &str) -> bool {
    let bytes = segment.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    (bytes[0].is_ascii_alphabetic() || bytes[0] == b'_' || bytes[0] == b'$')
        && bytes[1..]
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'$')
}

/// Test profile ONLY: the networked extensible-enum inventory of a stock
/// NeoForge 21.1.248 client (minecraft + neoforge mod files, nothing extended).
///
/// Derived from the pinned public artifacts by
/// `provenance/derive_enum_inventory.py`; the record, artifact and patch hashes
/// and the exact wire body are in
/// `provenance/extensible-enum-inventory-21.1.248.json`. It is compiled only
/// with the off-by-default `test-profile` Cargo feature, so a production build
/// cannot select it. It is not a scan of a Horizon host, and it does not load,
/// extend or give meaning to any enum.
#[cfg(feature = "test-profile")]
pub mod test_profile {
    use super::{EnumEntry, NetworkCheck};
    use std::collections::BTreeMap;

    /// SHA-256 of `neoforge-21.1.248-userdev.jar` (matches the publisher's `.sha256`).
    pub const USERDEV_SHA256: &str =
        "9278d08154a82927391ed5257481f56d6d0fcb147822c6a79ec9b5129799e79a";
    /// SHA-256 of the encoded `ExtensibleEnumDataPayload` body of this inventory.
    pub const WIRE_BODY_SHA256: &str =
        "cdc55759ccf8c6a76b3d53e386d522a1ce60192245e8f47cc98f6b7405507515";

    /// `Class.getName()` and `@NetworkedEnum` check of every `IExtensibleEnum`
    /// the userdev patches annotate, sorted by class name. NeoForge's own
    /// sources annotate none; nothing here comes from the peer.
    pub const STOCK_NETWORKED_ENUMS: &[(&str, NetworkCheck)] = &[
        (
            "net.minecraft.world.damagesource.DamageEffects",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.damagesource.DamageScaling",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.damagesource.DeathMessageType",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.entity.vehicle.Boat$Type",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.inventory.RecipeBookType",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.item.ItemDisplayContext",
            NetworkCheck::Clientbound,
        ),
        (
            "net.minecraft.world.item.Rarity",
            NetworkCheck::Bidirectional,
        ),
        (
            "net.minecraft.world.item.component.FireworkExplosion$Shape",
            NetworkCheck::Bidirectional,
        ),
        (
            "net.minecraft.world.level.biome.BiomeSpecialEffects$GrassColorModifier",
            NetworkCheck::Clientbound,
        ),
    ];

    /// The stock inventory as the task's local map: every class unextended.
    pub fn stock_inventory() -> BTreeMap<String, EnumEntry> {
        STOCK_NETWORKED_ENUMS
            .iter()
            .map(|(class_name, network_check)| {
                (
                    (*class_name).to_owned(),
                    EnumEntry {
                        network_check: *network_check,
                        data: None,
                    },
                )
            })
            .collect()
    }
}
