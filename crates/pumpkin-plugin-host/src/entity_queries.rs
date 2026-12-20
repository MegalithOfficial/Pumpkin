use crate::{HostResult, entity_state, world_queries};
use pumpkin_macros::api;
use pumpkin_util::math::{boundingbox::BoundingBox, vector3::Vector3};
use std::sync::Arc;

pub const API_INTERFACE: &str = "world";

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type LivingEntity = Entity;
#[api(resource = "world")]
pub type Mob = Entity;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(import = "common")]
pub type EntityPose = pumpkin_data::entity::EntityPose;
#[api(import = "common", name = "position")]
pub type Position = Vector3<f64>;
#[api(import = "world", name = "bounding-box", structural)]
pub type Bounds = BoundingBox;
#[api(import = "world", name = "ray-trace-block-result")]
pub type BlockHit = world_queries::BlockHit;
#[api(import = "world", mapped)]
pub type RayTraceEntityResult = world_queries::RayTraceEntityResult;
#[api(import = "common", name = "nbt-tree")]
pub type NbtInput = crate::item_stack::NbtInput;
#[api(import = "common", name = "nbt-tree")]
pub type NbtOutput = crate::item_stack::NbtOutput;

/// Returns the current animation pose.
#[api(resource_method)]
#[must_use]
pub fn pose(entity: &Entity) -> EntityPose {
    entity.get_entity().pose.load()
}

/// Updates the pose and its dimensions.
#[api(blocking, resource_method)]
pub fn set_pose(entity: &Entity, pose: EntityPose) {
    entity.get_entity().set_pose(pose);
}

/// Updates swimming state and synchronizes the flag with tracking clients.
#[api(blocking, resource_method)]
pub fn set_swimming(entity: &Entity, swimming: bool) {
    entity.get_entity().set_swimming(swimming);
}

/// Returns the effective name, including the default name when no override exists.
#[api(resource_method)]
#[must_use]
pub fn name(entity: &Entity) -> TextComponent {
    entity.get_name()
}

/// Copies the name. The caller keeps the text handle.
#[api(resource_method)]
pub fn set_custom_name(entity: &Entity, name: &TextComponent) {
    entity.set_custom_name(name.clone());
}

/// Restores the default name.
#[api(resource_method)]
pub fn clear_custom_name(entity: &Entity) {
    entity.get_entity().clear_custom_name();
}

/// Returns an independent copy of the name override, if set.
#[api(resource_method)]
#[must_use]
pub fn custom_name(entity: &Entity) -> Option<TextComponent> {
    entity.get_entity().custom_name.load().as_ref().clone()
}

/// Returns the current world-space bounds.
#[api(resource_method)]
#[must_use]
pub fn bounds(entity: &Entity) -> Bounds {
    entity.get_entity().bounding_box.load()
}

/// Queries a box centered on the entity with half extents in blocks.
/// Includes players and excludes the calling entity.
#[api(resource_method)]
#[must_use]
pub fn nearby(entity: &Entity, x: f64, y: f64, z: f64) -> Vec<Entity> {
    let pos = entity_state::get_position(entity);
    let delta = Vector3::new(x, y, z);
    let mut result =
        entity_state::get_world(entity).get_all_at_box(&BoundingBox::new(pos - delta, pos + delta));
    let mut seen = std::collections::HashSet::from([entity_state::id(entity)]);
    result.retain(|other| seen.insert(entity_state::id(other)));
    result
}

/// Finds the first block along the entity's line of sight. The distance is measured from the eyes.
#[api(resource_method)]
#[must_use]
pub fn trace_block(entity: &Entity, max_distance: f64, include_fluids: bool) -> Option<BlockHit> {
    let start = entity.get_eye_pos();
    world_queries::trace_block(
        &entity_state::get_world(entity),
        start,
        start + entity.get_looking_vector() * max_distance,
        include_fluids,
    )
}

/// Finds the nearest other entity along the view ray. Blocks do not stop this query.
#[api(resource_method)]
#[must_use]
pub fn trace_entity(entity: &Entity, max_distance: f64) -> Option<RayTraceEntityResult> {
    let start = entity.get_eye_pos();
    world_queries::trace_entities(
        &entity_state::get_world(entity),
        start,
        start + entity.get_looking_vector() * max_distance,
    )
    .into_iter()
    .find(|(other, _, _)| entity_state::id(other) != entity_state::id(entity))
}

/// Opens a living view on the same entity if it has health and attributes.
#[api(resource_method)]
#[must_use]
pub fn as_living(entity: &Entity) -> Option<LivingEntity> {
    entity.get_living_entity().map(|_| Arc::clone(entity))
}

/// Opens a mob view on the same entity if it is AI controlled.
#[api(resource_method)]
#[must_use]
pub fn as_mob(entity: &Entity) -> Option<Mob> {
    entity.get_mob().map(|_| Arc::clone(entity))
}

/// Stores a namespaced NBT value. Malformed trees fail before modifying the entity.
#[api(resource_method)]
pub fn set_custom_data(
    entity: &Entity,
    namespace: &str,
    key: &str,
    value: NbtInput,
) -> HostResult<(), String> {
    entity.get_entity().set_custom_data(namespace, key, value?);
    Ok(())
}

/// Returns a snapshot of the stored value, if present.
#[api(resource_method)]
#[must_use]
pub fn custom_data(entity: &Entity, namespace: &str, key: &str) -> Option<NbtOutput> {
    entity.get_entity().get_custom_data(namespace, key)
}

/// Removes a namespaced value if present.
#[api(resource_method)]
pub fn remove_custom_data(entity: &Entity, namespace: &str, key: &str) {
    entity.get_entity().remove_custom_data(namespace, key);
}

/// Tests for a key without copying the stored value.
#[api(resource_method)]
#[must_use]
pub fn has_custom_data(entity: &Entity, namespace: &str, key: &str) -> bool {
    entity.get_entity().has_custom_data(namespace, key)
}

#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "entity-types", mapped)]
pub type EntityType = &'static str;

/// Returns the registered type of this entity.
#[api(resource_method)]
#[must_use]
pub fn kind(entity: &Entity) -> EntityType {
    entity.get_entity().entity_type.resource_name
}

/// Returns the server threshold for full freezing, in ticks.
#[api]
#[must_use]
pub const fn max_freeze_ticks() -> i32 {
    pumpkin_core::entity::Entity::MAX_FROZEN_TICKS
}

/// Returns the maximum air supply in ticks.
#[api]
#[must_use]
pub const fn max_air() -> i32 {
    pumpkin_core::entity::breath::MAX_AIR
}

/// Returns the air supply for players. Other entities have no player breath manager.
#[api(resource_method)]
#[must_use]
pub fn remaining_air(entity: &Entity) -> Option<i32> {
    entity.get_player().map(|p| {
        p.breath_manager
            .air_supply
            .load(std::sync::atomic::Ordering::Relaxed)
    })
}

/// Updates the player's air supply and notifies the client. Returns false for non-players.
#[api(resource_method)]
#[must_use]
pub fn set_remaining_air(entity: &Entity, air: i32) -> bool {
    let Some(player) = entity.get_player() else {
        return false;
    };
    player
        .breath_manager
        .air_supply
        .store(air, std::sync::atomic::Ordering::Relaxed);
    player.breath_manager.send_air_supply(player);
    true
}

/// Copies a dropped item's nonempty stack into a new handle.
#[api(resource_method)]
#[must_use]
pub fn item_stack_copy(entity: &Entity) -> Option<ItemStack> {
    let item = entity.get_item_entity()?;
    let stack = item
        .get_item_stack()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    (!stack.is_empty()).then(|| Arc::new(tokio::sync::Mutex::new(stack.clone())))
}

/// Copies a stack into a dropped item and synchronizes it with tracking clients.
/// Returns false for other entity types. The input stack remains usable.
#[api(resource_method)]
pub async fn set_item_stack(entity: &Entity, item: &ItemStack) -> bool {
    let Some(dropped) = entity.get_item_entity() else {
        return false;
    };
    let stack = item.lock().await.clone();
    *dropped
        .get_item_stack()
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = stack;
    entity.init_data_tracker();
    true
}

/// Returns the pickup delay in ticks for dropped items.
#[api(resource_method)]
#[must_use]
pub fn pickup_delay(entity: &Entity) -> Option<u8> {
    entity
        .get_item_entity()
        .map(pumpkin_core::entity::item::ItemEntity::get_pickup_delay)
}

/// Sets the pickup delay in ticks. Returns false for entities other than dropped items.
#[api(resource_method)]
#[must_use]
pub fn set_pickup_delay(entity: &Entity, ticks: u8) -> bool {
    let Some(item) = entity.get_item_entity() else {
        return false;
    };
    item.set_pickup_delay(ticks);
    true
}
