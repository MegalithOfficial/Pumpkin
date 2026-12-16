//! Inspect and manage datapacks on the active server.
//!
//! ```rust,no_run
//! use pumpkin_plugin_api::datapack::{self, EnablePosition};
//!
//! async fn enable_custom_pack() -> Result<(), String> {
//!     if !datapack::is_enabled("my_custom_pack") {
//!         datapack::enable_pack("my_custom_pack".into(), EnablePosition::Last).await?;
//!     }
//!     Ok(())
//! }
//! ```

pub use crate::wit::pumpkin::plugin::datapack::{
    DatapackInfo, EnablePosition, disable_pack, enable_pack, execute_function, get_pack,
    is_enabled, list_all_packs, list_available_packs, list_enabled_packs, reload,
};
