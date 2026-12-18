use crate::{HostResult, permission::Permission};
use pumpkin_core::{command::argument_builder::ArgumentBuilder, plugin::DynEventHandler};
use pumpkin_macros::api;
use ref_cast::RefCast;
use std::sync::{Arc, Weak};

pub const API_SINCE: &str = "0.1.0";

#[api(resource = "server")]
pub type Server = Arc<pumpkin_core::server::Server>;
#[api(resource = "command")]
pub type Command = crate::command::Command;
#[api(import = "event", name = "event-type")]
pub type EventType = &'static str;
#[api(import = "event")]
pub type EventPriority = pumpkin_core::plugin::EventPriority;
#[api(import = "player", name = "java-minecraft-version")]
pub type JavaMinecraftVersion = pumpkin_util::version::JavaMinecraftVersion;

/// Verified marketplace information belonging to the loaded plugin.
#[api]
#[derive(Clone)]
pub struct MarketplaceMetadata {
    /// Base URL of the issuing marketplace.
    pub marketplace_url: String,
    pub plugin_id: i64,
    pub plugin_name: String,
    /// Semantic version of the signed plugin.
    pub version: String,
    pub dev_id: i64,
    pub dev_name: String,
    pub is_paid: bool,
    /// Buyer ID, or zero for a free plugin.
    pub user_id: i64,
    /// Private license key for the buyer, if issued.
    pub license_key: Option<String>,
    /// ISO 8601 timestamp of the signed release.
    pub issued_at: String,
}

/// Creates a handler that calls back into the plugin which owns this context.
pub trait EventSource: Send + Sync {
    fn handler(
        self: Arc<Self>,
        id: u32,
        priority: EventPriority,
        blocking: bool,
        source: String,
    ) -> Arc<dyn DynEventHandler>;
}

pub struct PluginContext {
    pub core: Arc<pumpkin_core::plugin::Context>,
    pub events: Option<Weak<dyn EventSource>>,
    pub data_folder: String,
    pub marketplace: Option<MarketplaceMetadata>,
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct Context(pub Arc<PluginContext>);

impl<'a> From<&'a Arc<PluginContext>> for &'a Context {
    fn from(context: &'a Arc<PluginContext>) -> Self {
        Context::ref_cast(context)
    }
}

#[api(resource = "context", mapped)]
impl Context {
    /// Registers a handler owned by this plugin. Only blocking handlers can write back changes.
    /// Either kind of handler may suspend.
    pub fn register_event(
        &self,
        handler_id: u32,
        event_type: EventType,
        event_priority: EventPriority,
        blocking: bool,
    ) -> HostResult<()> {
        let plugin = self
            .0
            .events
            .as_ref()
            .ok_or("Plugin state uninitialized")?
            .upgrade()
            .ok_or("Plugin has been dropped")?;
        let handler = plugin.handler(
            handler_id,
            event_priority,
            blocking,
            self.0.core.get_metadata().name.clone(),
        );
        self.0.core.register_event_dyn(event_type, &handler);
        Ok(())
    }

    /// Consumes the command tree. The first name is the main command and the rest are aliases.
    #[api(blocking)]
    pub fn register_command(&self, command: Command, permission: String) {
        let aliases = command.names.get(1..).unwrap_or_default();
        self.0
            .core
            .register_command_with_aliases(command.builder.build(), aliases, permission);
    }

    /// Resends the command tree to all connected players.
    #[api(blocking)]
    pub fn reload_commands_for_everyone(&self) {
        self.0.core.reload_commands_for_everyone();
    }

    /// Registers a permission in this plugin's namespace or returns the registration error.
    pub fn register_permission(&self, permission: Permission) -> Result<(), String> {
        self.0.core.register_permission(permission.into())
    }

    /// Replaces the additional Java versions translated by this plugin until unload.
    pub fn register_java_versions(&self, versions: Vec<JavaMinecraftVersion>) {
        self.0.core.register_java_versions(versions);
    }

    /// Replaces the additional Bedrock protocol numbers translated by this plugin until unload.
    pub fn register_bedrock_versions(&self, protocols: Vec<u32>) {
        self.0.core.register_bedrock_versions(protocols);
    }

    /// Returns the plugin's private directory in its own filesystem view.
    #[must_use]
    pub fn get_data_folder(&self) -> String {
        self.0.data_folder.clone()
    }

    /// Returns another handle to the server that loaded this plugin.
    #[must_use]
    pub fn get_server(&self) -> Server {
        self.0.core.server.clone()
    }

    /// Returns verified metadata for this plugin, or none when no signature was verified.
    #[must_use]
    pub fn get_marketplace_metadata(&self) -> Option<MarketplaceMetadata> {
        self.0.marketplace.clone()
    }
}
