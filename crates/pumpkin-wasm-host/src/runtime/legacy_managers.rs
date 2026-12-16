//! Pre-migration Wasm guests borrow service handles. Validate those handles
//! before calling the current interface and release them on guest drop.
use crate::{
    RequireServer,
    pumpkin::plugin::{
        datapack, operators, permission::PermissionLevel, server::Server, uuid::Uuid, whitelist,
    },
    state::{FromResource, PluginHostState},
};
use std::{convert::identity, sync::Arc};
use wasmtime::component::{HasSelf, Linker, LinkerInstance, Resource, ResourceType};

struct DatapackManager;
struct WhitelistManager;
struct OpManager;
impl FromResource for OpManager {
    type Internal = Arc<pumpkin_core::server::Server>;
}

impl FromResource for DatapackManager {
    type Internal = Arc<pumpkin_core::server::Server>;
}

impl FromResource for WhitelistManager {
    type Internal = Arc<pumpkin_core::server::Server>;
}

fn validate<T: FromResource<Internal = Arc<pumpkin_core::server::Server>>>(
    state: &PluginHostState,
    handle: &Resource<T>,
) -> wasmtime::Result<()> {
    if !Arc::ptr_eq(state.get(handle)?, state.require_server()?) {
        wasmtime::bail!("Service handle belongs to a different server");
    }
    Ok(())
}

fn manager<'a, T: FromResource<Internal = Arc<pumpkin_core::server::Server>>>(
    linker: &'a mut Linker<PluginHostState>,
    interface: &str,
    name: &str,
) -> wasmtime::Result<LinkerInstance<'a, PluginHostState>> {
    // An exact 0.2.0 instance containing only the getter would shadow the
    // other server methods during Wasmtime's semver lookup.
    linker.instance("pumpkin:plugin/server@0.2.1")?.func_wrap(
        &format!("[method]server.get-{name}"),
        |mut caller, (server,): (Resource<Server>,)| {
            let state = caller.data_mut();
            validate(state, &server)?;
            Ok((state.add::<T>(state.require_server()?.clone())?,))
        },
    )?;
    let mut instance = linker.instance(interface)?;
    instance.resource(name, ResourceType::host::<T>(), |mut caller, rep| {
        caller.data_mut().drop(Resource::<T>::new_own(rep))
    })?;
    Ok(instance)
}

const fn single<T>(value: T) -> (T,) {
    (value,)
}

// Only list operations that existed on the legacy resource. Future service
// functions must not implicitly become part of the legacy contract.
macro_rules! service {
    ($linker:ident, $handle:ty, $api:ident, $interface:literal, $name:literal,
        sync { $($old:literal => $method:ident($($arg:ident: $ty:ty),*);)* }
        async { $($legacy:literal => $deferred:ident($($param:ident: $kind:ty),*) -> $wrap:ident;)* }
    ) => {{
        let mut instance = manager::<$handle>($linker, $interface, $name)?;
        $(
            instance.func_wrap(
                concat!("[method]", $name, ".", $old),
                |mut caller, (handle, $($arg,)*): (Resource<$handle>, $($ty,)*)| {
                    let state = caller.data_mut();
                    validate(state, &handle)?;
                    Ok(($api::Host::$method(state, $($arg,)* )?,))
                },
            )?;
        )*
        $(
            instance.func_wrap_concurrent(
                concat!("[method]", $name, ".", $legacy),
                |accessor, (handle, $($param,)*): (Resource<$handle>, $($kind,)*)| {
                    Box::pin(async move {
                        accessor.with(|mut host| validate(host.get(), &handle))?;
                        <HasSelf<PluginHostState> as $api::HostWithStore<PluginHostState>>::$deferred(
                            accessor, $($param,)*
                        ).await.map($wrap)
                    })
                },
            )?;
        )*
    }};
}

pub(super) fn add_to_linker(linker: &mut Linker<PluginHostState>) -> wasmtime::Result<()> {
    service!(linker, DatapackManager, datapack, "pumpkin:plugin/datapack@0.2.1", "datapack-manager",
        sync {
            "list-all-packs" => list_all_packs();
            "list-enabled-packs" => list_enabled_packs();
            "list-available-packs" => list_available_packs();
            "get-pack" => get_pack(name: String);
            "is-enabled" => is_enabled(name: String);
        }
        async {
            "enable-pack" => enable_pack(name: String, position: datapack::EnablePosition) -> single;
            "disable-pack" => disable_pack(name: String) -> single;
            "reload" => reload() -> single;
            "execute-function" => execute_function(name: String) -> single;
        }
    );
    service!(linker, OpManager, operators, "pumpkin:plugin/server@0.2.1", "op-manager",
        sync {
            "is-op" => is_op(id: Uuid);
            "get-op" => get_op(id: Uuid);
            "get-permission-level" => get_permission_level(id: Uuid);
            "list-ops" => list_ops();
        }
        async {
            "op-player" => op_player(name: String, id: Uuid, level: PermissionLevel, bypass: bool) -> identity;
            "deop-player" => deop_player(id: Uuid) -> single;
        }
    );
    service!(linker, WhitelistManager, whitelist, "pumpkin:plugin/server@0.2.1", "whitelist-manager",
        sync {
            "list-entries" => list_entries();
            "is-enabled" => is_enabled();
            "is-whitelisted" => is_whitelisted(id: Uuid);
        }
        async {
            "set-enabled" => set_enabled(enabled: bool) -> identity;
        }
    );
    // These old imports are plain WIT functions. Suspend the guest during disk
    // access, without changing their WIT function kind or retaining a store borrow.
    let mut server = linker.instance("pumpkin:plugin/server@0.2.1")?;
    server.func_wrap_async(
        "[method]whitelist-manager.add-player",
        |caller, (handle, name, id): (Resource<WhitelistManager>, String, Uuid)| {
            let snapshot = whitelist_snapshot(caller.data(), &handle);
            Box::new(async move {
                let snapshot = snapshot?;
                save_entry(move || {
                    pumpkin_plugin_host::whitelist::add_player(&snapshot.context(), name, id.into())
                })
                .await
            })
        },
    )?;
    server.func_wrap_async(
        "[method]whitelist-manager.remove-player",
        |caller, (handle, id): (Resource<WhitelistManager>, Uuid)| {
            let snapshot = whitelist_snapshot(caller.data(), &handle);
            Box::new(async move {
                let snapshot = snapshot?;
                save_entry(move || {
                    pumpkin_plugin_host::whitelist::remove_player(&snapshot.context(), id.into())
                })
                .await
            })
        },
    )?;
    Ok(())
}

fn whitelist_snapshot(
    state: &PluginHostState,
    handle: &Resource<WhitelistManager>,
) -> wasmtime::Result<crate::state::ApiSnapshot> {
    validate(state, handle)?;
    Ok(state.api_snapshot())
}

async fn save_entry(
    operation: impl FnOnce() -> pumpkin_plugin_host::HostResult<bool> + Send + 'static,
) -> wasmtime::Result<(bool,)> {
    tokio::task::spawn_blocking(operation)
        .await?
        .map(single)
        .map_err(wasmtime::Error::msg)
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
                .drop(Resource::<DatapackManager>::new_own(value.rep()))
                .is_err()
        );
        assert_eq!(state.take(value)?, 42);
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn legacy_guest_borrows_and_drops_managers() -> wasmtime::Result<()> {
        let (dir, server) = test_server().await?;
        server
            .white_list
            .store(true, std::sync::atomic::Ordering::Relaxed);
        server
            .data
            .operator_config
            .write()
            .map_err(|_| wasmtime::Error::msg("operator list unavailable"))?
            .ops
            .push(pumpkin_config::op::Op::new(
                uuid::Uuid::from_u64_pair(17, 31),
                "Alex".into(),
                pumpkin_util::PermissionLvl::Three,
                true,
            ));
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let linker = setup_linker(&engine)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/legacy_managers.wat"),
        )?;
        let mut state = PluginHostState::new();
        let handle = state.add::<Server>(server.clone())?;
        state.server = Some(server);
        let id = Uuid { high: 17, low: 31 };
        let Some(entry) = operators::Host::get_op(&mut state, id)? else {
            wasmtime::bail!("operator missing from current interface");
        };
        assert!(entry.bypasses_player_limit);
        assert!(matches!(entry.level, PermissionLevel::Three));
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
