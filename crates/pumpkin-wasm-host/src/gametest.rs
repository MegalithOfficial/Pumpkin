use crate::plugin::WasmPlugin;
use crate::pumpkin::plugin::gametest::{AsyncTestCallbackId, Test};
use crate::runtime::guest_exports;
use pumpkin_core::server::Server;
use pumpkin_gametest::{GameTestContext, GameTestError, GameTestFunction, GameTestResult};
use pumpkin_plugin_host::gametest::TestOwner;
use std::sync::{Arc, Mutex, Weak};
use wasmtime::component::Resource;

// Taking the list on unload also closes registration against concurrent guest calls.
pub(crate) type RegisteredTests = Mutex<Option<Vec<Arc<dyn GameTestFunction>>>>;

impl TestOwner for WasmPlugin {
    fn register(
        self: Arc<Self>,
        server: &Arc<Server>,
        id: String,
        callback: u32,
    ) -> Result<(), String> {
        let owner = Arc::downgrade(&self);
        let function: Arc<dyn GameTestFunction> = Arc::new(move |test: GameTestContext| {
            let plugin = owner.upgrade();
            async move {
                let plugin = plugin.ok_or_else(unloaded)?;
                plugin.invoke_test(callback, Arc::new(test)).await
            }
        });
        let mut tests = self
            .tests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let active = tests.as_mut().ok_or("Plugin is unloading")?;
        server.register_plugin_test(id, &function)?;
        active.push(function);
        Ok(())
    }
}

fn unloaded() -> GameTestError {
    GameTestError::World("GameTest plugin is no longer active".into())
}

impl WasmPlugin {
    pub(crate) fn clear_tests(&self) {
        self.tests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
    }

    async fn invoke_test(&self, id: u32, test: Arc<GameTestContext>) -> GameTestResult<()> {
        if self
            .tests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_none()
        {
            return Err(unloaded());
        }
        let instance = self.plugin_instance.clone();
        let context = Arc::downgrade(&test);
        self.store
            .call_guest(move |mut guest| {
                Box::pin(async move {
                    let plugin = guest_exports::<crate::Plugin>(&instance)?;
                    let callback = AsyncTestCallbackId { id };
                    let handle =
                        guest.with(|mut store| store.data_mut().add::<Test>(context.clone()))?;
                    let rep = handle.rep();
                    let result = match plugin {
                        crate::Plugin::Wasm(plugin) => {
                            let callbacks = plugin.common.pumpkin_plugin_gametest_callbacks();
                            guest
                                .call(callbacks.func_invoke_async_test(), (callback, handle))
                                .await
                        }
                        crate::Plugin::Native(plugin) => {
                            let plugin = plugin.clone();
                            guest
                                .call_native_concurrent(move || {
                                    plugin.call_invoke_async_test(callback, handle)
                                })
                                .await
                        }
                    };
                    if result.is_err() {
                        guest.with(|mut store| {
                            // A trapping guest may already have dropped the handle and reused its slot.
                            let handle = Resource::<Test>::new_own(rep);
                            let state = store.data_mut();
                            if state
                                .get(&handle)
                                .is_ok_and(|value| Weak::ptr_eq(value, &context))
                            {
                                state.discard(handle);
                            }
                        });
                    }
                    result
                })
            })
            .await
            .map_err(|error| GameTestError::World(format!("GameTest callback failed: {error}")))?;
        // The controller preserves any assertion failure reported during the callback.
        test.succeed();
        Ok(())
    }
}

impl From<AsyncTestCallbackId> for u32 {
    fn from(value: AsyncTestCallbackId) -> Self {
        value.id
    }
}
