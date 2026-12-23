# Licensing facts for the Sunrise port

This page records licensing terms and provenance facts. It is not legal advice.

| Material | Revision | Licence stated there |
| --- | --- | --- |
| [Sunrise](https://github.com/sunrise-org/sunrise) | `dca5dfb078b2274d7c4fbae886736a347d5dfae9` | PolyForm Shield 1.0.0 with the Sunrise Additional Terms 1.0 (`LICENSE`), except what the next two rows name |
| Sunrise code already present at `de8b4e2526df9d7f611515b78123a26a3914176f` | that commit | MIT (`LICENSES/MIT-Horizon.txt`), or for third-party parts the licence in `THIRD_PARTY_NOTICES.md` |
| Code Sunrise imported later | listed in its `LICENSES/IMPORTS` | the licence listed there |
| [Horizon](https://github.com/rdbtCVS/horizon) | `ae632edf48f6cae3ba52a5c81523ec712488c9cc` | LGPL-3.0-or-later (`LICENSE`, `Cargo.toml`) |
| Horizon up to that same earlier commit | `de8b4e2526df9d7f611515b78123a26a3914176f` | MIT (`LICENSE`, `Cargo.toml`) |
| This repository's original NeoForge integration layer (ported from `../horizon-early-configuration.patch`) | this repository | **MIT OR LGPL-3.0-or-later** ([../NOTICE.md](../NOTICE.md)) |
| The Python scripts in this directory | this repository | MIT ([../../LICENSE](../../LICENSE)) |

`sunrise-neoforge.patch` contains Sunrise context lines, modifications to Sunrise files,
code ported from Horizon at `ae632edf`, and the NeoForge integration layer ported from
`../horizon-early-configuration.patch`. The scripts' MIT licence does not extend to
upstream Sunrise or Horizon code.

## Licensing status

1. **This repository's NeoForge integration layer (resolved — MIT grant):**
   The copyright holders of this repository's original NeoForge integration additions
   (ported from `../horizon-early-configuration.patch`, including `early_configuration*`,
   `launcher_runtime*`, `ordered_owner*`, `connection_ledger*`, `queued_writer/*_tests.rs`,
   and the NeoForge hooks written in this repository) explicitly offer those additions under
   the **MIT license** (dual-licensed `MIT OR LGPL-3.0-or-later`; see [../NOTICE.md](../NOTICE.md)).
   Ported files in `sunrise-neoforge.patch` retain their copied `SPDX-License-Identifier:
   LGPL-3.0-or-later` lines unchanged so patch bytes are not altered, and are covered by
   this MIT grant when used in the Sunrise port.

2. **Sunrise modifications and fork terms (PolyForm Shield 1.0.0 + Sunrise Additional Terms 1.0):**
   In accordance with Section 3a (Free forks) of Sunrise's `LICENSE`, the Sunrise context
   and modifications to Sunrise files in `sunrise-neoforge.patch` are offered under
   **PolyForm Shield 1.0.0 with the Sunrise Additional Terms 1.0**:
   <https://github.com/sunrise-org/sunrise/blob/dca5dfb078b2274d7c4fbae886736a347d5dfae9/LICENSE>

   Required Notice: Copyright The Sunrise contributors (https://github.com/sunrise-org/sunrise)

3. **Remaining upstream Horizon post-MIT hunks (third-party copyright):**
   Most of the 1.21.1 adapter in `sunrise-neoforge.patch` comes from Horizon's MIT era
   (`de8b4e2526`), which is already MIT in Sunrise. The only remaining LGPL-3.0-or-later
   code is the small set of post-`de8b4e2526` upstream Horizon adapter hunks listed file by
   file in [PROVENANCE.md](PROVENANCE.md) (principally `adapter/splash_sound.rs` and the
   specific lines noted there). Because this repository does not hold copyright to upstream
   Horizon contributors' post-MIT changes, those hunks remain LGPL-3.0-or-later unless their
   Horizon copyright holders also offer them under MIT or those hunks are removed/replaced
   in a separate code change.

4. **Upstream Sunrise contribution rule:**
   Sunrise's `CONTRIBUTING.md` at the pinned commit lists LGPL code among the sources its
   contributors may not read, copy or adapt. Do not offer this patch to `sunrise-org/sunrise`
   as an upstream contribution.

No endorsement by the Sunrise or Horizon projects is implied. No Minecraft or NeoForge
source, binaries or assets are included.
