use horizon_neoforge_compat::{
    codec::{Id, Phase},
    component::{Component, Content, NbtSource, MAX_COMPONENT_DEPTH, MAX_COMPONENT_NODES},
    setup_failure::{DiagnosticContext, NbtData, SetupFailure},
    Error,
};

fn vi(mut n: u32) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let b = (n & 127) as u8;
        n >>= 7;
        out.push(if n == 0 { b } else { b | 128 });
        if n == 0 {
            return out;
        }
    }
}
fn utf(raw: &[u8]) -> Vec<u8> {
    let mut out = (raw.len() as u16).to_be_bytes().to_vec();
    out.extend(raw);
    out
}
fn string(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![8];
    out.extend(utf(raw));
    out
}
fn byte(value: u8) -> Vec<u8> {
    vec![1, value]
}
fn named(name: &[u8], tag: &[u8]) -> Vec<u8> {
    let mut out = vec![tag[0]];
    out.extend(utf(name));
    out.extend(&tag[1..]);
    out
}
fn compound(entries: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![10];
    for (key, tag) in entries {
        out.extend(named(key, tag));
    }
    out.push(0);
    out
}
/// A list tag: element type byte, signed i32 count, then each element's payload
/// (without its own leading type byte, which the element type supplies once).
fn list(element_type: u8, payloads: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![9, element_type];
    out.extend((payloads.len() as i32).to_be_bytes());
    for payload in payloads {
        out.extend(payload);
    }
    out
}
fn body(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = vi(entries.len() as u32);
    for (id, tag) in entries {
        out.extend(vi(id.len() as u32));
        out.extend(id.as_bytes());
        out.extend(tag);
    }
    out
}
fn one(tag: Vec<u8>) -> Vec<u8> {
    body(&[("demo:bad", tag)])
}
fn raw(tag: Vec<u8>) -> NbtData {
    let failure = SetupFailure::decode(&one(tag)).unwrap();
    failure.reasons()[&Id::parse("demo:bad").unwrap()].clone()
}
fn component(tag: Vec<u8>) -> Component {
    let failure = SetupFailure::decode(&one(tag)).unwrap();
    failure
        .component(&Id::parse("demo:bad").unwrap())
        .expect("valid Component")
        .clone()
}

#[test]
fn literal_and_list_roots_decode() {
    match component(string(b"hello")) {
        Component::Literal(text) => assert_eq!(text.modified_utf8(), b"hello"),
        other => panic!("{other:?}"),
    }
    match component(list(8, &[utf(b"a"), utf(b"b")])) {
        Component::Siblings(siblings) => {
            assert_eq!(siblings.len(), 2);
            assert!(matches!(&siblings[0], Component::Literal(t) if t.modified_utf8() == b"a"));
            assert!(matches!(&siblings[1], Component::Literal(t) if t.modified_utf8() == b"b"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn translate_keeps_key_fallback_and_with_arguments() {
    let tag = compound(&[
        (b"translate", string(b"neoforge.network.negotiation.failed")),
        (b"fallback", string(b"fallback text")),
        (b"with", list(8, &[utf(b"one"), utf(b"two")])),
    ]);
    let Component::Object {
        content:
            Content::Translatable {
                key,
                fallback,
                with,
            },
        style,
        extra,
    } = component(tag)
    else {
        panic!("expected translatable");
    };
    assert_eq!(key.modified_utf8(), b"neoforge.network.negotiation.failed");
    assert_eq!(fallback.unwrap().modified_utf8(), b"fallback text");
    assert_eq!(with.len(), 2);
    assert_eq!(style, Default::default());
    assert!(extra.is_empty());
}

#[test]
fn score_selector_and_keybind_decode() {
    let score = compound(&[(
        b"score",
        compound(&[(b"name", string(b"@p")), (b"objective", string(b"obj"))]),
    )]);
    assert!(matches!(
        component(score),
        Component::Object {
            content: Content::Score { .. },
            ..
        }
    ));
    // A score without its objective is structurally incomplete.
    let missing = compound(&[(b"score", compound(&[(b"name", string(b"@p"))]))]);
    assert!(matches!(
        Component::decode(&raw(missing)),
        Err(Error::Missing(_))
    ));

    let selector = compound(&[
        (b"selector", string(b"@e[type=pig]")),
        (b"separator", string(b", ")),
    ]);
    match component(selector) {
        Component::Object {
            content: Content::Selector { pattern, separator },
            ..
        } => {
            assert_eq!(pattern.modified_utf8(), b"@e[type=pig]");
            assert!(matches!(separator.as_deref(), Some(Component::Literal(_))));
        }
        other => panic!("{other:?}"),
    }

    let keybind = compound(&[(b"keybind", string(b"key.jump"))]);
    assert!(matches!(
        component(keybind),
        Component::Object {
            content: Content::Keybind { .. },
            ..
        }
    ));
}

#[test]
fn nbt_content_requires_exactly_one_source() {
    let block = compound(&[
        (b"nbt", string(b"Items[0]")),
        (b"interpret", byte(1)),
        (b"block", string(b"0 64 0")),
    ]);
    match component(block) {
        Component::Object {
            content:
                Content::Nbt {
                    path,
                    interpret,
                    source,
                    ..
                },
            ..
        } => {
            assert_eq!(path.modified_utf8(), b"Items[0]");
            assert!(interpret);
            assert!(matches!(source, NbtSource::Block(_)));
        }
        other => panic!("{other:?}"),
    }

    let none = compound(&[(b"nbt", string(b"x"))]);
    assert!(matches!(
        Component::decode(&raw(none)),
        Err(Error::Invalid("component nbt source"))
    ));
    let many = compound(&[
        (b"nbt", string(b"x")),
        (b"block", string(b"0 0 0")),
        (b"storage", string(b"demo:store")),
    ]);
    assert!(matches!(
        Component::decode(&raw(many)),
        Err(Error::Invalid("component nbt source ambiguity"))
    ));
}

#[test]
fn recognized_style_is_typed_and_events_stay_opaque() {
    let tag = compound(&[
        (b"text", string(b"hi")),
        (b"color", string(b"#aabbcc")),
        (b"font", string(b"minecraft:default")),
        (b"bold", byte(1)),
        (b"italic", byte(0)),
        (b"insertion", string(b"ins")),
        (
            b"clickEvent",
            compound(&[
                (b"action", string(b"open_url")),
                (b"value", string(b"https://invalid.test/")),
            ]),
        ),
    ]);
    let Component::Object { style, .. } = component(tag) else {
        panic!("expected object");
    };
    assert_eq!(style.color.unwrap().modified_utf8(), b"#aabbcc");
    assert_eq!(style.font.unwrap().modified_utf8(), b"minecraft:default");
    assert_eq!(style.bold, Some(true));
    assert_eq!(style.italic, Some(false));
    assert_eq!(style.insertion.unwrap().modified_utf8(), b"ins");
    // The click event is preserved verbatim and never interpreted as an action.
    assert_eq!(style.opaque.len(), 1);
    assert!(matches!(style.opaque[0].1, NbtData::Compound(_)));
}

#[test]
fn extra_siblings_decode_recursively() {
    let tag = compound(&[
        (b"text", string(b"a")),
        (b"extra", list(8, &[utf(b"b"), utf(b"c")])),
    ]);
    let Component::Object { extra, .. } = component(tag) else {
        panic!("expected object");
    };
    assert_eq!(extra.len(), 2);
}

#[test]
fn ambiguous_or_absent_content_is_rejected() {
    let both = compound(&[(b"text", string(b"x")), (b"translate", string(b"y"))]);
    assert!(matches!(
        Component::decode(&raw(both)),
        Err(Error::Invalid("component content ambiguity"))
    ));
    // No content key: an empty or style-only compound is valid NBT data but not a
    // Component. Raw NBT is still retained by the failure decoder.
    for tag in [compound(&[]), compound(&[(b"bold", byte(1))])] {
        let failure = SetupFailure::decode(&one(tag)).unwrap();
        let id = Id::parse("demo:bad").unwrap();
        assert!(failure.component(&id).is_none());
        assert!(failure.reasons().contains_key(&id));
        assert!(failure.components().is_empty());
    }
}

#[test]
fn wrong_field_types_are_rejected() {
    // "text" must be a string, not an int.
    let bad_text = compound(&[(b"text", vec![3, 0, 0, 0, 1])]);
    assert!(matches!(
        Component::decode(&raw(bad_text)),
        Err(Error::Invalid("component string"))
    ));
    // A boolean style field must be a byte 0/1.
    let bad_bool = compound(&[(b"text", string(b"x")), (b"bold", string(b"yes"))]);
    assert!(matches!(
        Component::decode(&raw(bad_bool)),
        Err(Error::Invalid("component boolean"))
    ));
    // A bare integer root is not a component. This is checked directly because
    // the failure-envelope validator already rejects a non-string/list/compound
    // root before Component semantics are attempted.
    assert!(matches!(
        Component::decode(&NbtData::Int(1)),
        Err(Error::Invalid("component root kind"))
    ));
}

#[test]
fn nested_list_values_are_bounded() {
    let mut node = NbtData::List {
        element_type: 0,
        values: Vec::new(),
    };
    for _ in 0..(MAX_COMPONENT_DEPTH + 2) {
        node = NbtData::List {
            element_type: 9,
            values: vec![node],
        };
    }
    assert!(matches!(
        Component::decode(&node),
        Err(Error::Limit("component depth"))
    ));

    let flat = NbtData::List {
        element_type: 9,
        values: (0..MAX_COMPONENT_NODES)
            .map(|_| NbtData::List {
                element_type: 0,
                values: Vec::new(),
            })
            .collect(),
    };
    assert!(matches!(
        Component::decode(&flat),
        Err(Error::Limit("component nodes"))
    ));
}

#[test]
fn failure_context_is_configuration_failure_channel() {
    let failure = SetupFailure::decode(&one(string(b"bad"))).unwrap();
    assert_eq!(failure.context().phase(), Phase::Configuration);
    assert_eq!(
        failure.context().channel().as_str(),
        "neoforge:modded_network_setup_failed"
    );
    let explicit = DiagnosticContext::failure(Id::parse("version").unwrap());
    assert_eq!(explicit.channel().as_str(), "minecraft:version");
}
