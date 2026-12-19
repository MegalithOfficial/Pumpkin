use crate::{HostResult, entity_state};
use pumpkin_core::entity::{
    ai::pathfinder::{Navigator, NavigatorGoal},
    mob::Mob as InternalMob,
};
use pumpkin_macros::api;
use std::sync::MutexGuard;

#[api(resource = "world")]
pub type Mob = crate::display::Entity;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type LivingEntity = crate::display::Entity;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;
#[api(import = "world", name = "path-node-type")]
pub type PathNodeType = pumpkin_core::entity::ai::pathfinder::node::PathType;

fn internal(entity: &Mob) -> HostResult<&dyn InternalMob> {
    entity.get_mob().ok_or("Expected a mob")
}
fn navigator(mob: &dyn InternalMob) -> MutexGuard<'_, Navigator> {
    mob.get_mob_entity()
        .navigator
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Returns an independent handle to the base entity.
#[api]
#[must_use]
pub fn as_entity(mob: &Mob) -> Entity {
    mob.clone()
}

/// Returns an independent handle to this mob's living view.
#[api]
#[must_use]
pub fn as_living(mob: &Mob) -> LivingEntity {
    mob.clone()
}

/// Clears the registered goals, stopping any goals currently running.
#[api(blocking)]
pub fn clear_ai_goals(mob: &Mob) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity().clear_ai_goals(mob);
    Ok(())
}

/// Changes the mob's no-AI flag without deleting its goals.
#[api]
pub fn set_ai_disabled(mob: &Mob, disabled: bool) -> HostResult<()> {
    internal(mob)?.get_mob_entity().set_no_ai(disabled);
    Ok(())
}

/// Returns whether AI is disabled for this mob.
#[api]
pub fn is_ai_disabled(mob: &Mob) -> HostResult<bool> {
    Ok(internal(mob)?.get_mob_entity().is_no_ai())
}

/// Assigns a combat target. Omit the target to clear it. Both handles remain usable.
#[api]
pub fn set_target(mob: &Mob, target: Option<&Entity>) -> HostResult<()> {
    internal(mob)?.get_mob_entity().set_target(target.cloned());
    Ok(())
}

/// Returns a new handle to the current target if it is still available.
#[api]
pub fn target(mob: &Mob) -> HostResult<Option<Entity>> {
    Ok(internal(mob)?.get_mob_entity().get_target())
}

/// Starts navigation to a fixed position. This does not guarantee a route exists.
#[api]
pub fn navigate_to(mob: &Mob, pos: Position, speed: f64) -> HostResult<()> {
    navigator(internal(mob)?).set_progress(NavigatorGoal::new(
        entity_state::get_position(mob),
        pos,
        speed,
    ));
    Ok(())
}

/// Faces the target and navigates to a snapshot of its position. This does not track later movement.
#[api]
pub fn navigate_to_entity(mob: &Mob, target: &Entity, speed: f64) -> HostResult<()> {
    navigate_to(mob, entity_state::get_position(target), speed)?;
    look_at_entity(mob, target)
}

/// Cancels the current navigation goal.
#[api]
pub fn stop_navigation(mob: &Mob) -> HostResult<()> {
    navigator(internal(mob)?).stop();
    Ok(())
}

/// Returns false when navigation is idle, including after cancellation.
#[api]
pub fn is_navigating(mob: &Mob) -> HostResult<bool> {
    Ok(!navigator(internal(mob)?).is_idle())
}

/// Changes the movement speed requested by the navigator.
#[api]
pub fn set_navigation_speed(mob: &Mob, speed: f64) -> HostResult<()> {
    navigator(internal(mob)?).set_speed(speed);
    Ok(())
}

/// Checks reachability within the supplied distance without starting navigation.
#[api]
pub fn can_reach(mob: &Mob, pos: Position, max_distance: f32) -> HostResult<bool> {
    let mob = internal(mob)?;
    Ok(navigator(mob).can_reach_within(&mob.get_mob_entity().living_entity, pos, max_distance))
}

/// Sets this mob's traversal penalty for one path node type.
#[api]
pub fn set_pathfinding_malus(mob: &Mob, node_type: PathNodeType, malus: f32) -> HostResult<()> {
    navigator(internal(mob)?).set_pathfinding_malus(node_type, malus);
    Ok(())
}

/// Reads the traversal penalty for a path node type.
#[api]
pub fn pathfinding_malus(mob: &Mob, node_type: PathNodeType) -> HostResult<f32> {
    Ok(navigator(internal(mob)?).get_pathfinding_malus(node_type))
}

/// Directs the mob's look control toward a position without moving it.
#[api]
pub fn look_at(mob: &Mob, pos: Position) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity()
        .look_control
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .look_at(mob, pos.x, pos.y, pos.z);
    Ok(())
}

/// Directs the mob's look control toward an entity without consuming its handle.
#[api]
pub fn look_at_entity(mob: &Mob, target: &Entity) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity()
        .look_control
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .look_at_entity(mob, target);
    Ok(())
}
