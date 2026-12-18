use crate::{
    events::{WasmPluginEventHandler, event_type_to_name},
    plugin::WasmPlugin,
    pumpkin::plugin::{context::Context, event::EventType, player::JavaMinecraftVersion},
    signature::PumpkinMetadata,
    state::PluginHostState,
};
use pumpkin_core::plugin::{DynEventHandler, EventPriority};
use pumpkin_plugin_host::context::{EventSource, MarketplaceMetadata, PluginContext};
use std::sync::{Arc, Weak};
use wasmtime::component::Resource;

impl EventSource for WasmPlugin {
    fn handler(
        self: Arc<Self>,
        handler_id: u32,
        priority: EventPriority,
        blocking: bool,
        source: String,
    ) -> Arc<dyn DynEventHandler> {
        Arc::new(WasmPluginEventHandler {
            handler_id,
            priority,
            blocking,
            plugin: self,
            source,
        })
    }
}

impl From<EventType> for &'static str {
    fn from(event: EventType) -> Self {
        event_type_to_name(event)
    }
}

impl From<JavaMinecraftVersion> for pumpkin_util::version::JavaMinecraftVersion {
    fn from(version: JavaMinecraftVersion) -> Self {
        crate::player::from_wasm_java_version(version)
    }
}

impl From<PumpkinMetadata> for MarketplaceMetadata {
    fn from(meta: PumpkinMetadata) -> Self {
        Self {
            marketplace_url: meta.marketplace_url,
            plugin_id: meta.plugin_id,
            plugin_name: meta.plugin_name,
            version: meta.version,
            dev_id: meta.dev_id,
            dev_name: meta.dev_name,
            is_paid: meta.is_paid,
            user_id: meta.user_id,
            license_key: meta.license_key,
            issued_at: meta.issued_at,
        }
    }
}

impl PluginHostState {
    pub(crate) fn add_context(
        &mut self,
        core: Arc<pumpkin_core::plugin::Context>,
    ) -> wasmtime::Result<Resource<Context>> {
        self.add(Arc::new(PluginContext {
            core,
            events: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn EventSource>),
            data_folder: self
                .native_data_folder
                .clone()
                .unwrap_or_else(|| "data".into()),
            marketplace: self.marketplace_metadata.clone().map(Into::into),
        }))
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        pumpkin::plugin::{
            context::{Context, HostContext},
            text::HostTextComponent,
        },
        state::PluginHostState,
    };
    use wasmtime::component::Resource;
    #[test]
    fn stale_context_cannot_read_metadata_or_discard_a_reused_slot() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let text = state.text("replacement".into())?;
        let rep = text.rep();
        assert!(HostContext::get_data_folder(&mut state, Resource::new_borrow(rep)).is_err());
        assert!(
            HostContext::get_marketplace_metadata(&mut state, Resource::new_borrow(rep)).is_err()
        );
        state.discard::<Context>(Resource::new_own(rep));
        HostTextComponent::drop(&mut state, text)?;
        assert!(state.resource_table.is_empty());
        Ok(())
    }
}
