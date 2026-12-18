use crate::{HostContext, HostResult, uuid::Uuid};
use pumpkin_macros::api;
use std::sync::Arc;

#[api(resource = "player")]
pub type Player = Arc<pumpkin_core::entity::player::Player>;

/// Returns handles for the players currently online across all worlds.
/// Players can disconnect after the snapshot is taken.
#[api]
pub fn online(ctx: &HostContext<'_>) -> HostResult<Vec<Player>> {
    Ok(ctx.require_server()?.get_all_players())
}

/// Finds an online player by their name.
#[api]
pub fn by_name(ctx: &HostContext<'_>, name: &str) -> HostResult<Option<Player>> {
    Ok(ctx.require_server()?.get_player_by_name(name))
}

/// Finds an online player by their UUID.
#[api]
pub fn by_uuid(ctx: &HostContext<'_>, id: Uuid) -> HostResult<Option<Player>> {
    Ok(ctx.require_server()?.get_player_by_uuid(id.into()))
}
