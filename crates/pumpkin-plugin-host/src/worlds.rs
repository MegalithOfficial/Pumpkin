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
#[api]
#[must_use]
pub fn players(world: &World) -> Vec<Player> {
    world.players.load().to_vec()
}

/// Counts the players in this world without allocating player handles.
#[api]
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
