use crate::{plugin::WasmPlugin, runtime::guest_exports};
use pumpkin_core::server::Server;
use pumpkin_plugin_host::scheduler::TaskOwner;
pub use pumpkin_plugin_host::scheduler::TaskScheduler;
use std::sync::Arc;

impl TaskOwner for WasmPlugin {
    fn scheduler(&self) -> &TaskScheduler {
        &self.task_scheduler
    }

    fn dispatch(self: Arc<Self>, server: &Arc<Server>, handler_id: u32) {
        let plugin = self;
        let server_clone = server.clone();

        server.spawn_task(async move {
            let plugin_instance = plugin.plugin_instance.clone();
            if let Err(error) = plugin
                .store
                .call_guest(move |mut guest| {
                    Box::pin(async move {
                        let instance = guest_exports::<crate::Plugin>(&plugin_instance)?;
                        let server_resource = instance
                            .needs_server_handle()
                            .then(|| guest.with(|mut store| store.data_mut().add(server_clone)))
                            .transpose()?;
                        instance
                            .call_handle_task(&mut guest, handler_id, server_resource)
                            .await
                    })
                })
                .await
            {
                tracing::error!(handler_id, %error, "Wasm scheduled task failed");
            }
        });
    }
}
