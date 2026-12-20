//! Event payload enums. Aliases without a name get generated conversions;
//! named ones convert through handwritten `From` impls in the Wasm host.
use pumpkin_macros::api;

#[api(import = "event")]
pub type PlayerFishState = pumpkin_core::plugin::api::events::player::fish::PlayerFishState;
#[api(import = "event")]
pub type InteractAction =
    pumpkin_core::plugin::api::events::player::player_interact_event::InteractAction;
#[api(import = "event")]
pub type TargetReason = pumpkin_core::plugin::api::events::entity::entity_target::TargetReason;
#[api(import = "event")]
pub type EntityInteractionAction = pumpkin_protocol::java::server::play::ActionType;
#[api(import = "event")]
pub type ServerLoadType = pumpkin_core::plugin::api::events::server::server_load::LoadType;
#[api(import = "common", name = "click-type")]
pub type ClickType = pumpkin_inventory::screen_handler::ClickType;
#[api(import = "event", name = "java-connection-state")]
pub type JavaConnectionState = pumpkin_protocol::ConnectionState;
