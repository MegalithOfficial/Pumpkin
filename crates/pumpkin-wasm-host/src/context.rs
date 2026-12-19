use crate::{
    events::{WasmPluginEventHandler, event_type_to_name},
    plugin::WasmPlugin,
    pumpkin::plugin::{context::Context, event::EventType},
    state::PluginHostState,
};
use pumpkin_core::plugin::{DynEventHandler, EventPriority};
use pumpkin_plugin_host::context::{EventSource, PluginContext};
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
            marketplace: self.marketplace_metadata.clone(),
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
