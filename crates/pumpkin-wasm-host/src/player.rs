use super::{AccessorExt, in_active_context};

use pumpkin_protocol::bedrock::client::{CResourcePacksInfo, PackIdVersion, PackInfoData};
use wasmtime::component::{Accessor, HasSelf, Resource};

use crate::state::PluginHostState;
use crate::{
    pumpkin::{
        self,
        plugin::{
            player::{Player, PlayerSkin, SkinParts},
            uuid::Uuid,
        },
    },
    uuid::UuidExt,
};
use pumpkin_core::net::DisconnectReason;

use pumpkin_util::version::{BedrockMinecraftVersion, JavaMinecraftVersion};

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
            reason: from_wasm_bedrock_disconnect_reason(options.reason),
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

impl From<JavaMinecraftVersion> for pumpkin::plugin::player::JavaMinecraftVersion {
    fn from(value: JavaMinecraftVersion) -> Self {
        to_wasm_java_version(value)
    }
}

pub(crate) const fn to_wasm_java_version(
    version: JavaMinecraftVersion,
) -> pumpkin::plugin::player::JavaMinecraftVersion {
    match version {
        JavaMinecraftVersion::V_1_7_2 => pumpkin::plugin::player::JavaMinecraftVersion::V172,
        JavaMinecraftVersion::V_1_7_6 => pumpkin::plugin::player::JavaMinecraftVersion::V176,
        JavaMinecraftVersion::V_1_8 => pumpkin::plugin::player::JavaMinecraftVersion::V18,
        JavaMinecraftVersion::V_1_9 => pumpkin::plugin::player::JavaMinecraftVersion::V19,
        JavaMinecraftVersion::V_1_9_1 => pumpkin::plugin::player::JavaMinecraftVersion::V191,
        JavaMinecraftVersion::V_1_9_2 => pumpkin::plugin::player::JavaMinecraftVersion::V192,
        JavaMinecraftVersion::V_1_9_3 => pumpkin::plugin::player::JavaMinecraftVersion::V193,
        JavaMinecraftVersion::V_1_10 => pumpkin::plugin::player::JavaMinecraftVersion::V110,
        JavaMinecraftVersion::V_1_11 => pumpkin::plugin::player::JavaMinecraftVersion::V111,
        JavaMinecraftVersion::V_1_11_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1111,
        JavaMinecraftVersion::V_1_12 => pumpkin::plugin::player::JavaMinecraftVersion::V112,
        JavaMinecraftVersion::V_1_12_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1121,
        JavaMinecraftVersion::V_1_12_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1122,
        JavaMinecraftVersion::V_1_13 => pumpkin::plugin::player::JavaMinecraftVersion::V113,
        JavaMinecraftVersion::V_1_13_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1131,
        JavaMinecraftVersion::V_1_13_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1132,
        JavaMinecraftVersion::V_1_14 => pumpkin::plugin::player::JavaMinecraftVersion::V114,
        JavaMinecraftVersion::V_1_14_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1141,
        JavaMinecraftVersion::V_1_14_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1142,
        JavaMinecraftVersion::V_1_14_3 => pumpkin::plugin::player::JavaMinecraftVersion::V1143,
        JavaMinecraftVersion::V_1_14_4 => pumpkin::plugin::player::JavaMinecraftVersion::V1144,
        JavaMinecraftVersion::V_1_15 => pumpkin::plugin::player::JavaMinecraftVersion::V115,
        JavaMinecraftVersion::V_1_15_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1151,
        JavaMinecraftVersion::V_1_15_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1152,
        JavaMinecraftVersion::V_1_16 => pumpkin::plugin::player::JavaMinecraftVersion::V116,
        JavaMinecraftVersion::V_1_16_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1161,
        JavaMinecraftVersion::V_1_16_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1162,
        JavaMinecraftVersion::V_1_16_3 => pumpkin::plugin::player::JavaMinecraftVersion::V1163,
        JavaMinecraftVersion::V_1_16_4 => pumpkin::plugin::player::JavaMinecraftVersion::V1164,
        JavaMinecraftVersion::V_1_17 => pumpkin::plugin::player::JavaMinecraftVersion::V117,
        JavaMinecraftVersion::V_1_17_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1171,
        JavaMinecraftVersion::V_1_18 => pumpkin::plugin::player::JavaMinecraftVersion::V118,
        JavaMinecraftVersion::V_1_18_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1182,
        JavaMinecraftVersion::V_1_19 => pumpkin::plugin::player::JavaMinecraftVersion::V119,
        JavaMinecraftVersion::V_1_19_1 => pumpkin::plugin::player::JavaMinecraftVersion::V1191,
        JavaMinecraftVersion::V_1_19_3 => pumpkin::plugin::player::JavaMinecraftVersion::V1193,
        JavaMinecraftVersion::V_1_19_4 => pumpkin::plugin::player::JavaMinecraftVersion::V1194,
        JavaMinecraftVersion::V_1_20 => pumpkin::plugin::player::JavaMinecraftVersion::V120,
        JavaMinecraftVersion::V_1_20_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1202,
        JavaMinecraftVersion::V_1_20_3 => pumpkin::plugin::player::JavaMinecraftVersion::V1203,
        JavaMinecraftVersion::V_1_20_5 => pumpkin::plugin::player::JavaMinecraftVersion::V1205,
        JavaMinecraftVersion::V_1_21 => pumpkin::plugin::player::JavaMinecraftVersion::V121,
        JavaMinecraftVersion::V_1_21_2 => pumpkin::plugin::player::JavaMinecraftVersion::V1212,
        JavaMinecraftVersion::V_1_21_4 => pumpkin::plugin::player::JavaMinecraftVersion::V1214,
        JavaMinecraftVersion::V_1_21_5 => pumpkin::plugin::player::JavaMinecraftVersion::V1215,
        JavaMinecraftVersion::V_1_21_6 => pumpkin::plugin::player::JavaMinecraftVersion::V1216,
        JavaMinecraftVersion::V_1_21_7 => pumpkin::plugin::player::JavaMinecraftVersion::V1217,
        JavaMinecraftVersion::V_1_21_9 => pumpkin::plugin::player::JavaMinecraftVersion::V1219,
        JavaMinecraftVersion::V_1_21_11 => pumpkin::plugin::player::JavaMinecraftVersion::V12111,
        JavaMinecraftVersion::V_26_1 => pumpkin::plugin::player::JavaMinecraftVersion::V261,
        JavaMinecraftVersion::V_26_2 => pumpkin::plugin::player::JavaMinecraftVersion::V262,
        JavaMinecraftVersion::V_26_3 => pumpkin::plugin::player::JavaMinecraftVersion::V263,
        JavaMinecraftVersion::V_26_4 => pumpkin::plugin::player::JavaMinecraftVersion::V264,
        JavaMinecraftVersion::Unknown => pumpkin::plugin::player::JavaMinecraftVersion::Unknown,
    }
}

pub(crate) const fn from_wasm_java_version(
    version: pumpkin::plugin::player::JavaMinecraftVersion,
) -> JavaMinecraftVersion {
    match version {
        pumpkin::plugin::player::JavaMinecraftVersion::V172 => JavaMinecraftVersion::V_1_7_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V176 => JavaMinecraftVersion::V_1_7_6,
        pumpkin::plugin::player::JavaMinecraftVersion::V18 => JavaMinecraftVersion::V_1_8,
        pumpkin::plugin::player::JavaMinecraftVersion::V19 => JavaMinecraftVersion::V_1_9,
        pumpkin::plugin::player::JavaMinecraftVersion::V191 => JavaMinecraftVersion::V_1_9_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V192 => JavaMinecraftVersion::V_1_9_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V193 => JavaMinecraftVersion::V_1_9_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V110 => JavaMinecraftVersion::V_1_10,
        pumpkin::plugin::player::JavaMinecraftVersion::V111 => JavaMinecraftVersion::V_1_11,
        pumpkin::plugin::player::JavaMinecraftVersion::V1111 => JavaMinecraftVersion::V_1_11_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V112 => JavaMinecraftVersion::V_1_12,
        pumpkin::plugin::player::JavaMinecraftVersion::V1121 => JavaMinecraftVersion::V_1_12_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1122 => JavaMinecraftVersion::V_1_12_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V113 => JavaMinecraftVersion::V_1_13,
        pumpkin::plugin::player::JavaMinecraftVersion::V1131 => JavaMinecraftVersion::V_1_13_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1132 => JavaMinecraftVersion::V_1_13_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V114 => JavaMinecraftVersion::V_1_14,
        pumpkin::plugin::player::JavaMinecraftVersion::V1141 => JavaMinecraftVersion::V_1_14_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1142 => JavaMinecraftVersion::V_1_14_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V1143 => JavaMinecraftVersion::V_1_14_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V1144 => JavaMinecraftVersion::V_1_14_4,
        pumpkin::plugin::player::JavaMinecraftVersion::V115 => JavaMinecraftVersion::V_1_15,
        pumpkin::plugin::player::JavaMinecraftVersion::V1151 => JavaMinecraftVersion::V_1_15_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1152 => JavaMinecraftVersion::V_1_15_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V116 => JavaMinecraftVersion::V_1_16,
        pumpkin::plugin::player::JavaMinecraftVersion::V1161 => JavaMinecraftVersion::V_1_16_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1162 => JavaMinecraftVersion::V_1_16_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V1163 => JavaMinecraftVersion::V_1_16_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V1164 => JavaMinecraftVersion::V_1_16_4,
        pumpkin::plugin::player::JavaMinecraftVersion::V117 => JavaMinecraftVersion::V_1_17,
        pumpkin::plugin::player::JavaMinecraftVersion::V1171 => JavaMinecraftVersion::V_1_17_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V118 => JavaMinecraftVersion::V_1_18,
        pumpkin::plugin::player::JavaMinecraftVersion::V1182 => JavaMinecraftVersion::V_1_18_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V119 => JavaMinecraftVersion::V_1_19,
        pumpkin::plugin::player::JavaMinecraftVersion::V1191 => JavaMinecraftVersion::V_1_19_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V1193 => JavaMinecraftVersion::V_1_19_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V1194 => JavaMinecraftVersion::V_1_19_4,
        pumpkin::plugin::player::JavaMinecraftVersion::V120 => JavaMinecraftVersion::V_1_20,
        pumpkin::plugin::player::JavaMinecraftVersion::V1202 => JavaMinecraftVersion::V_1_20_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V1203 => JavaMinecraftVersion::V_1_20_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V1205 => JavaMinecraftVersion::V_1_20_5,
        pumpkin::plugin::player::JavaMinecraftVersion::V121 => JavaMinecraftVersion::V_1_21,
        pumpkin::plugin::player::JavaMinecraftVersion::V1212 => JavaMinecraftVersion::V_1_21_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V1214 => JavaMinecraftVersion::V_1_21_4,
        pumpkin::plugin::player::JavaMinecraftVersion::V1215 => JavaMinecraftVersion::V_1_21_5,
        pumpkin::plugin::player::JavaMinecraftVersion::V1216 => JavaMinecraftVersion::V_1_21_6,
        pumpkin::plugin::player::JavaMinecraftVersion::V1217 => JavaMinecraftVersion::V_1_21_7,
        pumpkin::plugin::player::JavaMinecraftVersion::V1219 => JavaMinecraftVersion::V_1_21_9,
        pumpkin::plugin::player::JavaMinecraftVersion::V12111 => JavaMinecraftVersion::V_1_21_11,
        pumpkin::plugin::player::JavaMinecraftVersion::V261 => JavaMinecraftVersion::V_26_1,
        pumpkin::plugin::player::JavaMinecraftVersion::V262 => JavaMinecraftVersion::V_26_2,
        pumpkin::plugin::player::JavaMinecraftVersion::V263 => JavaMinecraftVersion::V_26_3,
        pumpkin::plugin::player::JavaMinecraftVersion::V264 => JavaMinecraftVersion::V_26_4,
        pumpkin::plugin::player::JavaMinecraftVersion::Unknown => JavaMinecraftVersion::Unknown,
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
            chat_mode: to_wasm_chat_mode(&config.chat_mode),
            chat_colors: config.chat_colors,
            skin_parts: config.skin_parts.into(),
            main_hand: match config.main_hand {
                pumpkin_util::Hand::Left => pumpkin::plugin::common::Hand::Left,
                pumpkin_util::Hand::Right => pumpkin::plugin::common::Hand::Right,
            },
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

const fn to_wasm_chat_mode(
    mode: &pumpkin_core::entity::player::ChatMode,
) -> pumpkin::plugin::player::ChatMode {
    match mode {
        pumpkin_core::entity::player::ChatMode::Enabled => {
            pumpkin::plugin::player::ChatMode::Enabled
        }
        pumpkin_core::entity::player::ChatMode::CommandsOnly => {
            pumpkin::plugin::player::ChatMode::CommandsOnly
        }
        pumpkin_core::entity::player::ChatMode::Hidden => pumpkin::plugin::player::ChatMode::Hidden,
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

#[allow(clippy::too_many_lines)]
impl From<pumpkin::plugin::player::BedrockStatusFlag> for u32 {
    fn from(flag: pumpkin::plugin::player::BedrockStatusFlag) -> Self {
        use pumpkin_protocol::bedrock::client::set_actor_data::entity_data_flag;
        match flag {
            pumpkin::plugin::player::BedrockStatusFlag::OnFire => entity_data_flag::ON_FIRE,
            pumpkin::plugin::player::BedrockStatusFlag::Sneaking => entity_data_flag::SNEAKING,
            pumpkin::plugin::player::BedrockStatusFlag::Riding => entity_data_flag::RIDING,
            pumpkin::plugin::player::BedrockStatusFlag::Sprinting => entity_data_flag::SPRINTING,
            pumpkin::plugin::player::BedrockStatusFlag::UsingItem => entity_data_flag::USING_ITEM,
            pumpkin::plugin::player::BedrockStatusFlag::Invisible => entity_data_flag::INVISIBLE,
            pumpkin::plugin::player::BedrockStatusFlag::Tempted => entity_data_flag::TEMPTED,
            pumpkin::plugin::player::BedrockStatusFlag::InLove => entity_data_flag::IN_LOVE,
            pumpkin::plugin::player::BedrockStatusFlag::Saddled => entity_data_flag::SADDLED,
            pumpkin::plugin::player::BedrockStatusFlag::Powered => entity_data_flag::POWERED,
            pumpkin::plugin::player::BedrockStatusFlag::Ignited => entity_data_flag::IGNITED,
            pumpkin::plugin::player::BedrockStatusFlag::Baby => entity_data_flag::BABY,
            pumpkin::plugin::player::BedrockStatusFlag::Converting => entity_data_flag::CONVERTING,
            pumpkin::plugin::player::BedrockStatusFlag::Critical => entity_data_flag::CRITICAL,
            pumpkin::plugin::player::BedrockStatusFlag::ShowName => entity_data_flag::SHOW_NAME,
            pumpkin::plugin::player::BedrockStatusFlag::AlwaysShowName => {
                entity_data_flag::ALWAYS_SHOW_NAME
            }
            pumpkin::plugin::player::BedrockStatusFlag::NoAi => entity_data_flag::NO_AI,
            pumpkin::plugin::player::BedrockStatusFlag::Silent => entity_data_flag::SILENT,
            pumpkin::plugin::player::BedrockStatusFlag::WallClimbing => {
                entity_data_flag::WALL_CLIMBING
            }
            pumpkin::plugin::player::BedrockStatusFlag::Climb => entity_data_flag::CLIMB,
            pumpkin::plugin::player::BedrockStatusFlag::Swim => entity_data_flag::SWIM,
            pumpkin::plugin::player::BedrockStatusFlag::Fly => entity_data_flag::FLY,
            pumpkin::plugin::player::BedrockStatusFlag::Walk => entity_data_flag::WALK,
            pumpkin::plugin::player::BedrockStatusFlag::Resting => entity_data_flag::RESTING,
            pumpkin::plugin::player::BedrockStatusFlag::Sitting => entity_data_flag::SITTING,
            pumpkin::plugin::player::BedrockStatusFlag::Angry => entity_data_flag::ANGRY,
            pumpkin::plugin::player::BedrockStatusFlag::Interested => entity_data_flag::INTERESTED,
            pumpkin::plugin::player::BedrockStatusFlag::Charged => entity_data_flag::CHARGED,
            pumpkin::plugin::player::BedrockStatusFlag::Tamed => entity_data_flag::TAMED,
            pumpkin::plugin::player::BedrockStatusFlag::Orphaned => entity_data_flag::ORPHANED,
            pumpkin::plugin::player::BedrockStatusFlag::Leashed => entity_data_flag::LEASHED,
            pumpkin::plugin::player::BedrockStatusFlag::Sheared => entity_data_flag::SHEARED,
            pumpkin::plugin::player::BedrockStatusFlag::Gliding => entity_data_flag::GLIDING,
            pumpkin::plugin::player::BedrockStatusFlag::Elder => entity_data_flag::ELDER,
            pumpkin::plugin::player::BedrockStatusFlag::Moving => entity_data_flag::MOVING,
            pumpkin::plugin::player::BedrockStatusFlag::Breathing => entity_data_flag::BREATHING,
            pumpkin::plugin::player::BedrockStatusFlag::Chested => entity_data_flag::CHESTED,
            pumpkin::plugin::player::BedrockStatusFlag::Stackable => entity_data_flag::STACKABLE,
            pumpkin::plugin::player::BedrockStatusFlag::ShowBottom => entity_data_flag::SHOW_BOTTOM,
            pumpkin::plugin::player::BedrockStatusFlag::Standing => entity_data_flag::STANDING,
            pumpkin::plugin::player::BedrockStatusFlag::Shaking => entity_data_flag::SHAKING,
            pumpkin::plugin::player::BedrockStatusFlag::Idling => entity_data_flag::IDLING,
            pumpkin::plugin::player::BedrockStatusFlag::Casting => entity_data_flag::CASTING,
            pumpkin::plugin::player::BedrockStatusFlag::Charging => entity_data_flag::CHARGING,
            pumpkin::plugin::player::BedrockStatusFlag::KeyboardControlled => {
                entity_data_flag::KEYBOARD_CONTROLLED
            }
            pumpkin::plugin::player::BedrockStatusFlag::PowerJump => entity_data_flag::POWER_JUMP,
            pumpkin::plugin::player::BedrockStatusFlag::Dash => entity_data_flag::DASH,
            pumpkin::plugin::player::BedrockStatusFlag::Lingering => entity_data_flag::LINGERING,
            pumpkin::plugin::player::BedrockStatusFlag::HasCollision => {
                entity_data_flag::HAS_COLLISION
            }
            pumpkin::plugin::player::BedrockStatusFlag::HasGravity => entity_data_flag::HAS_GRAVITY,
            pumpkin::plugin::player::BedrockStatusFlag::FireImmune => entity_data_flag::FIRE_IMMUNE,
            pumpkin::plugin::player::BedrockStatusFlag::Dancing => entity_data_flag::DANCING,
            pumpkin::plugin::player::BedrockStatusFlag::Enchanted => entity_data_flag::ENCHANTED,
            pumpkin::plugin::player::BedrockStatusFlag::ReturnTrident => {
                entity_data_flag::RETURN_TRIDENT
            }
            pumpkin::plugin::player::BedrockStatusFlag::ContainerPrivate => {
                entity_data_flag::CONTAINER_PRIVATE
            }
            pumpkin::plugin::player::BedrockStatusFlag::Transforming => {
                entity_data_flag::TRANSFORMING
            }
            pumpkin::plugin::player::BedrockStatusFlag::DamageNearbyMobs => {
                entity_data_flag::DAMAGE_NEARBY_MOBS
            }
            pumpkin::plugin::player::BedrockStatusFlag::Swimming => entity_data_flag::SWIMMING,
            pumpkin::plugin::player::BedrockStatusFlag::Bribed => entity_data_flag::BRIBED,
            pumpkin::plugin::player::BedrockStatusFlag::Pregnant => entity_data_flag::PREGNANT,
            pumpkin::plugin::player::BedrockStatusFlag::LayingEgg => entity_data_flag::LAYING_EGG,
            pumpkin::plugin::player::BedrockStatusFlag::PassengerCanPick => {
                entity_data_flag::PASSENGER_CAN_PICK
            }
            pumpkin::plugin::player::BedrockStatusFlag::TransitionSitting => {
                entity_data_flag::TRANSITION_SITTING
            }
            pumpkin::plugin::player::BedrockStatusFlag::Eating => entity_data_flag::EATING,
            pumpkin::plugin::player::BedrockStatusFlag::LayingDown => entity_data_flag::LAYING_DOWN,
            pumpkin::plugin::player::BedrockStatusFlag::Sneezing => entity_data_flag::SNEEZING,
            pumpkin::plugin::player::BedrockStatusFlag::Trusting => entity_data_flag::TRUSTING,
            pumpkin::plugin::player::BedrockStatusFlag::Rolling => entity_data_flag::ROLLING,
            pumpkin::plugin::player::BedrockStatusFlag::Scared => entity_data_flag::SCARED,
            pumpkin::plugin::player::BedrockStatusFlag::InScaffolding => {
                entity_data_flag::IN_SCAFFOLDING
            }
            pumpkin::plugin::player::BedrockStatusFlag::OverScaffolding => {
                entity_data_flag::OVER_SCAFFOLDING
            }
            pumpkin::plugin::player::BedrockStatusFlag::DescendThroughBlock => {
                entity_data_flag::DESCEND_THROUGH_BLOCK
            }
            pumpkin::plugin::player::BedrockStatusFlag::Blocking => entity_data_flag::BLOCKING,
            pumpkin::plugin::player::BedrockStatusFlag::TransitionBlocking => {
                entity_data_flag::TRANSITION_BLOCKING
            }
            pumpkin::plugin::player::BedrockStatusFlag::BlockedUsingShield => {
                entity_data_flag::BLOCKED_USING_SHIELD
            }
            pumpkin::plugin::player::BedrockStatusFlag::BlockedUsingDamagedShield => {
                entity_data_flag::BLOCKED_USING_DAMAGED_SHIELD
            }
            pumpkin::plugin::player::BedrockStatusFlag::Sleeping => entity_data_flag::SLEEPING,
            pumpkin::plugin::player::BedrockStatusFlag::WantsToWake => {
                entity_data_flag::WANTS_TO_WAKE
            }
            pumpkin::plugin::player::BedrockStatusFlag::TradeInterest => {
                entity_data_flag::TRADE_INTEREST
            }
            pumpkin::plugin::player::BedrockStatusFlag::DoorBreaker => {
                entity_data_flag::DOOR_BREAKER
            }
            pumpkin::plugin::player::BedrockStatusFlag::BreakingObstruction => {
                entity_data_flag::BREAKING_OBSTRUCTION
            }
            pumpkin::plugin::player::BedrockStatusFlag::DoorOpener => entity_data_flag::DOOR_OPENER,
            pumpkin::plugin::player::BedrockStatusFlag::Captain => entity_data_flag::CAPTAIN,
            pumpkin::plugin::player::BedrockStatusFlag::Stunned => entity_data_flag::STUNNED,
            pumpkin::plugin::player::BedrockStatusFlag::Roaring => entity_data_flag::ROARING,
            pumpkin::plugin::player::BedrockStatusFlag::DelayedAttack => {
                entity_data_flag::DELAYED_ATTACK
            }
            pumpkin::plugin::player::BedrockStatusFlag::AvoidingMobs => {
                entity_data_flag::AVOIDING_MOBS
            }
            pumpkin::plugin::player::BedrockStatusFlag::AvoidingBlock => {
                entity_data_flag::AVOIDING_BLOCK
            }
            pumpkin::plugin::player::BedrockStatusFlag::FacingTargetToRangeAttack => {
                entity_data_flag::FACING_TARGET_TO_RANGE_ATTACK
            }
            pumpkin::plugin::player::BedrockStatusFlag::HiddenWhenInvisible => {
                entity_data_flag::HIDDEN_WHEN_INVISIBLE
            }
            pumpkin::plugin::player::BedrockStatusFlag::InUi => entity_data_flag::IN_UI,
            pumpkin::plugin::player::BedrockStatusFlag::Stalking => entity_data_flag::STALKING,
            pumpkin::plugin::player::BedrockStatusFlag::Emoting => entity_data_flag::EMOTING,
            pumpkin::plugin::player::BedrockStatusFlag::Celebrating => {
                entity_data_flag::CELEBRATING
            }
            pumpkin::plugin::player::BedrockStatusFlag::Admiring => entity_data_flag::ADMIRING,
            pumpkin::plugin::player::BedrockStatusFlag::CelebratingSpecial => {
                entity_data_flag::CELEBRATING_SPECIAL
            }
            pumpkin::plugin::player::BedrockStatusFlag::OutOfControl => {
                entity_data_flag::OUT_OF_CONTROL
            }
            pumpkin::plugin::player::BedrockStatusFlag::RamAttack => entity_data_flag::RAM_ATTACK,
            pumpkin::plugin::player::BedrockStatusFlag::PlayingDead => {
                entity_data_flag::PLAYING_DEAD
            }
            pumpkin::plugin::player::BedrockStatusFlag::InAscendingBlock => {
                entity_data_flag::IN_ASCENDING_BLOCK
            }
            pumpkin::plugin::player::BedrockStatusFlag::OverDescendingBlock => {
                entity_data_flag::OVER_DESCENDING_BLOCK
            }
            pumpkin::plugin::player::BedrockStatusFlag::Croaking => entity_data_flag::CROAKING,
            pumpkin::plugin::player::BedrockStatusFlag::DigestMob => entity_data_flag::DIGEST_MOB,
            pumpkin::plugin::player::BedrockStatusFlag::JumpGoal => entity_data_flag::JUMP_GOAL,
            pumpkin::plugin::player::BedrockStatusFlag::Emerging => entity_data_flag::EMERGING,
            pumpkin::plugin::player::BedrockStatusFlag::Sniffing => entity_data_flag::SNIFFING,
            pumpkin::plugin::player::BedrockStatusFlag::Digging => entity_data_flag::DIGGING,
            pumpkin::plugin::player::BedrockStatusFlag::SonicBoom => entity_data_flag::SONIC_BOOM,
            pumpkin::plugin::player::BedrockStatusFlag::HasDashTimeout => {
                entity_data_flag::HAS_DASH_TIMEOUT
            }
            pumpkin::plugin::player::BedrockStatusFlag::PushTowardsClosestSpace => {
                entity_data_flag::PUSH_TOWARDS_CLOSEST_SPACE
            }
            pumpkin::plugin::player::BedrockStatusFlag::Scenting => entity_data_flag::SCENTING,
            pumpkin::plugin::player::BedrockStatusFlag::Rising => entity_data_flag::RISING,
            pumpkin::plugin::player::BedrockStatusFlag::FeelingHappy => {
                entity_data_flag::FEELING_HAPPY
            }
            pumpkin::plugin::player::BedrockStatusFlag::Searching => entity_data_flag::SEARCHING,
            pumpkin::plugin::player::BedrockStatusFlag::Crawling => entity_data_flag::CRAWLING,
            pumpkin::plugin::player::BedrockStatusFlag::BodyRotationBlocked => {
                entity_data_flag::BODY_ROTATION_BLOCKED
            }
            pumpkin::plugin::player::BedrockStatusFlag::RenderWhenInvisible => {
                entity_data_flag::RENDER_WHEN_INVISIBLE
            }
            pumpkin::plugin::player::BedrockStatusFlag::BodyRotationAxisAligned => {
                entity_data_flag::BODY_ROTATION_AXIS_ALIGNED
            }
            pumpkin::plugin::player::BedrockStatusFlag::Collidable => entity_data_flag::COLLIDABLE,
            pumpkin::plugin::player::BedrockStatusFlag::WasdAirControlled => {
                entity_data_flag::WASD_AIR_CONTROLLED
            }
            pumpkin::plugin::player::BedrockStatusFlag::DoesServerAuthOnlyDismount => {
                entity_data_flag::DOES_SERVER_AUTH_ONLY_DISMOUNT
            }
            pumpkin::plugin::player::BedrockStatusFlag::BodyRotationAlwaysFollowsHead => {
                entity_data_flag::BODY_ROTATION_ALWAYS_FOLLOWS_HEAD
            }
            pumpkin::plugin::player::BedrockStatusFlag::CanUseVerticalMovementAction => {
                entity_data_flag::CAN_USE_VERTICAL_MOVEMENT_ACTION
            }
            pumpkin::plugin::player::BedrockStatusFlag::RotationLockedToVehicle => {
                entity_data_flag::ROTATION_LOCKED_TO_VEHICLE
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
const fn from_wasm_bedrock_disconnect_reason(
    reason: pumpkin::plugin::player::BedrockDisconnectReason,
) -> DisconnectReason {
    match reason {
        pumpkin::plugin::player::BedrockDisconnectReason::Unknown => DisconnectReason::Unknown,
        pumpkin::plugin::player::BedrockDisconnectReason::CantConnectNoInternet => {
            DisconnectReason::CantConnectNoInternet
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoPermissions => {
            DisconnectReason::NoPermissions
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UnrecoverableError => {
            DisconnectReason::UnrecoverableError
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ThirdPartyBlocked => {
            DisconnectReason::ThirdPartyBlocked
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ThirdPartyNoInternet => {
            DisconnectReason::ThirdPartyNoInternet
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ThirdPartyBadIp => {
            DisconnectReason::ThirdPartyBadIP
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ThirdPartyNoServerOrServerLocked => {
            DisconnectReason::ThirdPartyNoServerOrServerLocked
        }
        pumpkin::plugin::player::BedrockDisconnectReason::VersionMismatch => {
            DisconnectReason::VersionMismatch
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SkinIssue => DisconnectReason::SkinIssue,
        pumpkin::plugin::player::BedrockDisconnectReason::InviteSessionNotFound => {
            DisconnectReason::InviteSessionNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EduLevelSettingsMissing => {
            DisconnectReason::EduLevelSettingsMissing
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LocalServerNotFound => {
            DisconnectReason::LocalServerNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LegacyDisconnect => {
            DisconnectReason::LegacyDisconnect
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UserLeaveGameAttempted => {
            DisconnectReason::UserLeaveGameAttempted
        }
        pumpkin::plugin::player::BedrockDisconnectReason::PlatformLockedSkinsError => {
            DisconnectReason::PlatformLockedSkinsError
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsWorldUnassigned => {
            DisconnectReason::RealmsWorldUnassigned
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsServerCantConnect => {
            DisconnectReason::RealmsServerCantConnect
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsServerHidden => {
            DisconnectReason::RealmsServerHidden
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsServerDisabledBeta => {
            DisconnectReason::RealmsServerDisabledBeta
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsServerDisabled => {
            DisconnectReason::RealmsServerDisabled
        }
        pumpkin::plugin::player::BedrockDisconnectReason::CrossPlatformDisabled => {
            DisconnectReason::CrossPlatformDisabled
        }
        pumpkin::plugin::player::BedrockDisconnectReason::CantConnect => {
            DisconnectReason::CantConnect
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SessionNotFound => {
            DisconnectReason::SessionNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ClientSettingsIncompatibleWithServer => {
            DisconnectReason::ClientSettingsIncompatibleWithServer
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ServerFull => {
            DisconnectReason::ServerFull
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidPlatformSkin => {
            DisconnectReason::InvalidPlatformSkin
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditionVersionMismatch => {
            DisconnectReason::EditionVersionMismatch
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditionMismatch => {
            DisconnectReason::EditionMismatch
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LevelNewerThanExeVersion => {
            DisconnectReason::LevelNewerThanExeVersion
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoFailOccurred => {
            DisconnectReason::NoFailOccurred
        }
        pumpkin::plugin::player::BedrockDisconnectReason::BannedSkin => {
            DisconnectReason::BannedSkin
        }
        pumpkin::plugin::player::BedrockDisconnectReason::Timeout => DisconnectReason::Timeout,
        pumpkin::plugin::player::BedrockDisconnectReason::ServerNotFound => {
            DisconnectReason::ServerNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::OutdatedServer => {
            DisconnectReason::OutdatedServer
        }
        pumpkin::plugin::player::BedrockDisconnectReason::OutdatedClient => {
            DisconnectReason::OutdatedClient
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoPremiumPlatform => {
            DisconnectReason::NoPremiumPlatform
        }
        pumpkin::plugin::player::BedrockDisconnectReason::MultiplayerDisabled => {
            DisconnectReason::MultiplayerDisabled
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoWifi => DisconnectReason::NoWiFi,
        pumpkin::plugin::player::BedrockDisconnectReason::WorldCorruption => {
            DisconnectReason::WorldCorruption
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoReason => DisconnectReason::NoReason,
        pumpkin::plugin::player::BedrockDisconnectReason::Disconnected => {
            DisconnectReason::Disconnected
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidPlayer => {
            DisconnectReason::InvalidPlayer
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LoggedInOtherLocation => {
            DisconnectReason::LoggedInOtherLocation
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ServerIdConflict => {
            DisconnectReason::ServerIdConflict
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NotAllowed => {
            DisconnectReason::NotAllowed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NotAuthenticated => {
            DisconnectReason::NotAuthenticated
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidTenant => {
            DisconnectReason::InvalidTenant
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UnknownPacket => {
            DisconnectReason::UnknownPacket
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UnexpectedPacket => {
            DisconnectReason::UnexpectedPacket
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidCommandRequestPacket => {
            DisconnectReason::InvalidCommandRequestPacket
        }
        pumpkin::plugin::player::BedrockDisconnectReason::HostSuspended => {
            DisconnectReason::HostSuspended
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LoginPacketNoRequest => {
            DisconnectReason::LoginPacketNoRequest
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LoginPacketNoCert => {
            DisconnectReason::LoginPacketNoCert
        }
        pumpkin::plugin::player::BedrockDisconnectReason::MissingClient => {
            DisconnectReason::MissingClient
        }
        pumpkin::plugin::player::BedrockDisconnectReason::Kicked => DisconnectReason::Kicked,
        pumpkin::plugin::player::BedrockDisconnectReason::KickedForExploit => {
            DisconnectReason::KickedForExploit
        }
        pumpkin::plugin::player::BedrockDisconnectReason::KickedForIdle => {
            DisconnectReason::KickedForIdle
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ResourcePackProblem => {
            DisconnectReason::ResourcePackProblem
        }
        pumpkin::plugin::player::BedrockDisconnectReason::IncompatiblePack => {
            DisconnectReason::IncompatiblePack
        }
        pumpkin::plugin::player::BedrockDisconnectReason::OutOfStorage => {
            DisconnectReason::OutOfStorage
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidLevel => {
            DisconnectReason::InvalidLevel
        }
        pumpkin::plugin::player::BedrockDisconnectReason::DisconnectPacket => {
            DisconnectReason::DisconnectPacket
        }
        pumpkin::plugin::player::BedrockDisconnectReason::BlockMismatch => {
            DisconnectReason::BlockMismatch
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidHeights => {
            DisconnectReason::InvalidHeights
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidWidths => {
            DisconnectReason::InvalidWidths
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ConnectionLost => {
            DisconnectReason::ConnectionLost
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ZombieConnection => {
            DisconnectReason::ZombieConnection
        }
        pumpkin::plugin::player::BedrockDisconnectReason::Shutdown => DisconnectReason::Shutdown,
        pumpkin::plugin::player::BedrockDisconnectReason::ReasonNotSet => {
            DisconnectReason::ReasonNotSet
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LoadingStateTimeout => {
            DisconnectReason::LoadingStateTimeout
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ResourcePackLoadingFailed => {
            DisconnectReason::ResourcePackLoadingFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SearchingForSessionLoadingScreenFailed => {
            DisconnectReason::SearchingForSessionLoadingScreenFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetProtocolVersion => {
            DisconnectReason::NetherNetProtocolVersion
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SubsystemStatusError => {
            DisconnectReason::SubsystemStatusError
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EmptyAuthFromDiscovery => {
            DisconnectReason::EmptyAuthFromDiscovery
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EmptyUrlFromDiscovery => {
            DisconnectReason::EmptyUrlFromDiscovery
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ExpiredAuthFromDiscovery => {
            DisconnectReason::ExpiredAuthFromDiscovery
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UnknownSignalServiceSignInFailure => {
            DisconnectReason::UnknownSignalServiceSignInFailure
        }
        pumpkin::plugin::player::BedrockDisconnectReason::XblJoinLobbyFailure => {
            DisconnectReason::XBLJoinLobbyFailure
        }
        pumpkin::plugin::player::BedrockDisconnectReason::UnspecifiedClientInstanceDisconnection => {
            DisconnectReason::UnspecifiedClientInstanceDisconnection
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSessionNotFound => {
            DisconnectReason::NetherNetSessionNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetCreatePeerConnection => {
            DisconnectReason::NetherNetCreatePeerConnection
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetIce => {
            DisconnectReason::NetherNetICE
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetConnectRequest => {
            DisconnectReason::NetherNetConnectRequest
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetConnectResponse => {
            DisconnectReason::NetherNetConnectResponse
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetNegotiationTimeout => {
            DisconnectReason::NetherNetNegotiationTimeout
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetInactivityTimeout => {
            DisconnectReason::NetherNetInactivityTimeout
        }
        pumpkin::plugin::player::BedrockDisconnectReason::StaleConnectionBeingReplaced => {
            DisconnectReason::StaleConnectionBeingReplaced
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsSessionNotFound => {
            DisconnectReason::RealmsSessionNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::BadPacket => DisconnectReason::BadPacket,
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetFailedToCreateOffer => {
            DisconnectReason::NetherNetFailedToCreateOffer
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetFailedToCreateAnswer => {
            DisconnectReason::NetherNetFailedToCreateAnswer
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetFailedToSetLocalDescription => {
            DisconnectReason::NetherNetFailedToSetLocalDescription
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetFailedToSetRemoteDescription => {
            DisconnectReason::NetherNetFailedToSetRemoteDescription
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetNegotiationTimeoutWaitingForResponse => {
            DisconnectReason::NetherNetNegotiationTimeoutWaitingForResponse
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetNegotiationTimeoutWaitingForAccept => {
            DisconnectReason::NetherNetNegotiationTimeoutWaitingForAccept
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetIncomingConnectionIgnored => {
            DisconnectReason::NetherNetIncomingConnectionIgnored
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingParsingFailure => {
            DisconnectReason::NetherNetSignalingParsingFailure
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingUnknownError => {
            DisconnectReason::NetherNetSignalingUnknownError
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingUnicastDeliveryFailed => {
            DisconnectReason::NetherNetSignalingUnicastDeliveryFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingBroadcastDeliveryFailed => {
            DisconnectReason::NetherNetSignalingBroadcastDeliveryFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingGenericDeliveryFailed => {
            DisconnectReason::NetherNetSignalingGenericDeliveryFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorMismatchEditorWorld => {
            DisconnectReason::EditorMismatchEditorWorld
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorMismatchVanillaWorld => {
            DisconnectReason::EditorMismatchVanillaWorld
        }
        pumpkin::plugin::player::BedrockDisconnectReason::WorldTransferNotPrimaryClient => {
            DisconnectReason::WorldTransferNotPrimaryClient
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RequestServerShutdown => {
            DisconnectReason::RequestServerShutdown
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ClientGameSetupCancelled => {
            DisconnectReason::ClientGameSetupCancelled
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ClientGameSetupFailed => {
            DisconnectReason::ClientGameSetupFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NoVenue => DisconnectReason::NoVenue,
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetSignalingSigninFailed => {
            DisconnectReason::NetherNetSignalingSigninFailed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SessionAccessDenied => {
            DisconnectReason::SessionAccessDenied
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ServiceSigninIssue => {
            DisconnectReason::ServiceSigninIssue
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetNoSignalingChannel => {
            DisconnectReason::NetherNetNoSignalingChannel
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetNotLoggedIn => {
            DisconnectReason::NetherNetNotLoggedIn
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetClientSignalingError => {
            DisconnectReason::NetherNetClientSignalingError
        }
        pumpkin::plugin::player::BedrockDisconnectReason::SubClientLoginDisabled => {
            DisconnectReason::SubClientLoginDisabled
        }
        pumpkin::plugin::player::BedrockDisconnectReason::DeepLinkTryingToOpenDemoWorldWhileSignedIn => {
            DisconnectReason::DeepLinkTryingToOpenDemoWorldWhileSignedIn
        }
        pumpkin::plugin::player::BedrockDisconnectReason::AsyncJoinTaskDenied => {
            DisconnectReason::AsyncJoinTaskDenied
        }
        pumpkin::plugin::player::BedrockDisconnectReason::RealmsTimelineRequired => {
            DisconnectReason::RealmsTimelineRequired
        }
        pumpkin::plugin::player::BedrockDisconnectReason::GuestWithoutHost => {
            DisconnectReason::GuestWithoutHost
        }
        pumpkin::plugin::player::BedrockDisconnectReason::FailedToJoinExperience => {
            DisconnectReason::FailedToJoinExperience
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetDataChannelClosed => {
            DisconnectReason::NetherNetDataChannelClosed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::DiscoveryEnvironmentMismatch => {
            DisconnectReason::DiscoveryEnvironmentMismatch
        }
        pumpkin::plugin::player::BedrockDisconnectReason::HostWithoutKeys => {
            DisconnectReason::HostWithoutKeys
        }
        pumpkin::plugin::player::BedrockDisconnectReason::HostSignedOut => {
            DisconnectReason::HostSignedOut
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ScriptWatchdogException => {
            DisconnectReason::ScriptWatchdogException
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ScriptMemoryLimitExceeded => {
            DisconnectReason::ScriptMemoryLimitExceeded
        }
        pumpkin::plugin::player::BedrockDisconnectReason::StorageLowDuringGameplay => {
            DisconnectReason::StorageLowDuringGameplay
        }
        pumpkin::plugin::player::BedrockDisconnectReason::StorageFullDuringGameplay => {
            DisconnectReason::StorageFullDuringGameplay
        }
        pumpkin::plugin::player::BedrockDisconnectReason::LevelStorageCorruption => {
            DisconnectReason::LevelStorageCorruption
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditionMismatchVanillaToEdu => {
            DisconnectReason::EditionMismatchVanillaToEdu
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditionMismatchEduToVanilla => {
            DisconnectReason::EditionMismatchEduToVanilla
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorMismatchEditorToVanilla => {
            DisconnectReason::EditorMismatchEditorToVanilla
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorMismatchVanillaToEditor => {
            DisconnectReason::EditorMismatchVanillaToEditor
        }
        pumpkin::plugin::player::BedrockDisconnectReason::DenyListed => {
            DisconnectReason::DenyListed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NonceMissing => {
            DisconnectReason::NonceMissing
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NonceNotFound => {
            DisconnectReason::NonceNotFound
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NonceExpired => {
            DisconnectReason::NonceExpired
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NonceNotValid => {
            DisconnectReason::NonceNotValid
        }
        pumpkin::plugin::player::BedrockDisconnectReason::HostDisconnected => {
            DisconnectReason::HostDisconnected
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorJoinIntentPolicyFailure => {
            DisconnectReason::EditorJoinIntentPolicyFailure
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NetherNetIdentityNotAllowed => {
            DisconnectReason::NetherNetIdentityNotAllowed
        }
        pumpkin::plugin::player::BedrockDisconnectReason::InvalidName => {
            DisconnectReason::InvalidName
        }
        pumpkin::plugin::player::BedrockDisconnectReason::ExpiredToken => {
            DisconnectReason::ExpiredToken
        }
        pumpkin::plugin::player::BedrockDisconnectReason::HostAcceptsNoTypeOfAuth => {
            DisconnectReason::HostAcceptsNoTypeOfAuth
        }
        pumpkin::plugin::player::BedrockDisconnectReason::NotAuthenticatedFastFail => {
            DisconnectReason::NotAuthenticatedFastFail
        }
        pumpkin::plugin::player::BedrockDisconnectReason::EditorNotAllowed => {
            DisconnectReason::EditorNotAllowed
        }
    }
}

impl pumpkin::plugin::player::Host for PluginHostState {}

impl From<pumpkin::plugin::player::PlayerAbilities>
    for pumpkin_plugin_host::players::PlayerAbilities
{
    fn from(value: pumpkin::plugin::player::PlayerAbilities) -> Self {
        Self {
            invulnerable: value.invulnerable,
            flying: value.flying,
            allow_flying: value.allow_flying,
            creative: value.creative,
            allow_modify_world: value.allow_modify_world,
            fly_speed: value.fly_speed,
            walk_speed: value.walk_speed,
        }
    }
}
impl From<pumpkin_plugin_host::players::PlayerAbilities>
    for pumpkin::plugin::player::PlayerAbilities
{
    fn from(value: pumpkin_plugin_host::players::PlayerAbilities) -> Self {
        Self {
            invulnerable: value.invulnerable,
            flying: value.flying,
            allow_flying: value.allow_flying,
            creative: value.creative,
            allow_modify_world: value.allow_modify_world,
            fly_speed: value.fly_speed,
            walk_speed: value.walk_speed,
        }
    }
}
impl From<PlayerSkin> for pumpkin_plugin_host::players::PlayerSkin {
    fn from(value: PlayerSkin) -> Self {
        Self {
            value: value.value,
            signature: value.signature,
        }
    }
}
impl From<pumpkin_plugin_host::players::PlayerSkin> for PlayerSkin {
    fn from(value: pumpkin_plugin_host::players::PlayerSkin) -> Self {
        Self {
            value: value.value,
            signature: value.signature,
        }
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

impl pumpkin::plugin::player::HostPlayer for PluginHostState {
    fn drop(&mut self, rep: Resource<Player>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin::plugin::player::HostJavaPlayer for PluginHostState {
    fn send_raw_packet(
        &mut self,
        player: Resource<pumpkin::plugin::player::JavaPlayer>,
        packet_id: i32,
        payload: Vec<u8>,
    ) -> wasmtime::Result<()> {
        let player = self.get(&player)?.clone();

        let client = player
            .client
            .java()
            .ok_or_else(|| wasmtime::Error::msg("Not a java player"))?;
        client.try_enqueue_raw_packet_direct(packet_id, &payload);
        Ok(())
    }

    fn send_raw_packet_data_unobserved(
        &mut self,
        player: Resource<pumpkin::plugin::player::JavaPlayer>,
        data: Vec<u8>,
    ) -> wasmtime::Result<()> {
        let player = self.get(&player)?.clone();
        let client = player
            .client
            .java()
            .ok_or_else(|| wasmtime::Error::msg("Not a java player"))?;
        client.try_enqueue_packet_data_unobserved(bytes::Bytes::from(data));
        Ok(())
    }

    fn drop(&mut self, rep: Resource<pumpkin::plugin::player::JavaPlayer>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin::plugin::player::HostJavaPlayerWithStore<PluginHostState>
    for HasSelf<PluginHostState>
{
    async fn send_packet(
        accessor: &Accessor<PluginHostState, Self>,
        player: Resource<pumpkin::plugin::player::JavaPlayer>,
        packet: pumpkin::plugin::java_packets::ClientboundPacket,
    ) -> wasmtime::Result<()> {
        let player = accessor.get_res(&player)?;

        let client = player
            .client
            .java()
            .ok_or_else(|| wasmtime::Error::msg("Not a java player"))?;
        if let Some(bytes) = crate::generated_packets::serialize_java_packet(
            &packet,
            pumpkin_data::packet::CURRENT_MC_VERSION,
        ) {
            client.try_enqueue_packet_data(bytes);
        }
        Ok(())
    }
}

impl pumpkin::plugin::player::HostBedrockPlayer for PluginHostState {
    fn send_raw_packet(
        &mut self,
        player: Resource<pumpkin::plugin::player::BedrockPlayer>,
        packet_id: u16,
        payload: Vec<u8>,
    ) -> wasmtime::Result<()> {
        let player = self.get(&player)?.clone();

        if let pumpkin_core::net::ClientPlatform::Bedrock(client) = player.client.as_ref() {
            client.try_enqueue_raw_packet_direct(packet_id, &payload);
        }
        Ok(())
    }

    fn drop(
        &mut self,
        rep: Resource<pumpkin::plugin::player::BedrockPlayer>,
    ) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin::plugin::player::HostBedrockPlayerWithStore<PluginHostState>
    for HasSelf<PluginHostState>
{
    async fn send_packet(
        accessor: &Accessor<PluginHostState, Self>,
        player: Resource<pumpkin::plugin::player::BedrockPlayer>,
        packet: pumpkin::plugin::bedrock_packets::ClientboundPacket,
    ) -> wasmtime::Result<()> {
        let player = accessor.get_res(&player)?.clone();

        if let Some(bytes) = crate::generated_packets::serialize_bedrock_packet(&packet) {
            in_active_context(accessor, player.client.send_packet_now_data(bytes)).await?;
        }
        Ok(())
    }
}
