use crate::{HostContext, HostResult};
use pumpkin_core::data::datapack::{
    DatapackEnablePosition, DatapackInfo as CoreInfo, DatapackManager,
};
use pumpkin_macros::api;

pub const API_SINCE: &str = "0.1.0";

/// Information about a discovered or loaded datapack.
#[api]
pub struct DatapackInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub pack_format: u32,
    pub is_enabled: bool,
    pub recipe_count: u32,
    pub function_count: u32,
}

impl From<CoreInfo> for DatapackInfo {
    fn from(info: CoreInfo) -> Self {
        Self {
            id: info.id,
            name: info.name,
            description: info.description,
            pack_format: info.pack_format,
            is_enabled: info.is_enabled,
            recipe_count: info.recipe_count as u32,
            function_count: info.function_count as u32,
        }
    }
}

/// Position options for enabling a datapack relative to other packs.
#[api]
pub enum EnablePosition {
    First,
    Last,
    Before(String),
    After(String),
}

impl From<EnablePosition> for DatapackEnablePosition {
    fn from(position: EnablePosition) -> Self {
        match position {
            EnablePosition::First => Self::First,
            EnablePosition::Last => Self::Last,
            EnablePosition::Before(name) => Self::Before(name),
            EnablePosition::After(name) => Self::After(name),
        }
    }
}

fn pack_infos(packs: Vec<CoreInfo>) -> Vec<DatapackInfo> {
    packs.into_iter().map(DatapackInfo::from).collect()
}

/// Returns all known datapacks (both enabled and available/disabled).
#[api]
pub fn list_all_packs(ctx: &HostContext<'_>) -> HostResult<Vec<DatapackInfo>> {
    Ok(pack_infos(DatapackManager::list_all_packs(
        ctx.require_server()?,
    )))
}

/// Returns only currently enabled datapacks.
#[api]
pub fn list_enabled_packs(ctx: &HostContext<'_>) -> HostResult<Vec<DatapackInfo>> {
    Ok(pack_infos(DatapackManager::list_enabled_packs(
        ctx.require_server()?,
    )))
}

/// Returns available (disabled) datapacks.
#[api]
pub fn list_available_packs(ctx: &HostContext<'_>) -> HostResult<Vec<DatapackInfo>> {
    Ok(pack_infos(DatapackManager::list_available_packs(
        ctx.require_server()?,
    )))
}

/// Retrieves details about a specific datapack by name or ID.
#[api]
pub fn get_pack(ctx: &HostContext<'_>, name: &str) -> HostResult<Option<DatapackInfo>> {
    Ok(DatapackManager::get_pack_info(ctx.require_server()?, name).map(DatapackInfo::from))
}

/// Checks if a datapack is currently enabled.
#[api]
pub fn is_enabled(ctx: &HostContext<'_>, name: &str) -> HostResult<bool> {
    Ok(DatapackManager::is_pack_enabled(
        ctx.require_server()?,
        name,
    ))
}

/// Enables a datapack with a specific priority position.
#[api(blocking)]
pub fn enable_pack(
    ctx: &HostContext<'_>,
    name: &str,
    position: EnablePosition,
) -> HostResult<Result<(), String>> {
    Ok(DatapackManager::enable_pack(
        ctx.require_server()?,
        name,
        position.into(),
    ))
}

/// Disables an enabled datapack.
#[api(blocking)]
pub fn disable_pack(ctx: &HostContext<'_>, name: &str) -> HostResult<Result<(), String>> {
    Ok(DatapackManager::disable_pack(ctx.require_server()?, name))
}

/// Reloads all enabled datapacks, recipes, and function tags,
/// synchronizes recipes with online players, and triggers `#minecraft:load`.
#[api(blocking)]
pub fn reload(ctx: &HostContext<'_>) -> HostResult<Result<(), String>> {
    Ok(DatapackManager::reload(ctx.require_server()?))
}

/// Executes a datapack function or function tag (e.g. "namespace:fn" or "#namespace:tag").
/// Returns the number of commands executed.
#[api(blocking)]
pub fn execute_function(ctx: &HostContext<'_>, name: &str) -> HostResult<Result<u32, String>> {
    Ok(
        DatapackManager::execute_function_from_console(ctx.require_server()?, name)
            .map(|count| count as u32),
    )
}
