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

#[api]
pub fn get_max_players(ctx: &HostContext<'_>) -> HostResult<u32> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.max_players)
}

#[api]
pub fn is_hardcore(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.hardcore)
}

#[api]
pub fn is_online_mode(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.online_mode)
}

#[api]
pub fn get_motd(ctx: &HostContext<'_>) -> HostResult<String> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.motd.clone())
}

#[api]
pub fn get_allow_nether(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.allow_nether)
}

#[api]
pub fn get_allow_end(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.allow_end)
}

#[api]
pub fn get_view_distance(ctx: &HostContext<'_>) -> HostResult<u8> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.view_distance.get())
}

#[api]
pub fn get_simulation_distance(ctx: &HostContext<'_>) -> HostResult<u8> {
    let server = ctx.require_server()?;
    Ok(server
        .advanced_config
        .networking
        .java
        .simulation_distance
        .get())
}

#[api]
pub fn get_spawn_protection_radius(ctx: &HostContext<'_>) -> HostResult<u32> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.spawn_protection)
}

#[api]
pub fn get_port(ctx: &HostContext<'_>) -> HostResult<u16> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.address.port())
}

#[api]
#[must_use]
pub fn get_minecraft_version() -> String {
    pumpkin_data::packet::CURRENT_MC_VERSION.to_string()
}

#[api]
pub fn is_pvp_enabled(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.pvp.enabled)
}

#[api]
pub fn is_whitelist_enforced(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.enforce_whitelist)
}

#[api]
pub fn get_idle_timeout(ctx: &HostContext<'_>) -> HostResult<i32> {
    let server = ctx.require_server()?;
    Ok(server
        .player_idle_timeout
        .load(std::sync::atomic::Ordering::Relaxed))
}
