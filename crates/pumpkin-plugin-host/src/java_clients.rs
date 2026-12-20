use crate::{HostResult, uuid::Uuid};
use pumpkin_core::net::java::JavaClient;
use pumpkin_macros::api;
use pumpkin_protocol::java::client::play::{CAddResourcePack, CEntityStatus, CRemoveResourcePack};

#[api(resource = "player")]
pub type JavaPlayer = crate::players::Player;
#[api(resource = "scoreboard")]
pub type Scoreboard = crate::scoreboard::ScoreboardProvider;
#[api(import = "player", name = "java-minecraft-version", structural)]
pub type JavaMinecraftVersion = pumpkin_util::version::JavaMinecraftVersion;

#[api(import = "player", name = "chat-mode", structural)]
pub type ChatMode = pumpkin_core::entity::player::ChatMode;

#[api(import = "player", name = "java-player-settings")]
pub type JavaPlayerSettings = pumpkin_core::net::PlayerConfig;

/// Returns a consistent snapshot of the latest client preferences.
#[api(resource_method)]
#[must_use]
pub fn settings(player: &JavaPlayer) -> JavaPlayerSettings {
    (**player.config.load()).clone()
}

fn client(player: &JavaPlayer) -> HostResult<&JavaClient> {
    player.client.java().ok_or("Not a Java player")
}

/// Returns the Minecraft version negotiated for this Java connection.
#[api(resource_method)]
pub fn version(player: &JavaPlayer) -> HostResult<JavaMinecraftVersion> {
    Ok(client(player)?.version.load())
}

/// Identifies this connection until the player disconnects.
#[api(resource_method)]
pub fn connection_id(player: &JavaPlayer) -> HostResult<u64> {
    Ok(client(player)?.id)
}

/// Returns the client-reported brand or an empty string before it arrives.
#[api(resource_method)]
pub fn brand(player: &JavaPlayer) -> HostResult<String> {
    Ok(client(player)?
        .brand
        .load()
        .as_ref()
        .clone()
        .unwrap_or_default())
}

/// Returns the server address supplied by the client during the handshake.
#[api(resource_method)]
pub fn server_address(player: &JavaPlayer) -> HostResult<String> {
    Ok(client(player)?.server_address.clone())
}

/// Opens the player's scoreboard view. Reading it does not replace the world scoreboard.
#[api(resource_method)]
#[must_use]
pub fn private_scoreboard(player: &JavaPlayer) -> Scoreboard {
    Scoreboard::Player(player.clone())
}

/// Restores the world scoreboard for this player.
#[api(resource_method)]
pub fn reset_scoreboard(player: &JavaPlayer) {
    player.reset_scoreboard();
}

/// Requests deletion for this connection using a full 256-byte message signature.
#[api(resource_method)]
pub fn delete_message(player: &JavaPlayer, signature: &[u8]) -> Result<(), String> {
    let packet = crate::messages::signed_deletion(signature)?;
    player.try_send_client_packet(&packet);
    Ok(())
}

/// Requests deletion by a zero-based index in this client's signature cache.
#[api(resource_method)]
pub fn delete_cached_message(player: &JavaPlayer, index: i32) -> Result<(), String> {
    use pumpkin_protocol::java::client::play::CDeleteChat;
    // The protocol reserves zero for a full signature and encodes an index as index + 1.
    if !(0..i32::from(pumpkin_core::entity::player::MAX_CACHED_SIGNATURES)).contains(&index) {
        return Err("Invalid message signature cache index".into());
    }
    player.try_send_client_packet(&CDeleteChat::from_cache_id(index));
    Ok(())
}

#[api(import = "player")]
pub type ClientGameEvent = pumpkin_protocol::java::client::play::GameEvent;
#[api(import = "entity-statuses")]
pub type EntityStatus = pumpkin_data::entity_status::EntityStatus;

/// Sends a game event to this client only. The event determines how the client interprets the value.
#[api(resource_method)]
pub fn send_game_event(player: &JavaPlayer, event: ClientGameEvent, value: f32) {
    player.send_game_event(event, value);
}

/// Triggers a status or animation for an entity known to this client, without changing server state.
#[api(resource_method)]
pub fn send_entity_status(player: &JavaPlayer, entity_id: i32, status: EntityStatus) {
    player.try_send_client_packet(&CEntityStatus::new(entity_id, (status as u8).cast_signed()));
}

/// Sends a plugin message on a namespaced channel. Supply the payload without packet framing.
#[api(resource_method)]
pub async fn send_custom_payload(player: &JavaPlayer, channel: &str, data: &[u8]) {
    if let Some(java) = player.as_java() {
        java.send_custom_payload(channel, data).await;
    }
}

#[api(import = "player", mapped)]
pub type JavaResourcePack = ResourcePack;

pub struct ResourcePack {
    pub id: uuid::Uuid,
    pub url: String,
    pub hash: String,
    pub forced: bool,
    pub prompt_message: Option<pumpkin_util::text::TextComponent>,
}

/// Requests a resource pack and consumes the optional prompt text.
/// Returning from this call does not mean the client accepted or loaded the pack.
#[api(resource_method)]
pub async fn send_resource_pack(player: &JavaPlayer, pack: JavaResourcePack) {
    player
        .send_client_packet(&CAddResourcePack::new(
            &pack.id,
            &pack.url,
            &pack.hash,
            pack.forced,
            pack.prompt_message,
        ))
        .await;
}

/// Requests removal of the server pack with the given UUID, leaving other packs active.
#[api(resource_method)]
pub async fn remove_resource_pack(player: &JavaPlayer, id: Uuid) {
    player
        .send_client_packet(&CRemoveResourcePack::new(Some(&id.into())))
        .await;
}

/// Requests removal of all server resource packs for this connection.
#[api(resource_method)]
pub async fn clear_resource_packs(player: &JavaPlayer) {
    player
        .send_client_packet(&CRemoveResourcePack::new(None))
        .await;
}

#[api(import = "player", mapped)]
pub type JavaKickOptions = KickOptions;

pub struct KickOptions {
    pub reason: pumpkin_util::text::TextComponent,
    pub log_to_console: bool,
    pub send_packet: bool,
}

/// Requests a disconnect through the cancellable player kick event.
/// The reason text is consumed even when a listener cancels the kick.
#[api(resource_method)]
pub async fn kick(player: &JavaPlayer, options: JavaKickOptions) {
    let reason = options.reason.clone().to_pretty_console();
    if options.log_to_console {
        tracing::info!(
            "Kicking Java player {} ({}): {}",
            player.gameprofile.name,
            player.gameprofile.id,
            reason
        );
    }
    if !crate::players::kick_cancelled(player, reason).await
        && let Some(client) = player.client.java()
    {
        client
            .kick_explicit(&options.reason, options.send_packet)
            .await;
    }
}

#[api(import = "java-dialogs")]
pub type LinkType = pumpkin_protocol::LinkType;

#[api(import = "java-dialogs", mapped)]
pub type Dialog = pumpkin_protocol::java::client::dialog::Dialog;

/// Consumes the dialog and its nested resources, even when a show event cancels delivery.
/// The client must be in the configuration or play phase to receive it.
#[api(resource_method)]
pub async fn show_dialog(player: &JavaPlayer, dialog: Dialog) -> HostResult<()> {
    use pumpkin_core::plugin::api::events::dialog::dialog_show::DialogShowEvent;
    use pumpkin_protocol::{
        ConnectionState, IdOr,
        java::client::{config::CConfigShowDialog, dialog::DialogNBT, play::CPlayShowDialog},
    };

    let client = client(player)?;
    if let Some(server) = player.world().server.upgrade() {
        let event = DialogShowEvent::new(player.clone(), dialog.clone());
        if Box::pin(server.plugin_manager.fire(&server, event))
            .await
            .cancelled
        {
            return Ok(());
        }
    }

    let data = IdOr::Value(DialogNBT::from_dialog(&dialog));
    match client.connection_state.load() {
        ConnectionState::Config => {
            client.try_send_packet(&CConfigShowDialog::new(data));
        }
        ConnectionState::Play => {
            client.try_send_packet(&CPlayShowDialog::new(data));
        }
        _ => {}
    }
    Ok(())
}

/// Requests dismissal of the current dialog unless the clear event is cancelled.
#[api(resource_method)]
pub async fn clear_dialog(player: &JavaPlayer) -> HostResult<()> {
    use pumpkin_core::plugin::api::events::dialog::dialog_clear::DialogClearEvent;
    use pumpkin_protocol::{
        ConnectionState,
        java::client::{config::CConfigClearDialog, play::CPlayClearDialog},
    };

    let client = client(player)?;
    if let Some(server) = player.world().server.upgrade() {
        let event = DialogClearEvent::new(player.clone());
        if server.plugin_manager.fire(&server, event).await.cancelled {
            return Ok(());
        }
    }

    match client.connection_state.load() {
        ConnectionState::Config => {
            client.try_send_packet(&CConfigClearDialog::new());
        }
        ConnectionState::Play => {
            client.try_send_packet(&CPlayClearDialog::new());
        }
        _ => {}
    }
    Ok(())
}

#[api(import = "java-packets", name = "clientbound-packet")]
pub type JavaPacket = Option<bytes::Bytes>;

/// Queues a typed packet for normal observation and version translation.
/// Returns false if encoding or queueing failed. A later event can still cancel delivery.
#[api(resource_method)]
pub fn send_packet(player: &JavaPlayer, packet: JavaPacket) -> HostResult<bool> {
    let client = client(player)?;
    Ok(packet.is_some_and(|data| client.try_enqueue_packet_data(data)))
}

/// Queues a client-version packet directly, bypassing observation and translation.
/// The payload excludes the packet ID and length. Returns whether it was queued.
#[api(resource_method)]
pub fn send_raw_packet(player: &JavaPlayer, packet_id: i32, payload: &[u8]) -> HostResult<bool> {
    Ok(client(player)?.try_enqueue_raw_packet_direct(packet_id, payload))
}

/// Queues a server-version `VarInt` packet ID and payload without a length prefix.
/// Skips ordinary packet observation but still translates for older clients.
/// Returns whether the packet was queued.
#[api(resource_method)]
pub fn send_unobserved(player: &JavaPlayer, data: Vec<u8>) -> HostResult<bool> {
    Ok(client(player)?.try_enqueue_packet_data_unobserved(data.into()))
}
