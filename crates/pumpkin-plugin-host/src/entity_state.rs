use crate::uuid::Uuid;
use pumpkin_macros::api;
use std::sync::atomic::Ordering;

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;

/// Returns the runtime entity ID. Use the UUID for persistent references.
#[api(resource_method)]
#[must_use]
pub fn id(entity: &Entity) -> i32 {
    entity.get_entity().entity_id
}

/// Returns the persistent identity of this entity.
#[api(resource_method)]
#[must_use]
pub fn get_uuid(entity: &Entity) -> Uuid {
    entity.get_entity().entity_uuid.into()
}

/// Returns an owned handle to the current world.
#[api(resource_method)]
#[must_use]
pub fn get_world(entity: &Entity) -> World {
    entity.get_entity().world.load_full()
}

/// Returns the base position in world coordinates.
#[api(resource_method)]
#[must_use]
pub fn get_position(entity: &Entity) -> Position {
    entity.get_entity().pos.load()
}

/// Returns the current velocity in blocks per tick.
#[api(resource_method)]
#[must_use]
pub fn velocity(entity: &Entity) -> Position {
    entity.get_entity().velocity.load()
}

/// Replaces the current velocity in blocks per tick.
#[api(resource_method)]
pub fn set_velocity(entity: &Entity, velocity: Position) {
    entity.get_entity().velocity.store(velocity);
}

/// Returns the yaw in degrees.
#[api(resource_method)]
#[must_use]
pub fn yaw(entity: &Entity) -> f32 {
    entity.get_entity().yaw.load()
}

/// Returns the pitch in degrees.
#[api(resource_method)]
#[must_use]
pub fn pitch(entity: &Entity) -> f32 {
    entity.get_entity().pitch.load()
}

/// Returns the head yaw in degrees.
#[api(resource_method)]
#[must_use]
pub fn head_yaw(entity: &Entity) -> f32 {
    entity.get_entity().head_yaw.load()
}

/// Returns the body yaw in degrees, falling back to yaw for non-living entities.
/// Player body rotation is not tracked by the server.
#[api(resource_method)]
#[must_use]
pub fn body_yaw(entity: &Entity) -> f32 {
    let base = entity.get_entity();
    if entity.get_living_entity().is_some() {
        base.body_yaw.load()
    } else {
        base.yaw.load()
    }
}

/// Sets yaw and pitch in degrees.
#[api(resource_method)]
pub fn set_rotation(entity: &Entity, yaw: f32, pitch: f32) {
    entity.get_entity().set_rotation(yaw, pitch);
}

/// Returns the width in blocks for the current pose.
#[api(resource_method)]
#[must_use]
pub fn width(entity: &Entity) -> f32 {
    entity.get_entity().entity_dimension.load().width
}

/// Returns the height in blocks for the current pose.
#[api(resource_method)]
#[must_use]
pub fn height(entity: &Entity) -> f32 {
    entity.get_entity().entity_dimension.load().height
}

/// Returns the eye height in blocks for the current pose.
#[api(resource_method)]
#[must_use]
pub fn eye_height(entity: &Entity) -> f32 {
    entity.get_entity().entity_dimension.load().eye_height
}

/// Returns the eye position in world coordinates.
#[api(resource_method)]
#[must_use]
pub fn eye_position(entity: &Entity) -> Position {
    entity.get_eye_pos()
}

/// Returns whether the entity is on the ground.
#[api(resource_method)]
#[must_use]
pub fn is_on_ground(entity: &Entity) -> bool {
    entity.get_entity().on_ground.load(Ordering::Relaxed)
}

/// Returns whether the entity is sneaking.
#[api(resource_method)]
#[must_use]
pub fn is_sneaking(entity: &Entity) -> bool {
    entity.get_entity().sneaking.load(Ordering::Relaxed)
}

/// Returns whether the entity is sprinting.
#[api(resource_method)]
#[must_use]
pub fn is_sprinting(entity: &Entity) -> bool {
    entity.get_entity().sprinting.load(Ordering::Relaxed)
}

/// Returns whether the entity is swimming.
#[api(resource_method)]
#[must_use]
pub fn is_swimming(entity: &Entity) -> bool {
    entity.get_entity().swimming.load(Ordering::Relaxed)
}

/// Returns whether the entity is gliding.
#[api(resource_method)]
#[must_use]
pub fn is_fall_flying(entity: &Entity) -> bool {
    entity.get_entity().fall_flying.load(Ordering::Relaxed)
}

/// Returns whether the entity has the invisibility flag.
#[api(resource_method)]
#[must_use]
pub fn is_invisible(entity: &Entity) -> bool {
    entity.get_entity().invisible.load(Ordering::Relaxed)
}

/// Returns whether the entity has the glowing outline flag.
#[api(resource_method)]
#[must_use]
pub fn is_glowing(entity: &Entity) -> bool {
    entity.get_entity().glowing.load(Ordering::Relaxed)
}

/// Returns whether the entity has the invulnerability flag.
#[api(resource_method)]
#[must_use]
pub fn is_invulnerable(entity: &Entity) -> bool {
    entity.get_entity().invulnerable.load(Ordering::Relaxed)
}

/// Returns whether the entity always displays its custom name.
#[api(resource_method)]
#[must_use]
pub fn is_custom_name_visible(entity: &Entity) -> bool {
    entity
        .get_entity()
        .custom_name_visible
        .load(Ordering::Relaxed)
}

/// Returns whether the entity is touching water.
#[api(resource_method)]
#[must_use]
pub fn is_in_water(entity: &Entity) -> bool {
    entity.get_entity().touching_water.load(Ordering::Relaxed)
}

/// Returns whether the entity is touching lava.
#[api(resource_method)]
#[must_use]
pub fn is_in_lava(entity: &Entity) -> bool {
    entity.get_entity().touching_lava.load(Ordering::Relaxed)
}

/// Returns whether the entity displays flames, independently of damage.
#[api(resource_method)]
#[must_use]
pub fn has_visual_fire(entity: &Entity) -> bool {
    entity.get_entity().has_visual_fire.load(Ordering::Relaxed)
}

/// Changes the sneaking flag.
#[api(resource_method)]
pub fn set_sneaking(entity: &Entity, sneaking: bool) {
    entity.get_entity().set_sneaking(sneaking);
}

/// Changes the sprinting flag.
#[api(resource_method)]
pub fn set_sprinting(entity: &Entity, sprinting: bool) {
    entity.get_entity().set_sprinting(sprinting);
}

/// Changes the gliding flag.
#[api(resource_method)]
pub fn set_fall_flying(entity: &Entity, fall_flying: bool) {
    entity.get_entity().set_fall_flying(fall_flying);
}

/// Changes the invisibility flag.
#[api(resource_method)]
pub fn set_invisible(entity: &Entity, invisible: bool) {
    entity.get_entity().set_invisible(invisible);
}

/// Changes the glowing outline flag.
#[api(resource_method)]
pub fn set_glowing(entity: &Entity, glowing: bool) {
    entity.get_entity().set_glowing(glowing);
}

/// Changes the always-visible name flag.
#[api(resource_method)]
pub fn set_custom_name_visible(entity: &Entity, visible: bool) {
    entity.get_entity().set_custom_name_visible(visible);
}

/// Changes the silent flag.
#[api(resource_method)]
pub fn set_silent(entity: &Entity, silent: bool) {
    entity.get_entity().set_silent(silent);
}

/// Changes the invulnerability flag.
#[api(resource_method)]
pub fn set_invulnerable(entity: &Entity, invulnerable: bool) {
    entity
        .get_entity()
        .invulnerable
        .store(invulnerable, Ordering::Relaxed);
}

/// Returns whether the entity suppresses sounds.
#[api(resource_method)]
#[must_use]
pub fn is_silent(entity: &Entity) -> bool {
    entity.get_entity().is_silent()
}

/// Checks for contact with water or exposure to rain.
#[api(resource_method)]
#[must_use]
pub fn is_in_water_or_rain(entity: &Entity) -> bool {
    entity.get_entity().is_in_water_or_rain()
}

/// Returns whether gravity is enabled.
#[api(resource_method)]
#[must_use]
pub fn has_gravity(entity: &Entity) -> bool {
    !entity.get_entity().has_no_gravity()
}

/// Enables or disables gravity.
#[api(resource_method)]
pub fn set_gravity(entity: &Entity, gravity: bool) {
    entity.get_entity().set_has_no_gravity(!gravity);
}

/// Controls the flame effect without changing the burn timer. The next tick can recompute it.
#[api(resource_method)]
pub fn set_visual_fire(entity: &Entity, visual_fire: bool) {
    entity.get_entity().set_on_fire(visual_fire);
}

/// Returns whether the burn timer is positive.
#[api(resource_method)]
#[must_use]
pub fn is_on_fire(entity: &Entity) -> bool {
    fire_ticks(entity) > 0
}

/// Returns the burn timer in ticks.
#[api(resource_method)]
#[must_use]
pub fn fire_ticks(entity: &Entity) -> i32 {
    entity.get_entity().fire_ticks.load(Ordering::Relaxed)
}

/// Sets the burn timer in ticks.
#[api(resource_method)]
pub fn set_fire_ticks(entity: &Entity, ticks: i32) {
    entity
        .get_entity()
        .fire_ticks
        .store(ticks, Ordering::Relaxed);
}

/// Returns the age in ticks.
#[api(resource_method)]
#[must_use]
pub fn ticks_lived(entity: &Entity) -> i32 {
    entity.get_entity().tick_count.load(Ordering::Relaxed)
}

/// Sets the age in ticks.
#[api(resource_method)]
pub fn set_ticks_lived(entity: &Entity, ticks: i32) {
    entity
        .get_entity()
        .tick_count
        .store(ticks, Ordering::Relaxed);
}

/// Returns the portal cooldown in ticks.
#[api(resource_method)]
#[must_use]
pub fn portal_cooldown(entity: &Entity) -> u32 {
    entity.get_entity().portal_cooldown.load(Ordering::Relaxed)
}

/// Sets the portal cooldown in ticks.
#[api(resource_method)]
pub fn set_portal_cooldown(entity: &Entity, cooldown: u32) {
    entity
        .get_entity()
        .portal_cooldown
        .store(cooldown, Ordering::Relaxed);
}

/// Returns the accumulated fall distance in blocks.
#[api(resource_method)]
#[must_use]
pub fn fall_distance(entity: &Entity) -> f32 {
    entity.get_entity().fall_distance.load() as f32
}

/// Sets the accumulated fall distance in blocks.
#[api(resource_method)]
pub fn set_fall_distance(entity: &Entity, distance: f32) {
    entity.get_entity().fall_distance.store(f64::from(distance));
}

/// Returns the accumulated freezing time in ticks.
#[api(resource_method)]
#[must_use]
pub fn freeze_ticks(entity: &Entity) -> i32 {
    entity.get_entity().get_frozen_ticks()
}

/// Sets the accumulated freezing time in ticks.
#[api(resource_method)]
pub fn set_freeze_ticks(entity: &Entity, ticks: i32) {
    entity.get_entity().set_frozen_ticks(ticks);
}

/// Returns whether the entity has reached the freezing threshold.
#[api(resource_method)]
#[must_use]
pub fn is_frozen(entity: &Entity) -> bool {
    freeze_ticks(entity) >= pumpkin_core::entity::Entity::MAX_FROZEN_TICKS
}

/// Returns false after removal or death, even while a plugin retains a handle.
#[api(resource_method)]
#[must_use]
pub fn is_alive(entity: &Entity) -> bool {
    entity.get_entity().is_alive()
        && entity
            .get_living_entity()
            .is_none_or(|living| !living.dead.load(Ordering::Relaxed))
}

/// Marks the entity for removal. This does not consume the handle.
#[api(resource_method)]
pub fn remove(entity: &Entity) {
    entity.get_entity().remove();
}

/// Adds a tag. Returns false for duplicates or when the tag limit is reached.
#[api(resource_method)]
#[must_use]
pub fn add_scoreboard_tag(entity: &Entity, tag: &str) -> bool {
    entity.get_entity().add_scoreboard_tag(tag)
}

/// Removes a tag and reports whether it existed.
#[api(resource_method)]
#[must_use]
pub fn remove_scoreboard_tag(entity: &Entity, tag: &str) -> bool {
    entity.get_entity().remove_scoreboard_tag(tag)
}

/// Returns a snapshot of the scoreboard tags in unspecified order.
#[api(resource_method)]
#[must_use]
pub fn scoreboard_tags(entity: &Entity) -> Vec<String> {
    entity
        .get_entity()
        .scoreboard_tags
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .cloned()
        .collect()
}

/// Tests for an exact scoreboard tag.
#[api(resource_method)]
#[must_use]
pub fn has_scoreboard_tag(entity: &Entity, tag: &str) -> bool {
    entity
        .get_entity()
        .scoreboard_tags
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .contains(tag)
}
