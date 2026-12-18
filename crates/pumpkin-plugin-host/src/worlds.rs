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
