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

sdk_exports!(datapack);
