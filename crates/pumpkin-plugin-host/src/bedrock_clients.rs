use crate::HostResult;
use pumpkin_macros::api;
use std::sync::atomic::Ordering;

#[api(resource = "player")]
pub type BedrockPlayer = crate::players::Player;
#[api(resource = "scoreboard")]
pub type BedrockScoreboard = crate::players::Player;
#[api(import = "player", name = "bedrock-minecraft-version")]
pub type BedrockMinecraftVersion = pumpkin_util::version::BedrockMinecraftVersion;

#[api(import = "player", name = "bedrock-resource-packs-info")]
pub type BedrockResourcePacksInfo = pumpkin_protocol::bedrock::client::CResourcePacksInfo;

#[api(import = "player", name = "bedrock-player-settings")]
pub type BedrockPlayerSettings =
    std::sync::Arc<pumpkin_protocol::bedrock::server::login::ClientData>;

/// Returns settings reported at login. Client-supplied device identifiers are not proof of identity.
#[api(resource_method)]
pub fn settings(player: &BedrockPlayer) -> HostResult<BedrockPlayerSettings> {
    let client = player.client.bedrock().ok_or("not a bedrock player")?;
    (**client.client_data.load())
        .clone()
        .ok_or("client data not available")
}

/// Returns the Minecraft version negotiated for this Bedrock connection.
#[api(resource_method)]
#[must_use]
pub fn version(player: &BedrockPlayer) -> BedrockMinecraftVersion {
    player
        .client
        .bedrock()
        .map_or(BedrockMinecraftVersion::Unknown, |client| {
            client.version.load()
        })
}

/// Returns the Bedrock wire protocol number.
#[api(resource_method)]
#[must_use]
pub fn protocol_version(player: &BedrockPlayer) -> u32 {
    player
        .client
        .bedrock()
        .map_or(0, |client| client.protocol_version.load(Ordering::Relaxed))
}

/// Identifies this connection until the player disconnects.
#[api(resource_method)]
#[must_use]
pub fn connection_id(player: &BedrockPlayer) -> u64 {
    player.client.bedrock().map_or(0, |client| client.id)
}

/// Opens the player's private Bedrock scoreboard view.
#[api(resource_method)]
#[must_use]
pub fn private_scoreboard(player: &BedrockPlayer) -> BedrockScoreboard {
    player.clone()
}

/// Restores the world scoreboard for this player.
#[api(resource_method)]
pub fn reset_scoreboard(player: &BedrockPlayer) {
    player.reset_scoreboard();
}

#[api(import = "player", constants = pumpkin_protocol::bedrock::client::set_actor_data::entity_data_flag)]
pub type BedrockStatusFlag = u32;

fn flag_word(
    player: &BedrockPlayer,
    flag: BedrockStatusFlag,
) -> HostResult<(&std::sync::atomic::AtomicI64, i64)> {
    let entity = &player.living_entity.entity;
    let word = match flag / i64::BITS {
        0 => &entity.bedrock_flags,
        1 => &entity.bedrock_flags_two,
        _ => return Err("Invalid Bedrock status flag"),
    };
    Ok((word, 1i64 << (flag % i64::BITS)))
}

/// Reads a Bedrock actor metadata flag without changing the underlying gameplay state.
#[api(resource_method)]
pub fn status_flag(player: &BedrockPlayer, flag: BedrockStatusFlag) -> HostResult<bool> {
    let (word, mask) = flag_word(player, flag)?;
    Ok(word.load(Ordering::Relaxed) & mask != 0)
}

/// Updates the actor flag and sends the two flag words only to this player.
#[api(resource_method)]
pub async fn set_status_flag(
    player: &BedrockPlayer,
    flag: BedrockStatusFlag,
    value: bool,
) -> HostResult<()> {
    use pumpkin_protocol::{
        bedrock::client::set_actor_data::{
            CSetActorData, MetadataValue, PropertySyncData, SyncedActorDataList, entity_data_key,
        },
        codec::var_ulong::VarULong,
    };
    let client = player.client.bedrock().ok_or("Not a Bedrock player")?;
    let (word, mask) = flag_word(player, flag)?;
    if value {
        word.fetch_or(mask, Ordering::Relaxed);
    } else {
        word.fetch_and(!mask, Ordering::Relaxed);
    }
    let entity = &player.living_entity.entity;
    let mut metadata = SyncedActorDataList(std::collections::HashMap::new());
    metadata.set(
        entity_data_key::FLAGS,
        MetadataValue::Int64(entity.bedrock_flags.load(Ordering::Relaxed)),
    );
    metadata.set(
        entity_data_key::FLAGS_TWO,
        MetadataValue::Int64(entity.bedrock_flags_two.load(Ordering::Relaxed)),
    );
    client
        .send_packet(&CSetActorData {
            target_runtime_id: VarULong(entity.entity_id as u64),
            actor_data: metadata,
            synced_properties: PropertySyncData::default(),
            tick: VarULong(0),
        })
        .await;
    Ok(())
}

/// Advertises the available packs and world template to this connection.
/// Completion does not imply that the client accepted or downloaded the packs.
#[api(resource_method)]
pub async fn send_resource_packs_info(player: &BedrockPlayer, info: BedrockResourcePacksInfo) {
    if let Some(client) = player.client.bedrock() {
        client.send_packet(&info).await;
    }
}

#[api(
    import = "player",
    name = "bedrock-disconnect-reason",
    structural(NoWiFi = "no-wifi")
)]
pub type BedrockDisconnectReason = pumpkin_core::net::DisconnectReason;

#[api(import = "player", name = "bedrock-kick-options")]
pub type BedrockKickOptions = KickOptions;

pub struct KickOptions {
    pub reason: BedrockDisconnectReason,
    pub message: String,
    pub skip_message: bool,
    pub filtered_message: String,
    pub log_to_console: bool,
    pub send_packet: bool,
}

/// Requests a disconnect through the cancellable player kick event.
/// Listeners receive the original message even if the client message is suppressed.
#[api(resource_method)]
pub async fn kick(player: &BedrockPlayer, options: BedrockKickOptions) {
    if options.log_to_console {
        tracing::info!(
            "Kicking Bedrock player {} ({}) [Reason: {:?}]: {}",
            player.gameprofile.name,
            player.gameprofile.id,
            options.reason,
            options.message
        );
    }
    if !crate::players::kick_cancelled(player, options.message.clone()).await
        && let Some(client) = player.client.bedrock()
    {
        client
            .kick_explicit(
                options.reason,
                options.message,
                options.skip_message,
                options.filtered_message,
                options.send_packet,
            )
            .await;
    }
}

use pumpkin_util::{text::TextComponent, translation::Locale};
use serde_json::{Value, json};

#[api(import = "forms", mapped)]
pub type Form = BedrockForm;

pub enum BedrockForm {
    Simple {
        title: TextComponent,
        content: TextComponent,
        buttons: Vec<FormButton>,
    },
    Modal {
        title: TextComponent,
        content: TextComponent,
        button1: TextComponent,
        button2: TextComponent,
    },
    Custom {
        title: TextComponent,
        elements: Vec<FormElement>,
    },
}

pub struct FormButton {
    pub text: TextComponent,
    pub image: Option<ButtonImage>,
}

pub enum ButtonImage {
    Url(String),
    Path(String),
}

pub enum FormElement {
    Label(TextComponent),
    Toggle(TextComponent, bool),
    Slider(TextComponent, f32, f32, f32, f32),
    StepSlider(TextComponent, Vec<String>, u32),
    Dropdown(TextComponent, Vec<String>, u32),
    Input(TextComponent, String, String),
}

impl BedrockForm {
    fn into_json(self, locale: Locale) -> Value {
        let text = |value: TextComponent| value.0.get_text(locale);
        match self {
            Self::Simple {
                title,
                content,
                buttons,
            } => {
                let buttons: Vec<_> = buttons
                    .into_iter()
                    .map(|button| {
                        let mut value = json!({"text": text(button.text)});
                        if let Some(image) = button.image {
                            let (kind, data) = match image {
                                ButtonImage::Url(url) => ("url", url),
                                ButtonImage::Path(path) => ("path", path),
                            };
                            value["image"] = json!({"type": kind, "data": data});
                        }
                        value
                    })
                    .collect();
                json!({"type":"form","title":text(title),"content":text(content),"buttons":buttons})
            }
            Self::Modal {
                title,
                content,
                button1,
                button2,
            } => json!({
                "type":"modal","title":text(title),"content":text(content),
                "button1":text(button1),"button2":text(button2)
            }),
            Self::Custom { title, elements } => {
                let elements: Vec<_> = elements.into_iter().map(|element| match element {
                    FormElement::Label(label) => json!({"type":"label","text":text(label)}),
                    FormElement::Toggle(label, default) => json!({"type":"toggle","text":text(label),"default":default}),
                    FormElement::Slider(label,min,max,step,default) => json!({
                        "type":"slider","text":text(label),"min":min,"max":max,"step":step,"default":default
                    }),
                    FormElement::StepSlider(label,steps,default) => json!({
                        "type":"step_slider","text":text(label),"steps":steps,"default":default
                    }),
                    FormElement::Dropdown(label,options,default) => json!({
                        "type":"dropdown","text":text(label),"options":options,"default":default
                    }),
                    FormElement::Input(label,placeholder,default) => json!({
                        "type":"input","text":text(label),"placeholder":placeholder,"default":default
                    }),
                }).collect();
                json!({"type":"custom_form","title":text(title),"content":elements})
            }
        }
    }
}

/// Sends a form localized for the receiving player and returns its response ID.
/// All text handles in the form transfer to the host.
#[api(resource_method)]
pub async fn open_form(player: &BedrockPlayer, form: Form) -> HostResult<u32> {
    use pumpkin_protocol::{
        bedrock::client::modal_form_request::CModalFormRequest, codec::var_uint::VarUInt,
    };

    let client = player.client.bedrock().ok_or("Not a Bedrock player")?;
    let locale = player.config.load().locale.parse().unwrap_or(Locale::EnUs);
    let form_id = client.next_form_id.fetch_add(1, Ordering::Relaxed);
    let packet = CModalFormRequest {
        form_id: VarUInt(form_id),
        form_ui_json: form.into_json(locale).to_string(),
    };
    client.send_packet(&packet).await;
    Ok(form_id)
}

#[api(import = "bedrock-packets", name = "clientbound-packet")]
pub type BedrockPacket = Option<bytes::Bytes>;

/// Sends a typed game packet through the normal translation and event path.
/// Reports encoding errors. Event handlers can still cancel delivery.
#[api(resource_method)]
pub async fn send_packet(player: &BedrockPlayer, packet: BedrockPacket) -> Result<(), String> {
    let client = player.client.bedrock().ok_or("Not a Bedrock player")?;
    let data = packet.ok_or("Cannot encode this Bedrock packet")?;
    Box::pin(client.send_game_packet(data)).await;
    Ok(())
}

/// Queues a client-version game packet directly, bypassing observation and translation.
/// The payload excludes the packet ID and length. Returns whether it was queued.
#[api(resource_method)]
pub fn send_raw_packet(player: &BedrockPlayer, packet_id: u16, payload: &[u8]) -> HostResult<bool> {
    let client = player.client.bedrock().ok_or("Not a Bedrock player")?;
    Ok(client.try_enqueue_raw_packet_direct(packet_id, payload))
}
