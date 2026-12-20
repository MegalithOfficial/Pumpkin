use crate::{HostContext, HostResult, uuid::Uuid};
use pumpkin_core::data::SaveJSONConfiguration;
use pumpkin_data::translation;
use pumpkin_macros::api;
use std::sync::atomic::Ordering;

pub const API_SINCE: &str = "0.3.0";

/// A player entry in the server whitelist.
#[api]
pub struct WhitelistEntry {
    pub uuid: Uuid,
    pub name: String,
}

/// Returns whether the server whitelist is enabled.
#[api]
pub fn is_enabled(ctx: &HostContext<'_>) -> HostResult<bool> {
    Ok(ctx.require_server()?.white_list.load(Ordering::Relaxed))
}

/// Enables or disables the whitelist, enforcing it immediately when configured.
#[api(blocking)]
pub fn set_enabled(ctx: &HostContext<'_>, enabled: bool) -> HostResult<()> {
    let server = ctx.require_server()?;
    server.white_list.store(enabled, Ordering::Relaxed);
    if enabled && server.basic_config.enforce_whitelist {
        // A kick can dispatch plugin callbacks. Release the config guard first.
        let players: Vec<_> = {
            let list = server
                .data
                .whitelist_config
                .read()
                .map_err(|_| "Whitelist unavailable")?;
            server
                .get_all_players()
                .into_iter()
                .filter(|p| !list.is_whitelisted(&p.gameprofile))
                .collect()
        };
        for player in players {
            player.kick(
                pumpkin_core::net::DisconnectReason::Kicked,
                &pumpkin_macros::translate_cross!(
                    translation::java::MULTIPLAYER_DISCONNECT_NOT_WHITELISTED,
                    translation::bedrock::DISCONNECT_KICKED
                ),
            );
        }
    }
    Ok(())
}

/// Checks whether a player UUID is on the whitelist.
#[api]
pub fn is_whitelisted(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    let uuid = uuid::Uuid::from(id);
    let config = ctx
        .require_server()?
        .data
        .whitelist_config
        .read()
        .map_err(|_| "Whitelist unavailable")?;
    Ok(config.whitelist.iter().any(|entry| entry.uuid == uuid))
}

/// Adds a player and returns whether a new entry was added.
#[api(blocking)]
pub fn add_player(ctx: &HostContext<'_>, name: String, id: Uuid) -> HostResult<bool> {
    let uuid = uuid::Uuid::from(id);
    let mut config = ctx
        .require_server()?
        .data
        .whitelist_config
        .write()
        .map_err(|_| "Whitelist unavailable")?;
    if config.whitelist.iter().any(|entry| entry.uuid == uuid) {
        return Ok(false);
    }
    config
        .whitelist
        .push(pumpkin_config::whitelist::WhitelistEntry::new(uuid, name));
    config.save();
    Ok(true)
}

/// Removes a player and returns whether an entry was present.
#[api(blocking)]
pub fn remove_player(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    let uuid = uuid::Uuid::from(id);
    let mut config = ctx
        .require_server()?
        .data
        .whitelist_config
        .write()
        .map_err(|_| "Whitelist unavailable")?;
    let Some(index) = config.whitelist.iter().position(|entry| entry.uuid == uuid) else {
        return Ok(false);
    };
    config.whitelist.remove(index);
    config.save();
    Ok(true)
}

/// Returns all whitelisted players in configuration order.
#[api]
pub fn list_entries(ctx: &HostContext<'_>) -> HostResult<Vec<WhitelistEntry>> {
    let config = ctx
        .require_server()?
        .data
        .whitelist_config
        .read()
        .map_err(|_| "Whitelist unavailable")?;
    Ok(config
        .whitelist
        .iter()
        .map(|entry| WhitelistEntry {
            uuid: entry.uuid.into(),
            name: entry.name.clone(),
        })
        .collect())
}
