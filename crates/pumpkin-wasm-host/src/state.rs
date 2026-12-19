use pumpkin_plugin_host::{
    gametest::TestOwner, scheduler::TaskOwner, world_generation::GeneratorBackend,
};
use std::{
    future::Future,
    sync::{Arc, Weak},
};

use wasmtime::component::{Resource, ResourceTable};
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};
use wasmtime_wasi_http::{
    RequestOptions, WasiBody, WasiHttpCtx, WasiHttpCtxView, WasiHttpHooks, WasiHttpView,
};

use crate::plugin::WasmPlugin;
use pumpkin_core::server::Server;
use pumpkin_plugin_host::HostContext;

use pumpkin_plugin_host::command::CommandCallbacks;
pub use pumpkin_plugin_host::inventory::InventoryProvider;
use pumpkin_plugin_host::mob_control::GoalCallbacks;
pub use pumpkin_plugin_host::scoreboard::ScoreboardProvider;

pub use pumpkin_plugin_host::block_entity::Container as ContainerBlockEntity;

pub struct PluginHostState {
    pub wasi_ctx: WasiCtx,
    pub wasi_http_ctx: WasiHttpCtx,
    pub wasi_http_hooks: PluginHttpHooks,
    pub resource_table: ResourceTable,
    pub limits: wasmtime::StoreLimits,
    pub plugin: Option<Weak<WasmPlugin>>,
    pub server: Option<Arc<Server>>,
    pub permissions: Arc<[String]>,
    pub name: Option<String>,
    pub marketplace_metadata: Option<crate::signature::PumpkinMetadata>,
    /// Host filesystem data folder path for native WIT plugins (which do not run inside a WASI preopen).
    pub native_data_folder: Option<String>,
    pub plugin_context: Option<Weak<pumpkin_core::plugin::Context>>,
}

/// Only owned values can cross the blocking task boundary.
pub(crate) struct ApiSnapshot {
    tests: Option<Weak<dyn TestOwner>>,
    goal_callbacks: Option<Weak<dyn GoalCallbacks>>,
    commands: Option<Weak<dyn CommandCallbacks>>,
    generators: Option<Weak<dyn GeneratorBackend>>,
    plugin_context: Option<Weak<pumpkin_core::plugin::Context>>,
    task_owner: Option<Weak<dyn TaskOwner>>,
    server: Option<Arc<Server>>,
    name: Option<String>,
    permissions: Arc<[String]>,
}

impl ApiSnapshot {
    pub(crate) fn context(&self) -> HostContext<'_> {
        HostContext {
            tests: self.tests.clone(),
            goal_callbacks: self.goal_callbacks.clone(),
            commands: self.commands.clone(),
            task_owner: self.task_owner.clone(),
            generators: self.generators.clone(),
            plugin_context: self.plugin_context.as_ref(),
            server: self.server.as_ref(),
            name: self.name.as_deref(),
            permissions: &self.permissions,
        }
    }
}

impl Default for PluginHostState {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginHostState {
    fn task_owner(&self) -> Option<Weak<dyn TaskOwner>> {
        self.plugin
            .clone()
            .map(|plugin| plugin as Weak<dyn TaskOwner>)
    }

    /// A mapped variant can have no guest representation even when the host value exists.
    pub(crate) fn map_optional<T, U: Into<Option<R>>, R>(
        &mut self,
        value: Option<T>,
        convert: impl FnOnce(&mut Self, T) -> wasmtime::Result<U>,
    ) -> wasmtime::Result<Option<R>> {
        value
            .map(|item| convert(self, item))
            .transpose()
            .map(|item| item.and_then(Into::into))
    }

    pub(crate) fn api_context(&self) -> HostContext<'_> {
        HostContext {
            tests: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn TestOwner>),
            goal_callbacks: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn GoalCallbacks>),
            commands: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn CommandCallbacks>),
            task_owner: self.task_owner(),
            generators: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn GeneratorBackend>),
            plugin_context: self.plugin_context.as_ref(),
            server: self.server.as_ref(),
            name: self.name.as_deref(),
            permissions: &self.permissions,
        }
    }

    pub(crate) fn api_snapshot(&self) -> ApiSnapshot {
        ApiSnapshot {
            tests: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn TestOwner>),
            goal_callbacks: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn GoalCallbacks>),
            commands: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn CommandCallbacks>),
            task_owner: self.task_owner(),
            generators: self
                .plugin
                .clone()
                .map(|plugin| plugin as Weak<dyn GeneratorBackend>),
            plugin_context: self.plugin_context.clone(),
            server: self.server.clone(),
            name: self.name.clone(),
            permissions: self.permissions.clone(),
        }
    }

    #[must_use]
    pub fn new() -> Self {
        let resource_table = ResourceTable::new();
        Self {
            wasi_ctx: WasiCtxBuilder::new()
                .inherit_stdout() // allow messages & errors to be printed
                .inherit_stderr() // before `on_load`, e.g. during metadata retrieval
                .build(),
            wasi_http_ctx: WasiHttpCtx::new(),
            wasi_http_hooks: PluginHttpHooks::new(),
            resource_table,
            limits: wasmtime::StoreLimitsBuilder::new().build(),
            plugin: None,
            server: None,
            permissions: Arc::default(),
            name: None,
            marketplace_metadata: None,
            native_data_folder: None,
            plugin_context: None,
        }
    }

    /// get a **borrowed** (or **owned**) [`Resource`]'s value from the resource table
    pub fn get<T: FromResource>(&self, res: &Resource<T>) -> wasmtime::Result<&T::Internal> {
        Ok(self.resource_table.get(&Resource::new_borrow(res.rep()))?)
    }

    pub fn get_mut<T: FromResource>(
        &mut self,
        res: &Resource<T>,
    ) -> wasmtime::Result<&mut T::Internal> {
        Ok(self
            .resource_table
            .get_mut(&Resource::new_borrow(res.rep()))?)
    }

    /// always returns an owned [`Resource`]
    pub fn add<T: FromResource>(&mut self, item: T::Internal) -> wasmtime::Result<Resource<T>> {
        Ok(Resource::new_own(self.resource_table.push(item)?.rep()))
    }

    /// take the value of an **owned** [`Resource`] from the resource table
    #[expect(
        clippy::needless_pass_by_value,
        reason = "Our 'cloning' then deletion of the handle wouldn't be sound if it still exists"
    )]
    pub fn take<T: FromResource>(&mut self, res: Resource<T>) -> wasmtime::Result<T::Internal> {
        if !res.owned() {
            wasmtime::bail!("expected an owned resource");
        }
        // ResourceTable::delete removes the entry before downcasting it.
        self.get(&res)?;
        Ok(self.resource_table.delete(Resource::new_own(res.rep()))?)
    }

    /// requires an **owned** [`Resource`]
    pub fn drop<T: FromResource>(&mut self, res: Resource<T>) -> wasmtime::Result<()> {
        self.take(res)?;
        Ok(())
    }

    // Ownership transfers for the entire list, including entries after a bad handle.
    pub(crate) fn take_many<T: FromResource>(
        &mut self,
        handles: Vec<Resource<T>>,
    ) -> wasmtime::Result<Vec<T::Internal>> {
        let mut handles = handles.into_iter();
        let mut items = Vec::with_capacity(handles.len());
        while let Some(handle) = handles.next() {
            match self.take(handle) {
                Ok(item) => items.push(item),
                Err(error) => {
                    for remaining in handles {
                        self.discard(remaining);
                    }
                    return Err(error);
                }
            }
        }
        Ok(items)
    }

    pub(crate) fn add_many<T: FromResource>(
        &mut self,
        items: Vec<T::Internal>,
    ) -> wasmtime::Result<Vec<Resource<T>>> {
        let mut handles = Vec::with_capacity(items.len());
        for item in items {
            match self.add(item) {
                Ok(handle) => handles.push(handle),
                Err(error) => {
                    for handle in handles {
                        self.discard(handle);
                    }
                    return Err(error);
                }
            }
        }
        Ok(handles)
    }

    // Empty slots retain their indices. Ownership still transfers for the entire list.
    pub(crate) fn take_optional_many<T: FromResource>(
        &mut self,
        handles: Vec<Option<Resource<T>>>,
    ) -> wasmtime::Result<Vec<Option<T::Internal>>> {
        let mut handles = handles.into_iter();
        let result: wasmtime::Result<_> = handles
            .by_ref()
            .map(|handle| handle.map(|item| self.take(item)).transpose())
            .collect();
        if result.is_err() {
            for remaining in handles.flatten() {
                self.discard(remaining);
            }
        }
        result
    }

    pub(crate) fn add_optional_many<T: FromResource>(
        &mut self,
        items: Vec<Option<T::Internal>>,
    ) -> wasmtime::Result<Vec<Option<Resource<T>>>> {
        let mut handles = Vec::with_capacity(items.len());
        for item in items {
            match item.map(|item| self.add(item)).transpose() {
                Ok(handle) => handles.push(handle),
                Err(error) => {
                    for handle in handles.into_iter().flatten() {
                        self.discard(handle);
                    }
                    return Err(error);
                }
            }
        }
        Ok(handles)
    }

    pub fn discard<T: FromResource>(&mut self, res: Resource<T>) {
        let _ = self.drop(res);
    }

    pub fn discard_to_be_removed<T: FromResource>(&mut self, res: &Resource<T>) {
        assert!(res.owned());
        let _ = self
            .resource_table
            .delete::<T::Internal>(Resource::new_own(res.rep()));
    }
}

/// This trait could also be replaced with a bunch of `with: {}` definitions in the-
/// bindgen! macro. That would however enforce that said macro stays in this crate.
pub trait FromResource: Sized + 'static
where
    Resource<Self>: Send + Sync + 'static,
{
    type Internal: Send + Sync + 'static;
}

pub struct PluginHttpHooks {
    pub allow_outbound: bool,
}

impl PluginHttpHooks {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            allow_outbound: false,
        }
    }
}

impl Default for PluginHttpHooks {
    fn default() -> Self {
        Self::new()
    }
}

impl WasiHttpHooks for PluginHttpHooks {
    fn send_request(
        &mut self,
        request: hyper::Request<WasiBody>,
        options: Option<RequestOptions>,
        fut: Box<dyn Future<Output = wasmtime_wasi_http::Result<()>> + Send>,
    ) -> Box<
        dyn Future<
                Output = wasmtime_wasi_http::Result<(
                    hyper::Response<WasiBody>,
                    Box<dyn Future<Output = wasmtime_wasi_http::Result<()>> + Send>,
                )>,
            > + Send,
    > {
        if !self.allow_outbound {
            return Box::new(async { Err(wasmtime_wasi_http::Error::HttpRequestDenied) });
        }

        wasmtime_wasi_http::default_hooks().send_request(request, options, fut)
    }
}

impl WasiView for PluginHostState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi_ctx,
            table: &mut self.resource_table,
        }
    }
}

impl WasiHttpView for PluginHostState {
    fn http(&mut self) -> WasiHttpCtxView<'_> {
        WasiHttpCtxView {
            ctx: &mut self.wasi_http_ctx,
            table: &mut self.resource_table,
            hooks: &mut self.wasi_http_hooks,
        }
    }
}
