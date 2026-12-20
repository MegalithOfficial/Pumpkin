use crate::uuid::Uuid;
use crate::{HostContext, HostResult};
use pumpkin_macros::api;
use std::sync::Arc;

#[api(resource = "player")]
pub type Player = crate::players::Player;

#[api(resource = "world")]
pub type World = Arc<pumpkin_core::world::World>;

/// Returns a snapshot of the loaded worlds without loading any additional worlds.
#[api]
pub fn loaded(ctx: &HostContext<'_>) -> HostResult<Vec<World>> {
    Ok(ctx.require_server()?.worlds.load().to_vec())
}

/// Looks up a loaded world by dimension key or custom world name.
#[api]
pub fn by_name(ctx: &HostContext<'_>, name: &str) -> HostResult<Option<World>> {
    Ok(ctx.require_server()?.get_world_by_name(name))
}

/// Returns a snapshot of the players in this world. The caller keeps the world handle.
#[api(method)]
#[must_use]
pub fn players(world: &World) -> Vec<Player> {
    world.players.load().to_vec()
}

/// Counts the players in this world without allocating player handles.
#[api(resource_method)]
#[must_use]
pub fn player_count(world: &World) -> u32 {
    world.players.load().len() as u32
}

#[api(import = "server", name = "dimension")]
pub type Dimension = pumpkin_data::dimension::Dimension;

/// Opens a world by storage name and dimension, creating it if necessary.
///
/// The seed only applies to new worlds. Reopening a loaded world returns
/// another handle to the same instance. Invalid names and storage failures
/// are reported to the caller.
#[api(blocking)]
pub fn open(
    ctx: &HostContext<'_>,
    name: String,
    dimension: Dimension,
    seed: Option<i64>,
) -> HostResult<Result<World, String>> {
    Ok(ctx
        .require_server()?
        .try_create_world_with_seed(name, dimension, seed))
}

/// Saves and unloads a world by name or dimension key. The primary world
/// and worlds with online players cannot be unloaded.
#[api]
pub async fn unload(ctx: &HostContext<'_>, name: &str) -> HostResult<Result<(), String>> {
    Ok(ctx.require_server()?.unload_world(name).await)
}

/// Returns the storage folder name.
#[api(resource_method)]
#[must_use]
pub fn name(world: &World) -> String {
    world.get_world_name().to_owned()
}

/// Identifies this loaded world instance. Reloading the world assigns a new UUID.
#[api(resource_method)]
#[must_use]
pub fn unique_id(world: &World) -> Uuid {
    world.uuid.into()
}

/// Returns the world generation seed with its original signed bit pattern.
#[api(resource_method)]
#[must_use]
pub fn seed(world: &World) -> i64 {
    world.level.seed.0 as i64
}

/// Returns the dimension key, for example `minecraft:overworld`.
#[api(resource_method)]
#[must_use]
pub fn dimension_key(world: &World) -> String {
    world.dimension.minecraft_name.to_string()
}

/// Returns the daylight clock in ticks, without reducing it to a single day.
#[api(resource_method)]
#[must_use]
pub fn time_of_day(world: &World) -> i64 {
    world.get_time_of_day()
}

/// Changes the daylight clock and synchronizes it with players.
#[api(resource_method)]
pub fn set_time_of_day(world: &World, time: i64) {
    world.set_time_of_day(time);
}

/// Returns the world's age in ticks, independently of the daylight clock.
#[api(resource_method)]
#[must_use]
pub fn age(world: &World) -> i64 {
    world.get_world_age()
}

/// Changes the world age in ticks. Negative values are clamped to zero.
#[api(resource_method)]
pub fn set_age(world: &World, age: i64) {
    let snapshot = {
        let mut clock = world
            .level_time
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        clock.world_age = age.max(0);
        clock.clone()
    };
    snapshot.send_time(world);
}

/// Saves this world's loaded data without unloading the world.
#[api(resource_method)]
pub async fn save(world: &World) {
    world.save().await;
}

#[api(import = "common", name = "nbt-tree")]
pub type NbtInput = crate::world::NbtInput;
#[api(import = "common", name = "nbt-tree")]
pub type NbtOutput = crate::world::NbtOutput;

/// Stores a namespaced NBT value. An invalid tree leaves the previous value intact.
#[api(resource_method)]
pub fn set_custom_data(
    world: &World,
    namespace: &str,
    key: &str,
    value: NbtInput,
) -> Result<(), String> {
    world.set_custom_data(namespace, key, value?);
    Ok(())
}

/// Returns a copy of the stored NBT value, or none if the key is absent.
#[api(resource_method)]
#[must_use]
pub fn custom_data(world: &World, namespace: &str, key: &str) -> Option<NbtOutput> {
    world.get_custom_data(namespace, key)
}

/// Removes the key if present, leaving other namespaces untouched.
#[api(resource_method)]
pub fn remove_custom_data(world: &World, namespace: &str, key: &str) {
    world.remove_custom_data(namespace, key);
}

/// Returns whether the namespace contains the key.
#[api(resource_method)]
#[must_use]
pub fn has_custom_data(world: &World, namespace: &str, key: &str) -> bool {
    world.has_custom_data(namespace, key)
}

#[api(import = "game-rules", name = "game-rule")]
pub type Rule = &'static pumpkin_data::game_rules::GameRule;
#[api(import = "game-rules", name = "game-rule-value")]
pub type RuleValue = pumpkin_data::game_rules::GameRuleValue<i64, bool>;
#[api(import = "world", name = "world-difficulty", structural)]
pub type Difficulty = pumpkin_util::Difficulty;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;
#[api(import = "world", name = "world-spawn-location", structural)]
pub type SpawnLocation = WorldSpawn;

#[derive(Clone, Copy)]
pub struct WorldSpawn {
    pub pos: BlockPos,
    pub yaw: f32,
    pub pitch: f32,
}

/// Returns the shared spawn position, yaw and pitch.
#[api(resource_method)]
#[must_use]
pub fn spawn_location(world: &World) -> SpawnLocation {
    let (pos, yaw, pitch) = world.get_spawn_location();
    WorldSpawn { pos, yaw, pitch }
}

/// Updates the shared spawn in this dimension without moving players.
#[api(resource_method)]
pub fn set_spawn_location(world: &World, location: SpawnLocation) {
    let WorldSpawn { pos, yaw, pitch } = location;
    world.level_info.rcu(|current| {
        let mut info = (**current).clone();
        info.spawn_dimension = world.dimension.minecraft_name.to_string();
        info.spawn_x = pos.0.x;
        info.spawn_y = pos.0.y;
        info.spawn_z = pos.0.z;
        info.spawn_yaw = yaw;
        info.spawn_pitch = pitch;
        info
    });
}

/// Returns the configured difficulty of this world.
#[api(resource_method)]
#[must_use]
pub fn difficulty(world: &World) -> Difficulty {
    world.level_info.load().difficulty
}

/// Changes the difficulty for this world.
#[api(resource_method)]
pub fn set_difficulty(world: &World, difficulty: Difficulty) {
    world.set_difficulty(difficulty);
}

/// Reads the current boolean or integer value of a game rule.
#[api(resource_method, name = "game-rule")]
#[must_use]
pub fn rule(world: &World, rule: Rule) -> RuleValue {
    world.get_game_rule(rule)
}

/// Returns false if the rule is disabled, the type is wrong or the value is out of range.
#[api(resource_method, name = "set-game-rule")]
#[must_use]
pub fn set_rule(world: &World, rule: Rule, value: RuleValue) -> bool {
    world.set_game_rule(rule, value)
}
