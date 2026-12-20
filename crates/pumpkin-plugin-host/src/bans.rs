use crate::{HostContext, HostResult, uuid::Uuid};
use pumpkin_core::data::{
    SaveJSONConfiguration, banlist_serializer as data, banned_ip::BannedIpList,
    banned_player::BannedPlayerList,
};
use pumpkin_macros::api;
use pumpkin_util::text::TextComponent;
use std::{net::IpAddr, sync::RwLockWriteGuard};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

pub const API_SINCE: &str = "0.3.0";

#[api(resource = "player")]
pub type Player = crate::players::Player;

/// Selects the identity to ban using a live player handle.
#[api]
#[derive(Clone, Copy)]
pub enum BanTarget {
    Profile,
    Ip,
}

/// Settings for a server-wide player or IP ban.
#[api]
pub struct BanOptions {
    /// Plain text stored in the ban list and displayed when kicking players.
    pub reason: Option<String>,
    pub source: Option<String>,
    /// Optional expiration time in RFC 3339 format.
    pub expires_at_utc: Option<String>,
    /// Seconds from now. Takes precedence over an absolute expiration.
    pub duration_seconds: Option<u64>,
    /// Immediately disconnect matching online players.
    pub kick: bool,
    pub log_to_console: bool,
}

#[api]
pub struct BannedPlayerEntry {
    pub uuid: Uuid,
    pub name: String,
    pub created: String,
    pub source: String,
    pub expires: Option<String>,
    pub reason: String,
}

#[api]
pub struct BannedIpEntry {
    pub ip: String,
    pub created: String,
    pub source: String,
    pub expires: Option<String>,
    pub reason: String,
}

impl From<&data::BannedPlayerEntry> for BannedPlayerEntry {
    fn from(e: &data::BannedPlayerEntry) -> Self {
        Self {
            uuid: e.uuid.into(),
            name: e.name.clone(),
            created: e.created.format(&Rfc3339).unwrap_or_default(),
            source: e.source.clone(),
            expires: e.expires.and_then(|t| t.format(&Rfc3339).ok()),
            reason: e.reason.clone(),
        }
    }
}
impl From<&data::BannedIpEntry> for BannedIpEntry {
    fn from(e: &data::BannedIpEntry) -> Self {
        Self {
            ip: e.ip.to_string(),
            created: e.created.format(&Rfc3339).unwrap_or_default(),
            source: e.source.clone(),
            expires: e.expires.and_then(|t| t.format(&Rfc3339).ok()),
            reason: e.reason.clone(),
        }
    }
}

/// A relative duration overrides the timestamp. Invalid deadlines must not produce permanent bans.
pub fn parse_ban_expiry(
    expires: Option<&str>,
    duration: Option<u64>,
) -> HostResult<Option<OffsetDateTime>> {
    const OVERFLOW: &str = "Ban duration out of range";
    if let Some(duration) = duration {
        let seconds = i64::try_from(duration).map_err(|_| OVERFLOW)?;
        return OffsetDateTime::now_utc()
            .checked_add(time::Duration::seconds(seconds))
            .map(Some)
            .ok_or(OVERFLOW);
    }
    let Some(text) = expires else { return Ok(None) };
    if text.eq_ignore_ascii_case("forever") || text.is_empty() {
        return Ok(None);
    }
    let legacy = time::macros::format_description!(
        "[year]-[month]-[day] [hour]:[minute]:[second][offset_hour sign:mandatory]:[offset_minute]"
    );
    OffsetDateTime::parse(text, &Rfc3339)
        .or_else(|_| OffsetDateTime::parse(text, legacy))
        .map(Some)
        .map_err(|_| "Invalid ban expiration timestamp")
}

fn players<'a>(ctx: &HostContext<'a>) -> HostResult<RwLockWriteGuard<'a, BannedPlayerList>> {
    ctx.require_server()?
        .data
        .banned_player_list
        .write()
        .map_err(|_| "Player ban list unavailable")
}

fn ips<'a>(ctx: &HostContext<'a>) -> HostResult<RwLockWriteGuard<'a, BannedIpList>> {
    ctx.require_server()?
        .data
        .banned_ip_list
        .write()
        .map_err(|_| "IP ban list unavailable")
}

fn active_players<'a>(ctx: &HostContext<'a>) -> HostResult<RwLockWriteGuard<'a, BannedPlayerList>> {
    let now = OffsetDateTime::now_utc();
    let mut list = players(ctx)?;
    let count = list.banned_players.len();
    list.banned_players
        .retain(|e| e.expires.is_none_or(|t| t > now));
    if list.banned_players.len() != count {
        list.save();
    }
    Ok(list)
}

fn active_ips<'a>(ctx: &HostContext<'a>) -> HostResult<RwLockWriteGuard<'a, BannedIpList>> {
    let now = OffsetDateTime::now_utc();
    let mut list = ips(ctx)?;
    let count = list.banned_ips.len();
    list.banned_ips
        .retain(|e| e.expires.is_none_or(|t| t > now));
    if list.banned_ips.len() != count {
        list.save();
    }
    Ok(list)
}

fn address(ip: &str) -> HostResult<IpAddr> {
    ip.parse().map_err(|_| "Invalid IP address")
}

/// Checks whether a player currently has an active ban.
#[api(blocking)]
pub fn is_player_banned(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    let uuid = uuid::Uuid::from(id);
    Ok(active_players(ctx)?
        .banned_players
        .iter()
        .any(|e| e.uuid == uuid))
}
/// Returns the active ban for a player, if any.
#[api(blocking)]
pub fn get_player_ban(ctx: &HostContext<'_>, id: Uuid) -> HostResult<Option<BannedPlayerEntry>> {
    let uuid = uuid::Uuid::from(id);
    Ok(active_players(ctx)?
        .banned_players
        .iter()
        .find(|e| e.uuid == uuid)
        .map(BannedPlayerEntry::from))
}
/// Returns all currently active player bans.
#[api(blocking)]
pub fn list_player_bans(ctx: &HostContext<'_>) -> HostResult<Vec<BannedPlayerEntry>> {
    Ok(active_players(ctx)?
        .banned_players
        .iter()
        .map(BannedPlayerEntry::from)
        .collect())
}
/// Removes the first matching player ban and reports whether one existed.
#[api(blocking)]
pub fn unban_player(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    let uuid = uuid::Uuid::from(id);
    let mut list = players(ctx)?;
    let Some(pos) = list.banned_players.iter().position(|e| e.uuid == uuid) else {
        return Ok(false);
    };
    list.banned_players.remove(pos);
    list.save();
    Ok(true)
}
/// Checks whether an IP address currently has an active ban.
#[api(blocking)]
pub fn is_ip_banned(ctx: &HostContext<'_>, ip: &str) -> HostResult<bool> {
    let ip = address(ip)?;
    Ok(active_ips(ctx)?.banned_ips.iter().any(|e| e.ip == ip))
}
/// Returns the active ban for an IP address, if any.
#[api(blocking)]
pub fn get_ip_ban(ctx: &HostContext<'_>, ip: &str) -> HostResult<Option<BannedIpEntry>> {
    let ip = address(ip)?;
    Ok(active_ips(ctx)?
        .banned_ips
        .iter()
        .find(|e| e.ip == ip)
        .map(BannedIpEntry::from))
}
/// Returns all currently active IP bans.
#[api(blocking)]
pub fn list_ip_bans(ctx: &HostContext<'_>) -> HostResult<Vec<BannedIpEntry>> {
    Ok(active_ips(ctx)?
        .banned_ips
        .iter()
        .map(BannedIpEntry::from)
        .collect())
}
/// Removes the first matching IP ban and reports whether one existed.
#[api(blocking)]
pub fn unban_ip(ctx: &HostContext<'_>, ip: &str) -> HostResult<bool> {
    let ip = address(ip)?;
    let mut list = ips(ctx)?;
    let Some(pos) = list.banned_ips.iter().position(|e| e.ip == ip) else {
        return Ok(false);
    };
    list.banned_ips.remove(pos);
    list.save();
    Ok(true)
}

/// Bans a player's profile or current IP without requiring the guest to look up either.
/// An IP ban can disconnect all players sharing the address. Simulated players have no IP.
#[api(blocking, resource_method, name = "ban")]
pub fn ban_connected(
    ctx: &HostContext<'_>,
    player: &Player,
    target: BanTarget,
    options: BanOptions,
) -> HostResult<()> {
    let server = ctx.require_server()?;
    let expires = parse_ban_expiry(options.expires_at_utc.as_deref(), options.duration_seconds)?;
    ConnectedBan {
        reason: options.reason.map(TextComponent::text),
        source: options.source,
        expires,
        kick: options.kick,
        log_to_console: options.log_to_console,
    }
    .apply(server, player, target);
    Ok(())
}

/// Resolved ban details. Released players supplied formatted kick text and a deadline
/// measured before the blocking task was queued.
pub struct ConnectedBan {
    pub reason: Option<TextComponent>,
    pub source: Option<String>,
    pub expires: Option<OffsetDateTime>,
    pub kick: bool,
    pub log_to_console: bool,
}

impl ConnectedBan {
    pub fn apply(self, server: &pumpkin_core::server::Server, player: &Player, target: BanTarget) {
        let ban = match target {
            BanTarget::Profile => pumpkin_core::entity::player::Player::ban_explicit,
            BanTarget::Ip => pumpkin_core::entity::player::Player::ban_ip_explicit,
        };
        ban(
            player,
            server,
            self.reason,
            self.source,
            self.expires,
            self.kick,
            self.log_to_console,
        );
    }
}

/// Bans an offline or online player by UUID.
#[api(blocking)]
pub fn ban_player(
    ctx: &HostContext<'_>,
    name: &str,
    id: Uuid,
    options: BanOptions,
) -> HostResult<()> {
    let server = ctx.require_server()?;
    let uuid = uuid::Uuid::from(id);
    let reason_text = options
        .reason
        .unwrap_or_else(|| "Banned by plugin.".to_owned());
    let source_name = options.source.unwrap_or_else(|| "Plugin".to_owned());
    let expires = parse_ban_expiry(options.expires_at_utc.as_deref(), options.duration_seconds)?;

    let mut list = players(ctx)?;
    if let Some(existing) = list.banned_players.iter_mut().find(|e| e.uuid == uuid) {
        name.clone_into(&mut existing.name);
        existing.source = source_name;
        existing.expires = expires;
        existing.reason.clone_from(&reason_text);
    } else {
        let entry = data::BannedPlayerEntry {
            uuid,
            name: name.to_owned(),
            created: OffsetDateTime::now_utc(),
            source: source_name,
            expires,
            reason: reason_text.clone(),
        };
        list.banned_players.push(entry);
    }
    list.save();
    drop(list);

    if options.kick
        && let Some(player) = server.get_player_by_uuid(uuid)
    {
        player.kick(
            pumpkin_core::net::DisconnectReason::Kicked,
            &TextComponent::text(reason_text.clone()),
        );
    }

    if options.log_to_console {
        tracing::info!(target: "pumpkin_wasm_host::server", "Banned player {} ({}): {}", name, uuid, reason_text);
    }
    Ok(())
}

/// Bans an IP address and optionally disconnects matching players.
#[api(blocking)]
pub fn ban_ip(ctx: &HostContext<'_>, ip: &str, options: BanOptions) -> HostResult<()> {
    let server = ctx.require_server()?;
    let ip_addr = address(ip)?;
    let reason_text = options
        .reason
        .unwrap_or_else(|| "Banned by plugin.".to_owned());
    let source_name = options.source.unwrap_or_else(|| "Plugin".to_owned());
    let expires = parse_ban_expiry(options.expires_at_utc.as_deref(), options.duration_seconds)?;

    let mut list = ips(ctx)?;
    if let Some(existing) = list.banned_ips.iter_mut().find(|e| e.ip == ip_addr) {
        existing.source = source_name;
        existing.expires = expires;
        existing.reason.clone_from(&reason_text);
    } else {
        let entry = data::BannedIpEntry {
            ip: ip_addr,
            created: OffsetDateTime::now_utc(),
            source: source_name,
            expires,
            reason: reason_text.clone(),
        };
        list.banned_ips.push(entry);
    }
    list.save();
    drop(list);

    if options.kick {
        for player in server.get_all_players() {
            if player.client.address().ip() == ip_addr {
                player.kick(
                    pumpkin_core::net::DisconnectReason::Kicked,
                    &TextComponent::text(reason_text.clone()),
                );
            }
        }
    }

    if options.log_to_console {
        tracing::info!(target: "pumpkin_wasm_host::server", "Banned IP {}: {}", ip_addr, reason_text);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_expiry_takes_precedence_and_overflow_is_an_error() {
        assert!(parse_ban_expiry(Some("forever"), Some(60)).is_ok_and(|value| value.is_some()));
        assert!(parse_ban_expiry(None, Some(u64::MAX)).is_err());
        assert!(parse_ban_expiry(None, Some(i64::MAX as u64)).is_err());
        assert!(parse_ban_expiry(Some("invalid"), None).is_err());
        assert_eq!(
            parse_ban_expiry(Some("1970-01-01 01:00:00+01:00"), None),
            Ok(Some(OffsetDateTime::UNIX_EPOCH))
        );
    }
}
