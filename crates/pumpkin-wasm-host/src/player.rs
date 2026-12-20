use pumpkin_protocol::bedrock::client::{CResourcePacksInfo, PackIdVersion, PackInfoData};

use crate::state::PluginHostState;
use crate::{
    pumpkin::{
        self,
        plugin::{player::SkinParts, uuid::Uuid},
    },
    uuid::UuidExt,
};

use pumpkin_util::version::BedrockMinecraftVersion;

impl pumpkin::plugin::player::JavaKickOptions {
    pub(crate) fn into_host(
        self,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<pumpkin_plugin_host::java_clients::JavaKickOptions> {
        Ok(pumpkin_plugin_host::java_clients::KickOptions {
            reason: state.take(self.reason)?,
            log_to_console: self.log_to_console,
            send_packet: self.teardown_policy
                != pumpkin::plugin::player::SocketTeardownPolicy::DropConnection,
        })
    }
}

impl From<pumpkin::plugin::player::BedrockKickOptions>
    for pumpkin_plugin_host::bedrock_clients::KickOptions
{
    fn from(options: pumpkin::plugin::player::BedrockKickOptions) -> Self {
        Self {
            reason: options.reason.into(),
            message: options.message,
            skip_message: options.skip_message,
            filtered_message: options.filtered_message,
            log_to_console: options.log_to_console,
            send_packet: options.teardown_policy
                != pumpkin::plugin::player::SocketTeardownPolicy::DropConnection,
        }
    }
}

impl pumpkin::plugin::player::JavaResourcePack {
    pub(crate) fn into_host(
        self,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<pumpkin_plugin_host::java_clients::JavaResourcePack> {
        Ok(pumpkin_plugin_host::java_clients::ResourcePack {
            id: Uuid::from_wit(&self.id),
            url: self.url,
            hash: self.hash,
            forced: self.forced,
            prompt_message: self
                .prompt_message
                .map(|text| state.take(text))
                .transpose()?,
        })
    }
}

impl pumpkin::plugin::player::ServerLink {
    pub(crate) fn into_host_list(
        state: &mut PluginHostState,
        links: Vec<Self>,
    ) -> wasmtime::Result<Vec<pumpkin_plugin_host::server_control::ServerLink>> {
        let mut converted = Vec::with_capacity(links.len());
        let mut links = links.into_iter();
        while let Some(link) = links.next() {
            match link.into_host(state) {
                Ok(link) => converted.push(link),
                Err(error) => {
                    for remaining in links {
                        if let pumpkin::plugin::player::ServerLinkLabel::Custom(text) =
                            remaining.label
                        {
                            state.discard(text);
                        }
                    }
                    return Err(error);
                }
            }
        }
        Ok(converted)
    }

    fn into_host(
        self,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<pumpkin_plugin_host::server_control::ServerLink> {
        use pumpkin::plugin::player::{KnownServerLink, ServerLinkLabel};
        let label = match self.label {
            ServerLinkLabel::Known(known) => {
                let link_type = match known {
                    KnownServerLink::BugReport => pumpkin_protocol::LinkType::BugReport,
                    KnownServerLink::CommunityGuidelines => {
                        pumpkin_protocol::LinkType::CommunityGuidelines
                    }
                    KnownServerLink::Support => pumpkin_protocol::LinkType::Support,
                    KnownServerLink::Status => pumpkin_protocol::LinkType::Status,
                    KnownServerLink::Feedback => pumpkin_protocol::LinkType::Feedback,
                    KnownServerLink::Community => pumpkin_protocol::LinkType::Community,
                    KnownServerLink::Website => pumpkin_protocol::LinkType::Website,
                    KnownServerLink::Forums => pumpkin_protocol::LinkType::Forums,
                    KnownServerLink::News => pumpkin_protocol::LinkType::News,
                    KnownServerLink::Announcements => pumpkin_protocol::LinkType::Announcements,
                };
                pumpkin_protocol::Label::BuiltIn(link_type)
            }
            ServerLinkLabel::Custom(text) => {
                let text_res = state.take(text)?;
                pumpkin_protocol::Label::TextComponent(Box::new(text_res))
            }
        };
        Ok((label, self.url))
    }
}

impl From<pumpkin::plugin::player::BedrockResourcePacksInfo> for CResourcePacksInfo {
    fn from(info: pumpkin::plugin::player::BedrockResourcePacksInfo) -> Self {
        let template = info
            .world_template_id
            .map_or_else(uuid::Uuid::nil, |id| Uuid::from_wit(&id));
        Self {
            resource_pack_required: info.required,
            has_addon_packs: info.has_addon_packs,
            has_scripts: info.has_scripts,
            force_disable_vibrant_visuals: info.is_vibrant_visuals_force_disabled,
            world_template_id_and_version: PackIdVersion::new(
                template,
                info.world_template_version.unwrap_or_default(),
            ),
            resource_packs: info
                .packs
                .into_iter()
                .map(|pack| PackInfoData {
                    pack_id_version: PackIdVersion::new(Uuid::from_wit(&pack.id), pack.version),
                    pack_size: pack.size,
                    cdn_url: pack.download_url,
                    content_key: pack.content_key.unwrap_or_default(),
                    subpack_name: pack.sub_pack_name.unwrap_or_default(),
                    content_identity: pack.content_id.unwrap_or_default(),
                    has_scripts: pack.has_scripts,
                    is_addon_pack: pack.addon_pack,
                    is_ray_tracing_capable: pack.rtx_enabled,
                })
                .collect(),
        }
    }
}

impl From<BedrockMinecraftVersion> for pumpkin::plugin::player::BedrockMinecraftVersion {
    fn from(value: BedrockMinecraftVersion) -> Self {
        to_wasm_bedrock_version(value)
    }
}

impl From<pumpkin::plugin::player::BedrockMinecraftVersion> for BedrockMinecraftVersion {
    fn from(value: pumpkin::plugin::player::BedrockMinecraftVersion) -> Self {
        use pumpkin::plugin::player::BedrockMinecraftVersion as Wit;
        match value {
            Wit::V121 => Self::V_1_21,
            Wit::V12651 => Self::V_1_26_51,
            Wit::V12660 => Self::V_1_26_60,
            Wit::V12670 => Self::V_1_26_70,
            Wit::V12630 | Wit::Unknown => Self::Unknown,
        }
    }
}

pub(crate) const fn to_wasm_bedrock_version(
    version: BedrockMinecraftVersion,
) -> pumpkin::plugin::player::BedrockMinecraftVersion {
    match version {
        BedrockMinecraftVersion::V_1_21 => pumpkin::plugin::player::BedrockMinecraftVersion::V121,
        BedrockMinecraftVersion::V_1_26_51 => {
            pumpkin::plugin::player::BedrockMinecraftVersion::V12651
        }
        BedrockMinecraftVersion::V_1_26_60 => {
            pumpkin::plugin::player::BedrockMinecraftVersion::V12660
        }
        BedrockMinecraftVersion::V_1_26_70 => {
            pumpkin::plugin::player::BedrockMinecraftVersion::V12670
        }
        BedrockMinecraftVersion::Unknown => {
            pumpkin::plugin::player::BedrockMinecraftVersion::Unknown
        }
    }
}

impl From<pumpkin_plugin_host::java_clients::JavaPlayerSettings>
    for pumpkin::plugin::player::JavaPlayerSettings
{
    fn from(config: pumpkin_plugin_host::java_clients::JavaPlayerSettings) -> Self {
        Self {
            locale: config.locale,
            view_distance: config.view_distance.get(),
            chat_mode: config.chat_mode.into(),
            chat_colors: config.chat_colors,
            skin_parts: config.skin_parts.into(),
            main_hand: config.main_hand.into(),
            text_filtering: config.text_filtering,
            server_listing: config.server_listing,
        }
    }
}

impl From<pumpkin_plugin_host::bedrock_clients::BedrockPlayerSettings>
    for pumpkin::plugin::player::BedrockPlayerSettings
{
    fn from(data: pumpkin_plugin_host::bedrock_clients::BedrockPlayerSettings) -> Self {
        Self {
            game_version: data.game_version.clone(),
            device_os: to_wasm_bedrock_device_os(data.device_os),
            device_id: data.device_id.clone(),
            device_model: data.device_model.clone(),
            language_code: data.language_code.clone(),
            current_input_mode: to_wasm_bedrock_input_mode(data.current_input_mode),
            default_input_mode: to_wasm_bedrock_input_mode(data.default_input_mode),
            ui_profile: to_wasm_bedrock_ui_profile(data.ui_profile),
            gui_scale: data.gui_scale,
            is_editor_mode: data.client_is_editor_capable,
            max_view_distance: data.max_view_distance,
            memory_tier: data.memory_tier,
            graphics_mode: to_wasm_bedrock_graphics_mode(data.graphics_mode),
            playfab_id: data.play_fab_id.clone(),
            client_random_id: data.client_random_id,
            platform_offline_id: data.platform_offline_id.clone(),
            platform_online_id: data.platform_online_id.clone(),
            skin_id: data.skin_id.clone(),
            arm_size: data.arm_size.clone(),
            is_persona_skin: data.persona_skin,
            is_premium_skin: data.premium_skin,
            is_trusted_skin: data.trusted_skin,
        }
    }
}

const fn to_wasm_bedrock_device_os(os: i32) -> pumpkin::plugin::player::BedrockDeviceOs {
    match os {
        1 => pumpkin::plugin::player::BedrockDeviceOs::Android,
        2 => pumpkin::plugin::player::BedrockDeviceOs::Ios,
        3 => pumpkin::plugin::player::BedrockDeviceOs::Osx,
        4 => pumpkin::plugin::player::BedrockDeviceOs::Amazon,
        5 => pumpkin::plugin::player::BedrockDeviceOs::GearVr,
        6 => pumpkin::plugin::player::BedrockDeviceOs::HoloLens,
        7 => pumpkin::plugin::player::BedrockDeviceOs::Windows10,
        8 => pumpkin::plugin::player::BedrockDeviceOs::Win32,
        9 => pumpkin::plugin::player::BedrockDeviceOs::Dedicated,
        10 => pumpkin::plugin::player::BedrockDeviceOs::TvOs,
        11 => pumpkin::plugin::player::BedrockDeviceOs::Playstation,
        12 => pumpkin::plugin::player::BedrockDeviceOs::Nintendo,
        13 => pumpkin::plugin::player::BedrockDeviceOs::Xbox,
        14 => pumpkin::plugin::player::BedrockDeviceOs::WindowsPhone,
        15 => pumpkin::plugin::player::BedrockDeviceOs::Linux,
        _ => pumpkin::plugin::player::BedrockDeviceOs::Unknown,
    }
}

const fn to_wasm_bedrock_input_mode(mode: i32) -> pumpkin::plugin::player::BedrockInputMode {
    match mode {
        1 => pumpkin::plugin::player::BedrockInputMode::Mouse,
        2 => pumpkin::plugin::player::BedrockInputMode::Touch,
        3 => pumpkin::plugin::player::BedrockInputMode::GamePad,
        4 => pumpkin::plugin::player::BedrockInputMode::MotionController,
        _ => pumpkin::plugin::player::BedrockInputMode::Unknown,
    }
}

const fn to_wasm_bedrock_ui_profile(profile: i32) -> pumpkin::plugin::player::BedrockUiProfile {
    match profile {
        0 => pumpkin::plugin::player::BedrockUiProfile::Classic,
        1 => pumpkin::plugin::player::BedrockUiProfile::Pocket,
        _ => pumpkin::plugin::player::BedrockUiProfile::Unknown,
    }
}

const fn to_wasm_bedrock_graphics_mode(mode: i32) -> pumpkin::plugin::player::BedrockGraphicsMode {
    match mode {
        0 => pumpkin::plugin::player::BedrockGraphicsMode::Simple,
        1 => pumpkin::plugin::player::BedrockGraphicsMode::Fancy,
        2 => pumpkin::plugin::player::BedrockGraphicsMode::RayTraced,
        _ => pumpkin::plugin::player::BedrockGraphicsMode::Unknown,
    }
}

// Protocol and WIT assign these bits in the same order. Ignore unknown client bits.
impl From<u8> for SkinParts {
    fn from(mask: u8) -> Self {
        let mut parts = Self::empty();
        for (bit, part) in SKIN_PARTS {
            if mask & bit != 0 {
                parts |= part;
            }
        }
        parts
    }
}
impl From<SkinParts> for u8 {
    fn from(parts: SkinParts) -> Self {
        let mut mask = 0;
        for (bit, part) in SKIN_PARTS {
            if parts.contains(part) {
                mask |= bit;
            }
        }
        mask
    }
}
const SKIN_PARTS: [(u8, SkinParts); 7] = [
    (0x01, SkinParts::CAPE),
    (0x02, SkinParts::JACKET),
    (0x04, SkinParts::LEFT_SLEEVE),
    (0x08, SkinParts::RIGHT_SLEEVE),
    (0x10, SkinParts::LEFT_PANTS_LEG),
    (0x20, SkinParts::RIGHT_PANTS_LEG),
    (0x40, SkinParts::HAT),
];

impl From<pumpkin::plugin::java_packets::ClientboundPacket>
    for pumpkin_plugin_host::java_clients::JavaPacket
{
    fn from(packet: pumpkin::plugin::java_packets::ClientboundPacket) -> Self {
        // The writer translates from the server version after packet observation.
        crate::generated_packets::serialize_java_packet(
            &packet,
            pumpkin_data::packet::CURRENT_MC_VERSION,
        )
    }
}

impl From<pumpkin::plugin::bedrock_packets::ClientboundPacket>
    for pumpkin_plugin_host::bedrock_clients::BedrockPacket
{
    fn from(packet: pumpkin::plugin::bedrock_packets::ClientboundPacket) -> Self {
        crate::generated_packets::serialize_bedrock_packet(&packet)
    }
}
