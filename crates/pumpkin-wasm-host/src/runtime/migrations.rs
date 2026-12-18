//! Semantic conversions for legacy guest operations.
use crate::{
    pumpkin::plugin::{
        bans::{BanOptions, HostWithStore},
        player::{BanIpOptions, BanPlayerOptions, Player},
        uuid::Uuid,
        world::World,
    },
    state::PluginHostState,
};
use wasmtime::component::{Accessor, HasSelf, Resource};

pub(super) async fn ban_player(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    name: String,
    id: Uuid,
    options: BanPlayerOptions,
) -> wasmtime::Result<()> {
    let options = accessor.with(|mut host| ban_player_options(host.get(), options))?;
    <HasSelf<PluginHostState> as HostWithStore<PluginHostState>>::ban_player(
        accessor, name, id, options,
    )
    .await
}

pub(super) async fn ban_ip(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    ip: String,
    options: BanIpOptions,
) -> wasmtime::Result<()> {
    let options = accessor.with(|mut host| ban_ip_options(host.get(), options))?;
    <HasSelf<PluginHostState> as HostWithStore<PluginHostState>>::ban_ip(accessor, ip, options)
        .await
}

// Legacy durations start before the call queues for blocking execution.
fn legacy_expiry(
    absolute: Option<String>,
    seconds: Option<u64>,
) -> wasmtime::Result<Option<String>> {
    if seconds.is_none() {
        return Ok(absolute);
    }
    Ok(pumpkin_plugin_host::bans::parse_ban_expiry(None, seconds)
        .map_err(wasmtime::Error::msg)?
        .map(|time| time.format(&time::format_description::well_known::Rfc3339))
        .transpose()?)
}

fn ban_player_options(
    state: &mut PluginHostState,
    options: BanPlayerOptions,
) -> wasmtime::Result<BanOptions> {
    Ok(BanOptions {
        reason: options
            .reason
            .map(|r| state.take(r))
            .transpose()?
            .map(pumpkin_util::text::TextComponent::to_pretty_console),
        source: options.source,
        expires_at_utc: legacy_expiry(options.expires_at_utc, options.duration_seconds)?,
        duration_seconds: None,
        kick: options.kick_if_online,
        log_to_console: options.log_to_console,
    })
}

fn ban_ip_options(
    state: &mut PluginHostState,
    options: BanIpOptions,
) -> wasmtime::Result<BanOptions> {
    ban_player_options(
        state,
        BanPlayerOptions {
            reason: options.reason,
            source: options.source,
            expires_at_utc: options.expires_at_utc,
            duration_seconds: options.duration_seconds,
            kick_if_online: options.kick_matching_players,
            log_to_console: options.log_to_console,
        },
    )
}

// The released methods transfer ownership of the world even for a query.
pub(super) fn world_players(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<Vec<Resource<Player>>> {
    let world = state.take(world)?;
    state.add_many(pumpkin_plugin_host::worlds::players(&world))
}

pub(super) fn world_player_count(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<u32> {
    let world = state.take(world)?;
    Ok(pumpkin_plugin_host::worlds::player_count(&world))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_conversion_consumes_the_owned_reason() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let options = BanIpOptions {
            reason: Some(state.add(pumpkin_util::text::TextComponent::text("expired"))?),
            source: None,
            expires_at_utc: None,
            duration_seconds: Some(u64::MAX),
            kick_matching_players: false,
            log_to_console: false,
        };
        assert!(ban_ip_options(&mut state, options).is_err());
        assert!(state.resource_table.is_empty());
        Ok(())
    }
}
