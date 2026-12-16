use super::run_blocking;
use crate::pumpkin::plugin::datapack::{
    DatapackInfo as WitDatapackInfo, DatapackManager as WitDatapackManager,
    EnablePosition as WitEnablePosition, Host as DatapackHost, HostDatapackManager,
    HostDatapackManagerWithStore,
};
use crate::state::PluginHostState;
use crate::{AccessorExt, RequireServer};
use wasmtime::component::{Accessor, HasSelf, Resource};

impl DatapackHost for PluginHostState {}

include!(concat!(env!("OUT_DIR"), "/datapack.rs"));

fn to_wit_datapack_info(info: pumpkin_core::data::datapack::DatapackInfo) -> WitDatapackInfo {
    WitDatapackInfo {
        id: info.id,
        name: info.name,
        description: info.description,
        pack_format: info.pack_format,
        is_enabled: info.is_enabled,
        recipe_count: info.recipe_count as u32,
        function_count: info.function_count as u32,
    }
}

fn to_data_enable_position(
    pos: WitEnablePosition,
) -> pumpkin_core::data::datapack::DatapackEnablePosition {
    match pos {
        WitEnablePosition::First => pumpkin_core::data::datapack::DatapackEnablePosition::First,
        WitEnablePosition::Last => pumpkin_core::data::datapack::DatapackEnablePosition::Last,
        WitEnablePosition::Before(s) => {
            pumpkin_core::data::datapack::DatapackEnablePosition::Before(s)
        }
        WitEnablePosition::After(s) => {
            pumpkin_core::data::datapack::DatapackEnablePosition::After(s)
        }
    }
}
