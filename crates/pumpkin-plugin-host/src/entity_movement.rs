use crate::entity_state;
use pumpkin_macros::api;
use std::sync::Arc;

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;

/// Moves the entity. Omitted angles keep the current rotation.
/// Only players can move between worlds. Both handles remain usable.
#[api(blocking, resource_method)]
pub fn teleport(
    entity: &Entity,
    world: &World,
    pos: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
) -> Result<(), String> {
    if entity.get_player().is_none() && !Arc::ptr_eq(&entity.get_entity().world.load(), world) {
        return Err("Cross-world teleport is not supported for non-player entities".into());
    }
    entity.teleport(pos, yaw, pitch, world.clone());
    Ok(())
}

/// Opens the current vehicle, if mounted.
#[api(resource_method)]
#[must_use]
pub fn vehicle(entity: &Entity) -> Option<Entity> {
    entity.get_entity().get_vehicle()
}

/// Returns a snapshot of the direct passengers. Each handle is independently owned.
#[api(resource_method)]
#[must_use]
pub fn passengers(entity: &Entity) -> Vec<Entity> {
    entity
        .get_entity()
        .passengers
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Attempts to seat a passenger, respecting the vehicle's admission rules.
/// Returns false when the mount is rejected. Both handles remain usable.
#[api(blocking, resource_method)]
#[must_use]
pub fn mount(vehicle: &Entity, passenger: &Entity) -> bool {
    vehicle
        .get_entity()
        .add_passenger(vehicle.clone(), passenger.clone())
}

/// Removes one direct passenger and reports whether it was removed.
#[api(blocking, resource_method)]
#[must_use]
pub fn dismount(vehicle: &Entity, passenger: &Entity) -> bool {
    vehicle
        .get_entity()
        .remove_passenger(entity_state::id(passenger))
}

/// Dismounts the passengers present when the call begins.
#[api(blocking, resource_method)]
pub fn eject_passengers(entity: &Entity) {
    let ids: Vec<_> = entity
        .get_entity()
        .passengers
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .map(entity_state::id)
        .collect();
    for id in ids {
        entity.get_entity().remove_passenger(id);
    }
}
