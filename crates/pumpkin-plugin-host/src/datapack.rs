use pumpkin_core::{
    data::datapack::{DatapackEnablePosition, DatapackInfo, DatapackManager},
    server::Server,
};
use pumpkin_macros::api;
use std::sync::Arc;

/// Global manager for inspecting and controlling server datapacks.
pub struct Datapacks;

#[api(resource = "datapack-manager")]
impl Datapacks {
    /// Returns all known datapacks (both enabled and available/disabled).
    #[must_use]
    pub fn list_all_packs(server: &Server) -> Vec<DatapackInfo> {
        DatapackManager::list_all_packs(server)
    }

    /// Returns only currently enabled datapacks.
    #[must_use]
    pub fn list_enabled_packs(server: &Server) -> Vec<DatapackInfo> {
        DatapackManager::list_enabled_packs(server)
    }

    /// Returns available (disabled) datapacks.
    #[must_use]
    pub fn list_available_packs(server: &Server) -> Vec<DatapackInfo> {
        DatapackManager::list_available_packs(server)
    }

    /// Retrieves details about a specific datapack by name or ID.
    #[must_use]
    pub fn get_pack(server: &Server, name: &str) -> Option<DatapackInfo> {
        DatapackManager::get_pack_info(server, name)
    }

    /// Checks if a datapack is currently enabled.
    #[api(name = "is-enabled")]
    #[must_use]
    pub fn is_pack_enabled(server: &Server, name: &str) -> bool {
        DatapackManager::is_pack_enabled(server, name)
    }

    /// Enables a datapack with a specific priority position.
    #[api(blocking)]
    pub fn enable_pack(
        server: &Arc<Server>,
        name: &str,
        position: DatapackEnablePosition,
    ) -> Result<(), String> {
        DatapackManager::enable_pack(server, name, position)
    }

    /// Disables an enabled datapack.
    #[api(blocking)]
    pub fn disable_pack(server: &Arc<Server>, name: &str) -> Result<(), String> {
        DatapackManager::disable_pack(server, name)
    }

    /// Reloads all enabled datapacks, recipes, and function tags,
    /// synchronizes recipes with online players, and triggers `#minecraft:load`.
    #[api(blocking)]
    pub fn reload(server: &Arc<Server>) -> Result<(), String> {
        DatapackManager::reload(server)
    }
}

/// Executes a datapack function or function tag (e.g. "namespace:fn" or "#namespace:tag").
/// Returns the number of commands executed.
#[api(resource = "datapack-manager", blocking)]
pub fn execute_function(server: &Arc<Server>, name: &str) -> Result<u32, String> {
    DatapackManager::execute_function_from_console(server, name).map(|count| count as u32)
}
