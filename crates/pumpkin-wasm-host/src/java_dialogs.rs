use crate::pumpkin::plugin::java_dialogs::Host;
use crate::state::PluginHostState;

impl Host for PluginHostState {}

impl crate::pumpkin::plugin::java_dialogs::Dialog {
    pub(crate) fn into_host(
        self,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<pumpkin_plugin_host::java_clients::Dialog> {
        crate::events::dialog::take_dialog(state, self)
    }
}
