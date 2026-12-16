use super::*;
use crate::wit::events;
use wit_encoder::{InterfaceItem, PackageItem, TypeDefKind};

fn resolve(events: &BTreeMap<String, Event>) -> Result<Vec<ResolvedEvent<'_>>, String> {
    let locked: Vec<String> = serde_json::from_str(include_str!("abi.lock")).unwrap();
    assert_eq!(
        events.len(),
        locked.len(),
        "run event-ir-v0.2 to update abi.lock"
    );
    order::resolve(events, &locked)
}

#[test]
fn matches_published_event_types_and_records() {
    let events = events::collect().unwrap();
    let resolved = resolve(&events).unwrap();
    let mut parser = wit_parser::Resolve::default();
    parser
        .push_dir(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/pumpkin-plugin-wit/v0.2"
        ))
        .unwrap();
    let packages = wit_encoder::packages_from_parsed(&parser);
    let interface = packages
        .iter()
        .flat_map(|p| p.items())
        .find_map(|item| match item {
            PackageItem::Interface(i) if i.name().raw_name() == "event" => Some(i),
            _ => None,
        })
        .unwrap();
    let definitions: BTreeMap<_, _> = interface
        .items()
        .iter()
        .filter_map(|item| match item {
            InterfaceItem::TypeDef(def) => Some((def.name().raw_name(), def.kind())),
            _ => None,
        })
        .collect();
    let TypeDefKind::Enum(cases) = definitions["event-type"] else {
        panic!("expected event-type enum")
    };
    assert_eq!(cases.cases().len(), resolved.len());
    for (case, event) in cases.cases().iter().zip(&resolved) {
        assert_eq!(case.name().raw_name(), event.case);
        let TypeDefKind::Record(record) = definitions[event.record.as_str()] else {
            panic!("expected record {}", event.record)
        };
        assert_eq!(record.fields().len(), event.fields.len(), "{}", event.case);
        for (expected, actual) in record.fields().iter().zip(&event.fields) {
            assert_eq!(expected.name().raw_name(), actual.name, "{}", event.case);
            assert_eq!(
                expected.type_(),
                &actual.ty,
                "{}.{}",
                event.case,
                actual.name
            );
        }
    }
}

#[test]
fn projections_and_writeback() {
    let events = events::collect().unwrap();
    let resolved = resolve(&events).unwrap();
    let event = |name: &str| resolved.iter().find(|e| e.case == name).unwrap();
    let field = |name: &str, key: &str| event(name).fields.iter().find(|f| f.name == key).unwrap();
    assert_eq!(
        event("block-damage-abort").core.writeback,
        Writeback::Only(vec![])
    );
    assert!(!field("player-transfer", "player").writable);
    assert!(field("player-transfer", "host").writable);
    assert!(field("player-transfer", "cancelled").writable);
    assert_eq!(
        field("prepare-item-enchant", "offers").sources,
        ["level_requirements", "enchantment_id", "enchantment_level"]
    );
    assert_eq!(field("chunk-load", "chunk-x").sources, ["chunk"]);
    assert_eq!(field("chunk-load", "chunk-z").sources, ["chunk"]);
    assert!(!field("chunk-unload", "chunk-z").writable);
    assert_eq!(
        field("packet-received", "packet").sources,
        ["player", "packet_id", "payload"]
    );
    assert!(!field("packet-received", "packet").writable);
    assert!(field("packet-received", "raw-payload").writable);
    assert_eq!(event("block-damage").defaults["block"], "Block::AIR");
    assert!(!field("inventory-click", "cursor").writable);
    assert!(!field("entity-dye", "color").writable);
    assert_eq!(event("entity-dye").defaults["color"], "DyeColor::White");
    assert_eq!(
        field("player-move", "from-position").conversion,
        Conversion::Position
    );
    assert_eq!(
        field("dialog-show", "dialog").conversion,
        Conversion::Dialog
    );
    assert_eq!(
        field("player-chat", "recipients").conversion,
        Conversion::List(Box::new(Conversion::OwnedResource))
    );
    assert_eq!(
        field("player-pre-login", "player-uuid").conversion,
        Conversion::Text
    );
    assert_eq!(
        field("player-fish", "hook-uuid").conversion,
        Conversion::Record
    );
}

#[test]
fn invalid_mappings_fail_at_the_field() {
    let mut events = events::collect().unwrap();
    let transfer = events.get_mut("PlayerTransferEvent").unwrap();
    transfer.fields[0].ty = Type::Named {
        path: "another_crate::Player".into(),
        args: vec![],
    };
    let error = resolve(&events).unwrap_err();
    assert!(
        error.contains("PlayerTransferEvent: player:") && error.contains("another_crate::Player"),
        "{error}"
    );
    let join = events.get_mut("PlayerJoinEvent").unwrap();
    join.writeback = Writeback::Only(vec!["unknown".into()]);
    let error = resolve_event("PlayerJoinEvent", join).unwrap_err();
    assert!(error.contains("unknown"));
}

// Keep this comparison until generated implementations replace the handwritten host.
#[test]
fn matches_host_writeback() {
    use syn::{Expr, ImplItem, Item, Member, visit::Visit};
    #[derive(Default)]
    struct Assignments(Vec<String>);
    impl<'ast> Visit<'ast> for Assignments {
        fn visit_expr_assign(&mut self, assign: &'ast syn::ExprAssign) {
            if let Expr::Field(field) = assign.left.as_ref()
                && matches!(field.base.as_ref(), Expr::Path(p) if p.path.is_ident("self"))
                && let Member::Named(id) = &field.member
            {
                self.0.push(id.to_string());
            }
            syn::visit::visit_expr_assign(self, assign);
        }
    }
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../crates/pumpkin-wasm-host/src/events"
    );
    let mut policies = events::collect().unwrap();
    for file in std::fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        for item in syn::parse_file(&source).unwrap().items {
            let Item::Impl(item) = item else { continue };
            let Some((path, _)) = item.trait_ else {
                continue;
            };
            if !path.is_ident("ToFromWasmEvent") {
                continue;
            }
            let syn::Type::Path(ty) = *item.self_ty else {
                panic!("expected named event")
            };
            let name = ty.path.segments.last().unwrap().ident.to_string();
            let policy = policies.remove(name.as_str()).unwrap().writeback;
            let apply = item.items.iter().find_map(|i| match i {
                ImplItem::Fn(f) if f.sig.ident == "apply_wasm_event" => Some(&f.block),
                _ => None,
            });
            let Some(block) = apply else {
                assert_eq!(policy, Writeback::Replace, "{name}");
                continue;
            };
            let Writeback::Only(expected) = policy else {
                panic!("{name} overrides apply_wasm_event")
            };
            let mut assignments = Assignments::default();
            assignments.visit_block(block);
            let mut fields = assignments.0;
            let mut expected = expected;
            fields.sort();
            expected.sort();
            assert_eq!(fields, expected, "{name}");
        }
    }
    assert!(
        policies.is_empty(),
        "missing host implementations: {:?}",
        policies.keys()
    );
}

#[test]
fn incomplete_projections_and_invalid_defaults_fail() {
    let mut events = events::collect().unwrap();
    let enchant = events.get_mut("PrepareItemEnchantEvent").unwrap();
    enchant.fields.retain(|f| f.name != "level_requirements");
    let error = resolve_event("PrepareItemEnchantEvent", enchant).unwrap_err();
    assert!(
        error.contains("unmapped core field enchantment_id"),
        "{error}"
    );

    let damage = events.get_mut("BlockDamageEvent").unwrap();
    damage
        .fields
        .iter_mut()
        .find(|f| f.name == "block")
        .unwrap()
        .ty = Type::Named {
        path: "bool".into(),
        args: vec![],
    };
    let error = resolve_event("BlockDamageEvent", damage).unwrap_err();
    assert!(error.contains("block: incompatible default"), "{error}");
}
