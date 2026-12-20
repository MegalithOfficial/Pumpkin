use crate::{HostResult, uuid::Uuid};
use pumpkin_core::entity::{
    Entity as Base,
    experience_orb::ExperienceOrbEntity,
    item::ItemEntity,
    mob::spawn::{EntitySpawnReason, finalize_spawn},
};
use pumpkin_data::entity::EntityType as Kind;
use pumpkin_macros::api;
use std::sync::Arc;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "entity-types", name = "entity-type")]
pub type EntityType = HostResult<&'static Kind, String>;
#[api(import = "common", name = "position")]
pub type Position = crate::command::Position;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;

fn mob(world: &World, kind: &'static Kind, pos: Position, id: uuid::Uuid) -> Entity {
    let entity = pumpkin_core::entity::r#type::from_type(kind, pos, world, id);
    // Cube mobs only acquire their size and matching stats during spawn finalization.
    if entity
        .get_mob()
        .is_some_and(|mob| mob.as_cube_mob().is_some())
    {
        finalize_spawn(&entity, world, EntitySpawnReason::Command, None);
    }
    entity
}

fn rotated(world: &World, entity: Entity, yaw: f32, pitch: f32) -> Option<Entity> {
    entity.get_entity().set_rotation(yaw, pitch);
    world.spawn_entity(entity.clone()).then_some(entity)
}

/// Keeps the candidate available to older callers even when registration was cancelled.
pub fn spawn_candidate(world: &World, kind: &'static Kind, pos: Position) -> (Entity, bool) {
    let entity = mob(world, kind, pos, uuid::Uuid::new_v4());
    let registered = world.spawn_entity(entity.clone());
    (entity, registered)
}

/// Spawns a new entity with a random UUID. Returns none if the spawn is rejected.
#[api(blocking, resource_method, name = "spawn-entity")]
pub fn spawn(
    world: &World,
    entity_type: EntityType,
    pos: Position,
) -> HostResult<Option<Entity>, String> {
    let (entity, registered) = spawn_candidate(world, entity_type?, pos);
    Ok(registered.then_some(entity))
}

/// Spawns an entity with an explicit identity and rotation. Duplicate UUIDs can prevent registration.
#[api(blocking, resource_method, name = "spawn-entity-with-uuid")]
pub fn spawn_with_uuid(
    world: &World,
    entity_type: EntityType,
    pos: Position,
    id: Uuid,
    yaw: f32,
    pitch: f32,
) -> HostResult<Option<Entity>, String> {
    Ok(rotated(
        world,
        mob(world, entity_type?, pos, id.into()),
        yaw,
        pitch,
    ))
}

pub fn drop_candidate(
    world: &World,
    pos: Position,
    item: &ItemStack,
    scatter: bool,
) -> (Entity, bool) {
    let stack = item.blocking_lock().clone();
    let entity: Entity = if scatter {
        let height = f64::from(Kind::ITEM.dimension[1]) / 2.0;
        let offset = || 0.5 + rand::random_range(-0.25..0.25);
        let pos = Position::new(
            pos.x + offset(),
            pos.y + offset() - height,
            pos.z + offset(),
        );
        Arc::new(ItemEntity::new(
            Base::new(world.clone(), pos, &Kind::ITEM),
            stack,
        ))
    } else {
        Arc::new(ItemEntity::new_with_velocity(
            Base::new(world.clone(), pos, &Kind::ITEM),
            stack,
            Position::default(),
            ItemEntity::DEFAULT_PICKUP_DELAY,
        ))
    };
    let registered = world.spawn_entity(entity.clone());
    (entity, registered)
}

/// Spawns a copy of a stack.
///
/// Scatter uses natural block-drop offsets and velocity.
/// Otherwise the item starts at the exact position with no initial velocity.
/// This fires `EntitySpawnEvent` directly without the block loot `ItemSpawnEvent`.
#[api(blocking, resource_method)]
#[must_use]
pub fn drop_item(world: &World, pos: Position, item: &ItemStack, scatter: bool) -> Option<Entity> {
    let (entity, registered) = drop_candidate(world, pos, item, scatter);
    registered.then_some(entity)
}

/// Drops a copy through the world's normal block loot path.
/// Empty stacks are ignored. `ItemSpawnEvent` runs before `EntitySpawnEvent`.
#[api(blocking, resource_method)]
pub fn drop_stack(world: &World, pos: BlockPos, item: &ItemStack) {
    let stack = item.blocking_lock().clone();
    world.drop_stack(&pos, stack);
}

/// Spawns an item with a caller-supplied UUID and rotation. The stack remains usable.
/// This fires `EntitySpawnEvent` directly without the block loot `ItemSpawnEvent`.
#[api(blocking, resource_method)]
#[must_use]
pub fn spawn_item_with_uuid(
    world: &World,
    pos: Position,
    item: &ItemStack,
    id: Uuid,
    yaw: f32,
    pitch: f32,
) -> Option<Entity> {
    let base = Base::from_uuid(id.into(), world.clone(), pos, &Kind::ITEM);
    let stack = item.blocking_lock().clone();
    rotated(world, Arc::new(ItemEntity::new(base, stack)), yaw, pitch)
}

/// Distributes a positive amount of experience across orbs. Zero does nothing.
#[api(blocking, resource_method)]
pub fn give_experience(world: &World, pos: Position, amount: u32) {
    if amount != 0 {
        ExperienceOrbEntity::spawn(world, pos, amount);
    }
}

/// Spawns a single orb with a specific identity. Values above the signed integer limit are capped.
#[api(blocking, resource_method)]
#[must_use]
pub fn spawn_orb_with_uuid(
    world: &World,
    pos: Position,
    amount: u32,
    id: Uuid,
    yaw: f32,
    pitch: f32,
) -> Option<Entity> {
    let base = Base::from_uuid(id.into(), world.clone(), pos, &Kind::EXPERIENCE_ORB);
    rotated(
        world,
        Arc::new(ExperienceOrbEntity::new(base, amount.min(i32::MAX as u32))),
        yaw,
        pitch,
    )
}
