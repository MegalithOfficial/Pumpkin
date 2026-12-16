use super::{Event, ResolvedEvent, resolve_event};
use std::{collections::BTreeMap, fs, path::Path};

const LOCK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/wit/v0_2/event/abi.lock");

/// Preserve existing discriminants and append new cases in deterministic order.
pub fn resolve_and_update(
    events: &BTreeMap<String, Event>,
) -> Result<Vec<ResolvedEvent<'_>>, String> {
    resolve_with_lock(events, Path::new(LOCK))
}

fn resolve_with_lock<'a>(
    events: &'a BTreeMap<String, Event>,
    path: &Path,
) -> Result<Vec<ResolvedEvent<'a>>, String> {
    let source = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let locked: Vec<String> =
        serde_json::from_str(&source).map_err(|e| format!("{}: {e}", path.display()))?;
    let ordered = resolve(events, &locked)?;
    if ordered.len() > locked.len() {
        let cases: Vec<_> = ordered.iter().map(|event| &event.case).collect();
        let mut json = serde_json::to_string_pretty(&cases).map_err(|e| e.to_string())?;
        json.push('\n');
        let tmp = path.with_extension("lock.tmp");
        fs::write(&tmp, json)
            .and_then(|()| fs::rename(&tmp, path))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(ordered)
}

pub(super) fn resolve<'a>(
    events: &'a BTreeMap<String, Event>,
    locked: &[String],
) -> Result<Vec<ResolvedEvent<'a>>, String> {
    if locked.is_empty() {
        return Err("empty v0.2 ABI lock would renumber all events".into());
    }
    let mut pending = BTreeMap::new();
    for (name, core) in events {
        let event = resolve_event(name, core).map_err(|e| format!("{name}: {e}"))?;
        if pending.insert(event.case.clone(), event).is_some() {
            return Err(format!("duplicate v0.2 event case for {name}"));
        }
    }
    let mut ordered = Vec::with_capacity(events.len());
    for case in locked {
        ordered.push(
            pending
                .remove(case)
                .ok_or_else(|| format!("missing or duplicate locked v0.2 event {case}"))?,
        );
    }
    ordered.extend(pending.into_values());
    Ok(ordered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wit::events;

    #[test]
    fn new_discriminants_are_append_only() {
        let mut events = events::collect().unwrap();
        events.retain(|name, _| {
            matches!(
                name.as_str(),
                "PlayerJoinEvent" | "PlayerLeaveEvent" | "BlockBreakEvent"
            )
        });
        let path = std::env::temp_dir().join(format!("pumpkin-events-{}.lock", std::process::id()));
        fs::write(&path, r#"["player-leave"]"#).unwrap();
        let ordered = resolve_with_lock(&events, &path).unwrap();
        let cases: Vec<_> = ordered.iter().map(|e| e.case.as_str()).collect();
        assert_eq!(cases, ["player-leave", "block-break", "player-join"]);
        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(serde_json::from_str::<Vec<String>>(&saved).unwrap(), cases);
        resolve_with_lock(&events, &path).unwrap();
        events.remove("BlockBreakEvent");
        assert!(
            resolve_with_lock(&events, &path)
                .unwrap_err()
                .contains("block-break")
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), saved);
        fs::remove_file(path).unwrap();
        assert!(resolve(&events, &["player-join".into(), "player-join".into()]).is_err());
    }
}
