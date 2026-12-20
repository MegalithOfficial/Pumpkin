use pumpkin_core::entity::player::advancement::{AdvancementAward, PlayerAdvancement};
use pumpkin_data::Advancement;
use pumpkin_macros::api;
use std::sync::{Arc, MutexGuard};

#[api(import = "advancement")]
pub type FrameType = pumpkin_data::advancement_data::FrameType;

// The display carries two owned text handles on the wire.
#[api(mapped)]
pub type AdvancementInfo = &'static Advancement;

/// Looks up a built-in advancement, with or without the minecraft namespace.
/// Each returned display owns its title and description.
#[api]
#[must_use]
pub fn get(id: &str) -> Option<AdvancementInfo> {
    Advancement::from_name(id.strip_prefix("minecraft:").unwrap_or(id))
}

/// Lists the identifiers of the built-in advancements.
#[api]
pub fn list_ids() -> Vec<String> {
    pumpkin_data::Advancement::get_identifier_list()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[api(resource = "player")]
pub type Player = crate::players::Player;

/// A snapshot of the criteria for one player's advancement.
#[api]
pub struct AdvancementProgress {
    pub advancement_id: String,
    pub done: bool,
    pub awarded_criteria: Vec<String>,
    pub remaining_criteria: Vec<String>,
}

fn tracker(player: &Player) -> MutexGuard<'_, PlayerAdvancement> {
    player
        .advancements
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Returns none for an unknown advancement. An unstarted one lists all criteria as remaining.
#[api(resource_method, name = "advancement-progress")]
#[must_use]
pub fn progress(player: &Player, advancement_id: &str) -> Option<AdvancementProgress> {
    let advancement = get(advancement_id)?;
    let tracker = tracker(player);
    let id = advancement.id.to_string();
    Some(
        if let Some(progress) = tracker.progress.map.get(advancement) {
            AdvancementProgress {
                advancement_id: id,
                done: progress.is_done(),
                awarded_criteria: progress
                    .get_completed_criteria()
                    .map(|s| s.to_string())
                    .collect(),
                remaining_criteria: progress
                    .get_remaining_criteria()
                    .map(|s| s.to_string())
                    .collect(),
            }
        } else {
            AdvancementProgress {
                advancement_id: id,
                done: false,
                awarded_criteria: Vec::new(),
                remaining_criteria: advancement
                    .criteria
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            }
        },
    )
}

/// Returns false for unknown or incomplete advancements.
#[api(resource_method, name = "is-advancement-complete")]
#[must_use]
pub fn is_complete(player: &Player, advancement_id: &str) -> bool {
    get(advancement_id).is_some_and(|a| {
        tracker(player)
            .progress
            .map
            .get(a)
            .is_some_and(pumpkin_core::entity::player::advancement::AdvancementProgress::is_done)
    })
}

/// Lists the identifiers of completed advancements in no particular order.
#[api(resource_method, name = "completed-advancement-ids")]
#[must_use]
pub fn completed_ids(player: &Player) -> Vec<String> {
    tracker(player)
        .progress
        .map
        .iter()
        .filter(|(_, p)| p.is_done())
        .map(|(a, _)| a.id.to_string())
        .collect()
}

/// Returns the selected root advancement, if any.
#[api(resource_method, name = "selected-advancement-tab")]
#[must_use]
pub fn selected_tab(player: &Player) -> Option<String> {
    tracker(player).last_selected_tab.map(|a| a.id.to_string())
}

/// Selects a root advancement with display data. Missing or invalid identifiers clear the selection.
#[api(resource_method, name = "set-selected-advancement-tab")]
pub fn set_selected_tab(player: &Player, tab_id: Option<String>) {
    let target = tab_id.and_then(|id| get(&id));
    tracker(player).set_selected_tab(target);
}

/// Grants a criterion and returns whether the player's progress changed.
#[api(blocking, resource_method, name = "award-advancement-criterion")]
#[must_use]
pub fn award_criterion(player: &Player, advancement_id: &str, criterion: &str) -> bool {
    let Some(advancement) = get(advancement_id) else {
        return false;
    };
    let result = tracker(player).award(advancement, criterion);
    finish_award(player, advancement, result)
}

/// Grants the remaining criteria of an incomplete advancement and applies its rewards once.
#[api(blocking, resource_method, name = "award-advancement")]
#[must_use]
pub fn award(player: &Player, advancement_id: &str) -> bool {
    let Some(advancement) = get(advancement_id) else {
        return false;
    };
    let result = {
        let mut tracker = tracker(player);
        let progress = tracker.progress.get_mut_or_start_progress(advancement);
        if progress.is_done() {
            return false;
        }
        let remaining: Vec<Arc<str>> = progress.get_remaining_criteria().collect();
        let mut result = AdvancementAward::default();
        for criterion in remaining {
            result = result.combine(tracker.award(advancement, &criterion));
        }
        result
    };
    finish_award(player, advancement, result)
}

// Completion events can re-enter the API, so callers must release the tracker first.
fn finish_award(player: &Player, advancement: AdvancementInfo, result: AdvancementAward) -> bool {
    PlayerAdvancement::finish_award(player, advancement, result);
    if result.awarded() {
        tracker(player).flush_dirty(player, true);
    }
    result.awarded()
}

/// Revokes a criterion and returns whether the player's progress changed.
#[api(resource_method, name = "revoke-advancement-criterion")]
#[must_use]
pub fn revoke_criterion(player: &Player, advancement_id: &str, criterion: &str) -> bool {
    let Some(advancement) = get(advancement_id) else {
        return false;
    };
    let mut tracker = tracker(player);
    let changed = tracker.revoke(advancement, criterion);
    if changed {
        tracker.flush_dirty(player, true);
    }
    changed
}

/// Removes all awarded criteria, including partial progress, without reclaiming rewards.
#[api(resource_method, name = "revoke-advancement")]
#[must_use]
pub fn revoke(player: &Player, advancement_id: &str) -> bool {
    let Some(advancement) = get(advancement_id) else {
        return false;
    };
    let mut tracker = tracker(player);
    let Some(progress) = tracker.progress.map.get(advancement) else {
        return false;
    };
    let completed: Vec<Arc<str>> = progress.get_completed_criteria().collect();
    let mut changed = false;
    for criterion in completed {
        changed |= tracker.revoke(advancement, &criterion);
    }
    if changed {
        tracker.flush_dirty(player, true);
    }
    changed
}
