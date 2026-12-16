use super::*;
use serde_json::json;

fn contract(version: u8, body: &str) -> Result<Resolve, String> {
    let mut r = Resolve::default();
    r.push_str(
        "fixture.wit",
        &format!("package fixture:api@0.{version}.0; {body}"),
    )
    .map_err(|e| e.to_string())?;
    Ok(r)
}

#[test]
fn current_contract_plans_without_adapters() -> Result<(), String> {
    let mut current = Resolve::default();
    current
        .push_dir(crate::CURRENT.wit_dir())
        .map_err(|e| e.to_string())?;
    let routes = plan(&[&current, &current], &[Rules::default()])?;
    assert!(routes.iter().any(|route| route.source
        == "pumpkin:plugin/world:plugin/export/on-load"
        && route.callback));
    assert!(routes.iter().any(|route| route.source
        == "pumpkin:plugin/event/[method]event.get-player-join"
        && !route.callback));
    Ok(())
}

#[test]
fn compose_rename_and_checked_enum_default() -> Result<(), String> {
    let a = contract(2, "interface player { teleport: func(x: s32); }")?;
    let b = contract(
        3,
        "interface player { travel: func(x: s32); hunger: func() -> u8; }",
    )?;
    let c = contract(
        4,
        "interface player { enum cause { plugin, game } travel: func(x: s32, reason: cause); hunger: func() -> u8; }",
    )?;
    let rename = Rules {
        renames: BTreeMap::from([(
            "fixture:api/player/teleport".into(),
            "fixture:api/player/travel".into(),
        )]),
        ..Rules::default()
    };
    let mut rules = [rename, Rules::default()];
    let versions = [&a, &b, &c];
    assert!(plan(&versions, &rules).is_err());
    let key = "fixture:api/player/travel/reason".to_string();
    rules[1].defaults.insert(key.clone(), json!("made-up"));
    assert!(plan(&versions, &rules).is_err());
    rules[1].defaults.insert(key, json!("plugin"));
    let routes = plan(&versions, &rules)?;
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].source, "fixture:api/player/teleport");
    assert_eq!(routes[0].target, "fixture:api/player/travel");
    assert_eq!(
        routes[0].args,
        [Argument::Input(0), Argument::Default(json!("plugin"))]
    );
    Ok(())
}

#[test]
fn nested_discriminants_and_ownership_reach_consumers() -> Result<(), String> {
    let base = "interface inv { resource item; enum action { open, close } record entry { mode: action } type entries = list<option<entry>>; read: func() -> entries; put: func(value: item); }";
    let a = contract(2, base)?;
    let b = contract(
        3,
        &base
            .replace("open, close", "close, open")
            .replace("value: item", "value: borrow<item>"),
    )?;
    let diff: Value = serde_json::from_str(&compare(&a, &b)?).map_err(|e| e.to_string())?;
    assert_eq!(diff["fixture:api/inv/read"][0], "requires_adapter");
    assert_eq!(diff["fixture:api/inv/put"][0], "requires_adapter");
    assert!(plan(&[&a, &b], &[Rules::default()]).is_err());
    assert!(
        merge_fields(
            &a,
            &b,
            "fixture:api/inv/type:entry",
            &["mode"],
            &["mode"],
            true
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn additive_updates_respect_both_contracts_and_listener_access() -> Result<(), String> {
    let a = contract(
        2,
        "interface events { record join { message: string, id: u32 } }",
    )?;
    let b = contract(
        3,
        "interface events { record join { message: string, id: u32, first: bool } }",
    )?;
    let fields = |access| {
        merge_fields(
            &a,
            &b,
            "fixture:api/events/type:join",
            &["message", "id"],
            &["message", "first"],
            access,
        )
    };
    assert_eq!(fields(true)?, ["message"]);
    assert!(fields(false)?.is_empty());
    Ok(())
}

#[test]
fn world_removal_and_callback_changes_require_explicit_handling() -> Result<(), String> {
    let base = "interface player { fly: func(value: bool); } world plugin { import player; export on-enable: func(); }";
    let a = contract(2, base)?;
    let b = contract(3, &base.replace("import player;", ""))?;
    assert!(plan(&[&a, &b], &[Rules::default()]).is_err());
    let c = contract(
        3,
        &base.replace("on-enable: func()", "on-enable: func(context: u32)"),
    )?;
    assert!(plan(&[&a, &c], &[Rules::default()]).is_err());
    let mut rules = Rules::default();
    rules.adapters.insert(
        "fixture:api/world:plugin/export/on-enable".into(),
        "enable_legacy".into(),
    );
    let routes = plan(&[&a, &c], &[rules])?;
    assert!(
        routes
            .iter()
            .any(|r| r.callback && r.adapter.as_deref() == Some("enable_legacy"))
    );
    Ok(())
}
