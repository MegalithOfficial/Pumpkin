use crate::uuid::Uuid;
use pumpkin_macros::api;
use pumpkin_util::math::{boundingbox::BoundingBox, vector3::Vector3};

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "scoreboard")]
pub type Scoreboard = crate::scoreboard::ScoreboardProvider;
#[api(import = "common", name = "position")]
pub type Position = Vector3<f64>;
#[api(import = "world", name = "ray-trace-block-result")]
pub type BlockHit = (
    crate::world::BlockPos,
    pumpkin_data::BlockDirection,
    Position,
);
#[api(import = "world", mapped)]
pub type RayTraceEntityResult = (Entity, Position, f64);

/// Opens the shared scoreboard for this world.
#[api(resource_method)]
#[must_use]
pub fn shared_scoreboard(world: &World) -> Scoreboard {
    Scoreboard::World(world.clone())
}

/// Returns a snapshot of players followed by other entities. Each handle is owned by the caller.
#[api(resource_method)]
#[must_use]
pub fn entities(world: &World) -> Vec<Entity> {
    let players = world.players.load();
    let entities = world.entities.load();
    let mut result = Vec::with_capacity(players.len() + entities.len());
    result.extend(players.iter().map(|player| player.clone() as Entity));
    result.extend(entities.iter().cloned());
    result
}

/// Finds a player or other entity by its runtime ID.
#[api(resource_method, name = "entity-by-id")]
#[must_use]
pub fn by_id(world: &World, id: i32) -> Option<Entity> {
    world.get_entity_by_id(id)
}

/// Looks up a UUID in this world only.
#[api(resource_method, name = "entity-by-uuid")]
#[must_use]
pub fn by_uuid(world: &World, id: Uuid) -> Option<Entity> {
    let id = id.into();
    world
        .get_player_by_uuid(id)
        .map(|player| player as Entity)
        .or_else(|| world.get_entity_by_uuid(id))
}

/// Finds entities intersecting the box between two corners, in either order.
#[api(resource_method, name = "entities-in-box")]
#[must_use]
pub fn in_box(world: &World, min: Position, max: Position) -> Vec<Entity> {
    let bounds = BoundingBox::new(
        Position::new(min.x.min(max.x), min.y.min(max.y), min.z.min(max.z)),
        Position::new(min.x.max(max.x), min.y.max(max.y), min.z.max(max.z)),
    );
    world.get_all_at_box(&bounds)
}

/// Returns the first non-air outline hit as block coordinates.
#[api(resource_method)]
#[must_use]
pub fn first_block_pos(world: &World, start: Position, end: Position) -> Option<Position> {
    world
        .raycast(start, end, |pos, w| !w.get_block_state(pos).is_air())
        .map(|(p, _)| Position::new(f64::from(p.0.x), f64::from(p.0.y), f64::from(p.0.z)))
}

/// Traces block outlines and optionally fluids, returning the face and exact hit position.
#[api(resource_method)]
#[must_use]
pub fn trace_block(
    world: &World,
    start: Position,
    end: Position,
    include_fluids: bool,
) -> Option<BlockHit> {
    world.ray_trace_block(start, end, include_fluids)
}

/// Returns the nearest entity hit on the segment, without testing block occlusion.
#[api(resource_method)]
#[must_use]
pub fn trace_entity(world: &World, start: Position, end: Position) -> Option<RayTraceEntityResult> {
    world.ray_trace_entity(start, end)
}

/// Returns entity hits ordered by distance. Each hit owns its entity handle.
#[api(resource_method)]
#[must_use]
pub fn trace_entities(world: &World, start: Position, end: Position) -> Vec<RayTraceEntityResult> {
    world.ray_trace_entities(start, end)
}
