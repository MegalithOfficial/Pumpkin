//! Existing 0.2 guests borrow a manager even for server-wide datapack queries.
use crate::{
    RequireServer,
    pumpkin::plugin::{
        datapack::{EnablePosition, Host, HostWithStore},
        server::Server,
    },
    state::{FromResource, PluginHostState},
};
use std::sync::Arc;
use wasmtime::component::{HasSelf, Linker, Resource, ResourceType};

struct Manager;

impl FromResource for Manager {
    type Internal = Arc<pumpkin_core::server::Server>;
}

fn validate<T: FromResource<Internal = Arc<pumpkin_core::server::Server>>>(
    state: &PluginHostState,
    handle: &Resource<T>,
) -> wasmtime::Result<()> {
    if !Arc::ptr_eq(state.get(handle)?, state.require_server()?) {
        wasmtime::bail!("Datapack handle belongs to a different server");
    }
    Ok(())
}

pub(super) fn add_to_linker(linker: &mut Linker<PluginHostState>) -> wasmtime::Result<()> {
    // Reopen the current instances. An exact 0.2.0 instance with just the getter
    // would shadow every other server method during Wasmtime's semver lookup.
    linker.instance("pumpkin:plugin/server@0.2.1")?.func_wrap(
        "[method]server.get-datapack-manager",
        |mut caller, (server,): (Resource<Server>,)| {
            let state = caller.data_mut();
            validate(state, &server)?;
            Ok((state.add::<Manager>(state.require_server()?.clone())?,))
        },
    )?;
    let mut packs = linker.instance("pumpkin:plugin/datapack@0.2.1")?;
    packs.resource(
        "datapack-manager",
        ResourceType::host::<Manager>(),
        |mut caller, rep| caller.data_mut().drop(Resource::<Manager>::new_own(rep)),
    )?;

    macro_rules! method {
        ($name:literal, $method:ident $(, $arg:ident: $ty:ty)*) => {
            packs.func_wrap(
                concat!("[method]datapack-manager.", $name),
                |mut caller, (manager, $($arg,)*): (Resource<Manager>, $($ty,)*)| {
                    let state = caller.data_mut();
                    validate(state, &manager)?;
                    Ok((Host::$method(state, $($arg,)* )?,))
                },
            )?;
        };
        (async $name:literal, $method:ident $(, $arg:ident: $ty:ty)*) => {
            packs.func_wrap_concurrent(
                concat!("[method]datapack-manager.", $name),
                |accessor, (manager, $($arg,)*): (Resource<Manager>, $($ty,)*)| {
                    Box::pin(async move {
                        accessor.with(|mut host| validate(host.get(), &manager))?;
                        let result = <HasSelf<PluginHostState> as HostWithStore<PluginHostState>>::$method(
                            accessor, $($arg,)*
                        ).await?;
                        Ok((result,))
                    })
                },
            )?;
        };
    }

    method!("list-all-packs", list_all_packs);
    method!("list-enabled-packs", list_enabled_packs);
    method!("list-available-packs", list_available_packs);
    method!("get-pack", get_pack, name: String);
    method!("is-enabled", is_enabled, name: String);
    method!(async "enable-pack", enable_pack, name: String, position: EnablePosition);
    method!(async "disable-pack", disable_pack, name: String);
    method!(async "reload", reload);
    method!(async "execute-function", execute_function, name: String);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{new_engine, setup_linker};
    use wasmtime::{Store, component::Component};

    include!("../../tests/fixtures/server.rs");

    #[test]
    fn invalid_ownership_and_type_leave_the_original_resource_intact() -> wasmtime::Result<()> {
        struct Count;
        impl FromResource for Count {
            type Internal = u32;
        }
        let mut state = PluginHostState::new();
        let value = state.add::<Count>(42)?;
        assert!(
            state
                .drop(Resource::<Count>::new_borrow(value.rep()))
                .is_err()
        );
        assert!(
            state
                .drop(Resource::<Manager>::new_own(value.rep()))
                .is_err()
        );
        assert_eq!(state.take(value)?, 42);
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn legacy_guest_borrows_and_drops_the_manager() -> wasmtime::Result<()> {
        let (dir, server) = test_server().await?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let linker = setup_linker(&engine)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/legacy_datapack.wat"),
        )?;
        let mut state = PluginHostState::new();
        let handle = state.add::<Server>(server.clone())?;
        state.server = Some(server);
        let mut store = Store::new(&engine, state);
        let guest = linker.instantiate_async(&mut store, &component).await?;
        let probe = guest.get_typed_func::<(Resource<Server>,), (bool,)>(&mut store, "probe")?;
        let (enabled,) = probe
            .call_async(&mut store, (Resource::new_borrow(handle.rep()),))
            .await?;
        assert!(enabled);
        store.data_mut().drop(handle)?;
        assert!(store.data().resource_table.is_empty());
        Ok(())
    }
}
