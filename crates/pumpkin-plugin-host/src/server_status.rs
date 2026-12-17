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

/// Estimates ticks per second from the average tick duration. Returns zero
/// before timing data is available. Use `get-tick-info` for the configured rate.
#[api]
pub fn get_tps(ctx: &HostContext<'_>) -> HostResult<f64> {
    Ok(ctx.require_server()?.get_tps())
}

/// Returns the configured Java player limit, including slots that are currently occupied.
#[api]
pub fn get_max_players(ctx: &HostContext<'_>) -> HostResult<u32> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.max_players)
}

/// Returns whether hardcore mode is enabled in the server configuration.
#[api]
pub fn is_hardcore(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.hardcore)
}

/// Returns whether the Java server authenticates players with the session service.
#[api]
pub fn is_online_mode(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.online_mode)
}

/// Returns the configured Java server list message before formatting.
#[api]
pub fn get_motd(ctx: &HostContext<'_>) -> HostResult<String> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.motd.clone())
}

/// Returns whether the server configuration allows travel to the Nether.
#[api]
pub fn is_nether_allowed(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.allow_nether)
}

/// Returns whether the server configuration allows travel to the End.
#[api]
pub fn is_end_allowed(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.allow_end)
}

/// Returns the configured Java view distance in chunks.
#[api]
pub fn get_view_distance(ctx: &HostContext<'_>) -> HostResult<u8> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.view_distance.get())
}

/// Returns the configured Java simulation distance in chunks.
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

/// Returns the spawn protection radius in blocks. Zero disables protection.
#[api]
pub fn get_spawn_protection_radius(ctx: &HostContext<'_>) -> HostResult<u32> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.spawn_protection)
}

/// Returns the configured Java bind port. This can differ from the public port behind a proxy.
#[api]
pub fn get_port(ctx: &HostContext<'_>) -> HostResult<u16> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.networking.java.address.port())
}

/// Returns the Java Edition version targeted by this server build.
#[api]
#[must_use]
pub fn get_minecraft_version() -> String {
    pumpkin_data::packet::CURRENT_MC_VERSION.to_string()
}

/// Returns whether the server allows players to damage one another.
#[api]
pub fn is_pvp_enabled(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.advanced_config.pvp.enabled)
}

/// Returns whether the server enforces the whitelist for connected players.
/// Use `whitelist.is-enabled` to check whether joining requires a whitelist entry.
#[api]
pub fn is_whitelist_enforced(ctx: &HostContext<'_>) -> HostResult<bool> {
    let server = ctx.require_server()?;
    Ok(server.basic_config.enforce_whitelist)
}

/// Returns the idle timeout in minutes. Zero disables automatic disconnection.
#[api]
pub fn get_idle_timeout(ctx: &HostContext<'_>) -> HostResult<i32> {
    let server = ctx.require_server()?;
    Ok(server
        .player_idle_timeout
        .load(std::sync::atomic::Ordering::Relaxed))
}

/// Host system details visible to the calling plugin. A missing field can mean
/// the plugin lacks permission or the operating system did not supply a value.
#[api]
pub struct SysInfo {
    /// Number of logical CPUs visible to the server.
    pub cpu_count: Option<u32>,
    /// Total system memory in bytes.
    pub total_memory: Option<u64>,
    /// System memory in use in bytes, including other processes.
    pub used_memory: Option<u64>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    /// Pumpkin build version, available without system information permissions.
    pub pumpkin_version: String,
}

/// Reads system details off the server thread. The `sys.info` permission grants
/// access to all fields. Plugins can request `sys.info.cpu`, `sys.info.ram` or
/// `sys.info.os` separately to limit access.
#[api(blocking)]
pub fn get_sys_info(ctx: &HostContext<'_>) -> SysInfo {
    use pumpkin_core::plugin::permissions;
    use sysinfo::System;

    let has = |permission: &str| ctx.permissions.iter().any(|p| p == permission);
    let full = has(permissions::SYS_INFO);
    let cpu = full || has(permissions::SYS_INFO_CPU);
    let ram = full || has(permissions::SYS_INFO_RAM);
    let os = full || has(permissions::SYS_INFO_OS);
    let system = if cpu || ram {
        System::new_all().ok()
    } else {
        None
    };
    let memory = system.as_ref().filter(|_| ram);
    SysInfo {
        cpu_count: system
            .as_ref()
            .filter(|_| cpu)
            .and_then(|s| u32::try_from(s.cpus().len()).ok()),
        total_memory: memory.map(System::total_memory),
        used_memory: memory.map(System::used_memory),
        os_name: os.then(System::name).and_then(Result::ok),
        os_version: os.then(System::os_version).and_then(Result::ok),
        pumpkin_version: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

/// A snapshot of the tick scheduler and recent tick durations.
#[api]
pub struct ServerTickInfo {
    /// Configured target in ticks per second.
    pub tick_rate: f32,
    /// Whether normal simulation ticks are paused.
    pub is_frozen: bool,
    /// Whether the server is running ticks as fast as possible.
    pub is_sprinting: bool,
    /// Whether the server is advancing a limited number of ticks while frozen.
    pub is_stepping: bool,
    /// Average time spent processing a tick, in milliseconds.
    pub average_tick_time: f64,
    /// Server tick counter at the time of the query.
    pub tick_count: i32,
    /// Recent tick durations in nanoseconds, in the order stored in the circular buffer.
    pub tick_times_nanos: Vec<i64>,
}

/// Returns a snapshot of tick timing and tick rate controls.
#[api]
pub fn get_tick_info(ctx: &HostContext<'_>) -> HostResult<ServerTickInfo> {
    let server = ctx.require_server()?;
    let ticks = &server.tick_rate_manager;
    Ok(ServerTickInfo {
        tick_rate: ticks.tickrate(),
        is_frozen: ticks.is_frozen(),
        is_sprinting: ticks.is_sprinting(),
        is_stepping: ticks.is_stepping_forward(),
        average_tick_time: server.get_mspt(),
        tick_count: server.tick_count.load(std::sync::atomic::Ordering::Relaxed),
        tick_times_nanos: server.get_tick_times_nanos_copy().to_vec(),
    })
}

/// A sound in this server build's registry.
#[api]
pub struct SoundEntry {
    /// Numeric sound ID for this server build.
    pub id: u32,
    pub name: String,
}

/// Lists the sounds in the built-in registry. Store names if they must survive server upgrades.
#[api]
#[must_use]
pub fn list_sounds() -> Vec<SoundEntry> {
    pumpkin_data::sound::Sound::slice()
        .iter()
        .map(|s| SoundEntry {
            id: *s as u32,
            name: s.to_name().to_string(),
        })
        .collect()
}

/// Returns the configured Java bind IP without the port. A wildcard address may be returned.
#[api]
pub fn get_java_ip(ctx: &HostContext<'_>) -> HostResult<String> {
    Ok(ctx
        .require_server()?
        .advanced_config
        .networking
        .java
        .address
        .ip()
        .to_string())
}

/// Returns the `NetherNet` bind address when Bedrock and `NetherNet` are enabled.
#[api]
pub fn get_bedrock_ip(ctx: &HostContext<'_>) -> HostResult<Option<String>> {
    let bedrock = &ctx.require_server()?.advanced_config.networking.bedrock;
    Ok((bedrock.enabled && bedrock.nethernet.enabled)
        .then(|| bedrock.nethernet.address.ip().to_string()))
}

/// Checks whether a loaded world matches the given dimension name or storage path.
#[api]
pub fn has_world(ctx: &HostContext<'_>, name: &str) -> HostResult<bool> {
    Ok(ctx.require_server()?.get_world_by_name(name).is_some())
}

/// Lists the identifiers of the built-in advancements.
#[api]
pub fn get_all_advancement_ids() -> Vec<String> {
    pumpkin_data::Advancement::get_identifier_list()
        .iter()
        .map(ToString::to_string)
        .collect()
}

#[api(import = "server")]
pub type Difficulty = pumpkin_util::Difficulty;

#[api(import = "common")]
pub type GameMode = pumpkin_util::GameMode;

/// Returns the server difficulty. Individual worlds can have a different difficulty.
#[api]
pub fn get_difficulty(ctx: &HostContext<'_>) -> HostResult<Difficulty> {
    Ok(ctx.require_server()?.get_difficulty())
}

/// Returns the game mode used for players without a saved game mode.
#[api]
pub fn get_default_game_mode(ctx: &HostContext<'_>) -> HostResult<GameMode> {
    Ok(ctx
        .require_server()?
        .defaultgamemode
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .gamemode)
}
