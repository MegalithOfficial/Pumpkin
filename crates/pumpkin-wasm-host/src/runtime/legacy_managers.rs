//! Pre-migration Wasm guests borrow service handles. Validate those handles
//! before calling the current interface and release them on guest drop.
use crate::{
    RequireServer,
    pumpkin::plugin::{
        bans::BanOptions,
        player::{BanIpOptions, BanPlayerOptions},
    },
    state::{FromResource, PluginHostState},
};
use std::sync::Arc;
use wasmtime::component::{HasSelf, Linker, LinkerInstance, Resource, ResourceType};

include!(concat!(env!("OUT_DIR"), "/legacy_managers.rs"));

fn validate<T: FromResource<Internal = Arc<pumpkin_core::server::Server>>>(
    state: &PluginHostState,
    handle: &Resource<T>,
) -> wasmtime::Result<()> {
    if !Arc::ptr_eq(state.get(handle)?, state.require_server()?) {
        wasmtime::bail!("Service handle belongs to a different server");
    }
    Ok(())
}

fn manager<
    'a,
    T: FromResource<Internal = Arc<pumpkin_core::server::Server>>,
    P: FromResource<Internal = Arc<pumpkin_core::server::Server>>,
>(
    linker: &'a mut Linker<PluginHostState>,
    provider: &str,
    getter: &str,
    interface: &str,
    name: &str,
) -> wasmtime::Result<LinkerInstance<'a, PluginHostState>> {
    // An exact 0.2.0 instance containing only the getter would shadow the
    // other server methods during Wasmtime's semver lookup.
    linker
        .instance(provider)?
        .func_wrap(getter, |mut caller, (server,): (Resource<P>,)| {
            let state = caller.data_mut();
            validate(state, &server)?;
            Ok((state.add::<T>(state.require_server()?.clone())?,))
        })?;
    let mut instance = linker.instance(interface)?;
    instance.resource(name, ResourceType::host::<T>(), |mut caller, rep| {
        caller.data_mut().drop(Resource::<T>::new_own(rep))
    })?;
    Ok(instance)
}

const fn single<T>(value: T) -> (T,) {
    (value,)
}

// Legacy durations start before the call queues for blocking execution.
fn legacy_expiry(
    absolute: Option<String>,
    seconds: Option<u64>,
) -> wasmtime::Result<Option<String>> {
    if seconds.is_none() {
        return Ok(absolute);
    }
    Ok(pumpkin_plugin_host::bans::parse_ban_expiry(None, seconds)
        .map_err(wasmtime::Error::msg)?
        .map(|time| time.format(&time::format_description::well_known::Rfc3339))
        .transpose()?)
}

fn ban_player_options(
    state: &mut PluginHostState,
    options: BanPlayerOptions,
) -> wasmtime::Result<BanOptions> {
    Ok(BanOptions {
        reason: options
            .reason
            .map(|r| state.take(r))
            .transpose()?
            .map(pumpkin_util::text::TextComponent::to_pretty_console),
        source: options.source,
        expires_at_utc: legacy_expiry(options.expires_at_utc, options.duration_seconds)?,
        duration_seconds: None,
        kick: options.kick_if_online,
        log_to_console: options.log_to_console,
    })
}

fn ban_ip_options(
    state: &mut PluginHostState,
    options: BanIpOptions,
) -> wasmtime::Result<BanOptions> {
    ban_player_options(
        state,
        BanPlayerOptions {
            reason: options.reason,
            source: options.source,
            expires_at_utc: options.expires_at_utc,
            duration_seconds: options.duration_seconds,
            kick_if_online: options.kick_matching_players,
            log_to_console: options.log_to_console,
        },
    )
}

fn service_snapshot<T: FromResource<Internal = Arc<pumpkin_core::server::Server>>>(
    state: &PluginHostState,
    handle: &Resource<T>,
) -> wasmtime::Result<(
    crate::state::ApiSnapshot,
    Option<Arc<crate::plugin::WasmPlugin>>,
)> {
    validate(state, handle)?;
    let plugin = state
        .plugin
        .as_ref()
        .map(|weak| {
            weak.upgrade()
                .ok_or_else(|| wasmtime::Error::msg("Plugin instance not available"))
        })
        .transpose()?;
    Ok((state.api_snapshot(), plugin))
}

// A standalone component store has no plugin call chain.
async fn run_service<T: Send + 'static>(
    plugin: Option<Arc<crate::plugin::WasmPlugin>>,
    operation: impl FnOnce() -> T + Send + 'static,
) -> wasmtime::Result<T> {
    if let Some(plugin) = plugin {
        plugin
            .store
            .spawn_blocking_in_active_context(operation)
            .await
    } else {
        Ok(tokio::task::spawn_blocking(operation).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pumpkin::plugin::{
        operators, permission::PermissionLevel, server::Server, uuid::Uuid,
    };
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
                .drop(Resource::<Server>::new_own(value.rep()))
                .is_err()
        );
        assert_eq!(state.take(value)?, 42);
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn failed_conversion_consumes_the_owned_reason() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let options = BanIpOptions {
            reason: Some(state.add(pumpkin_util::text::TextComponent::text("expired"))?),
            source: None,
            expires_at_utc: None,
            duration_seconds: Some(u64::MAX),
            kick_matching_players: false,
            log_to_console: false,
        };
        assert!(ban_ip_options(&mut state, options).is_err());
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
        let (_other_dir, other) = test_server().await?;
        state.server = Some(other);
        assert!(validate(&state, &handle).is_err());
        assert!(state.get(&handle).is_ok());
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
