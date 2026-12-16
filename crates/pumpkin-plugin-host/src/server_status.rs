use crate::{HostContext, HostResult};
use pumpkin_macros::api;

/// Returns whether the server difficulty is locked.
#[api]
pub fn is_difficulty_locked(ctx: &HostContext<'_>) -> HostResult<bool> {
    Ok(ctx.require_server()?.level_info.load().difficulty_locked)
}

/// Counts online players across all worlds.
#[api]
pub fn get_player_count(ctx: &HostContext<'_>) -> HostResult<u32> {
    u32::try_from(ctx.require_server()?.get_player_count()).map_err(|_| "Player count out of range")
}

/// Returns the average server tick duration in milliseconds.
#[api]
pub fn get_mspt(ctx: &HostContext<'_>) -> HostResult<f64> {
    Ok(ctx.require_server()?.get_mspt())
}

/// Returns the server tick rate in ticks per second.
#[api]
pub fn get_tps(ctx: &HostContext<'_>) -> HostResult<f64> {
    Ok(ctx.require_server()?.get_tps())
}
