use crate::{HostContext, HostResult};
use pumpkin_core::{command::CommandSender, plugin::permissions::SERVER_SHUTDOWN};
use pumpkin_macros::api;

pub const API_SINCE: &str = "0.3.0";

#[api(import = "server", name = "difficulty")]
pub type Difficulty = pumpkin_util::Difficulty;

#[api(import = "common", name = "game-mode")]
pub type GameMode = pumpkin_util::GameMode;

/// Sets the player idle timeout in minutes. Zero disables the timeout.
#[api]
pub fn set_idle_timeout(ctx: &HostContext<'_>, minutes: i32) -> HostResult<()> {
    ctx.require_server()?
        .player_idle_timeout
        .store(minutes, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

/// Sets the target rate in ticks per second and updates connected clients.
/// The server clamps the requested rate to its supported range.
#[api]
pub fn set_tick_rate(ctx: &HostContext<'_>, tick_rate: f32) -> HostResult<()> {
    let server = ctx.require_server()?;
    server.tick_rate_manager.set_tick_rate(server, tick_rate);
    Ok(())
}

/// Freezes or resumes normal simulation ticks and updates connected clients.
#[api]
pub fn set_tick_frozen(ctx: &HostContext<'_>, frozen: bool) -> HostResult<()> {
    let server = ctx.require_server()?;
    server.tick_rate_manager.set_frozen(server, frozen);
    Ok(())
}

/// Changes the difficulty lock and notifies connected clients. The difficulty itself is unchanged.
#[api(blocking)]
pub fn set_difficulty_locked(ctx: &HostContext<'_>, locked: bool) -> HostResult<()> {
    ctx.require_server()?.set_difficulty_locked(locked);
    Ok(())
}

/// Saves world and player data. Returns the first error if any save fails.
/// Data written before a failure remains saved.
#[api]
pub async fn save_all(ctx: &HostContext<'_>) -> HostResult<Result<(), String>> {
    Ok(ctx.require_server()?.save_all().await)
}

/// Requests shutdown with the `server.shutdown` permission. If `save` is true,
/// the server saves first. A missing permission or failed save returns an error
/// and leaves the server running.
#[api]
pub async fn shutdown(ctx: &HostContext<'_>, save: bool) -> HostResult<Result<(), String>> {
    let server = ctx.require_server()?;
    if !ctx.permissions.iter().any(|p| p == SERVER_SHUTDOWN) {
        return Ok(Err(format!(
            "Plugin lacks required `{SERVER_SHUTDOWN}` permission to shut down the server"
        )));
    }
    if save && let Err(error) = server.save_all().await {
        return Ok(Err(error));
    }
    server.stop();
    Ok(Ok(()))
}

/// Changes the server difficulty even when it is locked and notifies connected players.
/// Hardcore servers always use hard difficulty.
#[api(blocking)]
pub fn set_difficulty(ctx: &HostContext<'_>, difficulty: Difficulty) -> HostResult<()> {
    ctx.require_server()?.set_difficulty(difficulty, true);
    Ok(())
}

/// Sets the default game mode for new players. Connected players keep their current mode.
#[api]
pub fn set_default_game_mode(ctx: &HostContext<'_>, mode: GameMode) -> HostResult<()> {
    ctx.require_server()?
        .defaultgamemode
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .gamemode = mode;
    Ok(())
}

#[api(resource = "player")]
pub type Player = crate::players::Player;

/// Dispatches a command with console privileges. Only pass trusted input.
/// Completion means the dispatcher returned, including when the command was rejected.
#[api(blocking)]
pub fn execute_as_console(ctx: &HostContext<'_>, command: &str) -> HostResult<()> {
    dispatch(ctx, command, CommandSender::Console)
}

/// Dispatches a command using the player's position and permissions.
/// The caller keeps the player handle.
#[api(blocking)]
pub fn execute_as_player(ctx: &HostContext<'_>, player: &Player, command: &str) -> HostResult<()> {
    dispatch(ctx, command, CommandSender::Player(player.clone()))
}

/// Shared dispatch path for borrowed and transferred command senders.
pub fn dispatch(ctx: &HostContext<'_>, command: &str, sender: CommandSender) -> HostResult<()> {
    let server = ctx.require_server()?;
    server
        .command_dispatcher
        .load()
        .handle_command(&sender.into_source(server), command);
    Ok(())
}

#[api(import = "player", mapped)]
pub type ServerLink = (pumpkin_protocol::Label, String);

/// Replaces the pause menu links for all connected players. An empty list clears the links.
/// Each custom label transfers its text component to the host.
#[api]
pub fn broadcast_links(ctx: &HostContext<'_>, links: Vec<ServerLink>) -> HostResult<()> {
    let server = ctx.require_server()?;
    with_protocol_links(links, |view| server.broadcast_server_links(view));
    Ok(())
}

/// Packet labels are moved into the view while the destination URLs stay alive.
pub fn with_protocol_links(
    links: Vec<ServerLink>,
    send: impl FnOnce(&[pumpkin_protocol::Link<'_>]),
) {
    let (labels, urls): (Vec<_>, Vec<_>) = links.into_iter().unzip();
    let view: Vec<_> = labels
        .into_iter()
        .zip(&urls)
        .map(|(label, url)| pumpkin_protocol::Link::new(label, url))
        .collect();
    send(&view);
}
