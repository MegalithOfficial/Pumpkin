//! Pre-migration Wasm guests borrow service handles. Validate those handles
//! before calling the current interface and release them on guest drop.
use crate::{
    RequireServer,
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
        operators,
        permission::PermissionLevel,
        player,
        uuid::Uuid,
        world::{self, World},
    };
    use crate::runtime::{new_engine, setup_linker};
    use crate::server::Server;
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

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn legacy_player_projections_release_views_and_consume_visibility_targets()
    -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::player::Player;
        use pumpkin_data::dimension::Dimension;
        use pumpkin_plugin_host::players;
        use pumpkin_util::{GameMode, math::vector3::Vector3};

        let (dir, server) = test_server().await?;
        let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
        let spawn = |name| {
            server.spawn_simulated_player(
                &world,
                name,
                Vector3::new(0., 64., 0.),
                GameMode::Survival,
            )
        };
        let viewer = spawn("Viewer").await.map_err(wasmtime::Error::msg)?;
        let target = spawn("Target").await.map_err(wasmtime::Error::msg)?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/player_projection.wat"),
        )?;
        let mut state = PluginHostState::new();
        // The two players fill the table. Projecting either must not allocate a handle.
        state.resource_table.set_max_capacity(2);
        let owner = state.add::<Player>(viewer.player().clone())?;
        let mut store = Store::new(&engine, state);
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let run = guest
            .get_typed_func::<(Resource<Player>, Resource<Player>), (f32,)>(&mut store, "run")?;
        for _ in 0..2 {
            let other = store.data_mut().add::<Player>(target.player().clone())?;
            let (health,) = run
                .call_async(&mut store, (Resource::new_borrow(owner.rep()), other))
                .await?;
            assert_eq!(health.to_bits(), 7.5f32.to_bits());
            let player = store.data().get(&owner)?;
            assert!(!players::can_see(player, target.player()));
            players::show(player, target.player());
        }
        store.data_mut().drop(owner)?;
        assert!(store.data().resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn chunk_views_share_changes_without_pinning_data() -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::{
            common::BlockPos,
            world::{Chunk, HostChunk},
        };
        let (dir, server) = test_server().await?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(&engine, include_str!("../../tests/fixtures/chunk.wat"))?;
        let mut store = Store::new(&engine, PluginHostState::new());
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let run = guest.get_typed_func::<(Resource<Chunk>,), (i64,)>(&mut store, "run")?;
        let world = server
            .worlds
            .load()
            .first()
            .cloned()
            .ok_or_else(|| wasmtime::Error::msg("missing test world"))?;
        let data = Arc::new(pumpkin_world::chunk::ChunkData::empty(-3, 1));
        let view = || pumpkin_plugin_host::world::Chunk(world.clone(), Arc::downgrade(&data));
        let handle = store.data_mut().add::<Chunk>(view())?;
        assert_eq!(run.call_async(&mut store, (handle,)).await?, (42,));
        let state = store.data_mut();
        assert!(state.resource_table.is_empty());
        let handle = state.add::<Chunk>(view())?;
        let borrow = || Resource::new_borrow(handle.rep());
        for (x, y, z) in [
            (-1, 0, 0),
            (16, 0, 0),
            (0, i32::MAX, 0),
            (0, i32::MIN, 0),
            (0, 0, 16),
        ] {
            let pos = BlockPos { x, y, z };
            HostChunk::set_block_state(
                state,
                borrow(),
                pos,
                pumpkin_data::Block::STONE.default_state.id.as_u16(),
            )?;
            assert_eq!(HostChunk::sky_light(state, borrow(), pos)?, 0);
            assert_eq!(
                HostChunk::block_state_id(state, borrow(), pos)?,
                pumpkin_data::BlockStateId::AIR.as_u16()
            );
        }
        assert!(
            HostChunk::block_state_id(
                state,
                borrow(),
                BlockPos {
                    x: 15,
                    y: -64,
                    z: 0
                }
            )
            .is_ok()
        );
        drop(data);
        assert!(!HostChunk::is_loaded(state, borrow())?);
        assert!(HostChunk::x(state, borrow()).is_err());
        HostChunk::drop(state, handle)?;
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn failed_gametest_spawn_releases_owned_dimension() -> wasmtime::Result<()> {
        let (dir, server) = test_server().await?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/legacy_gametest.wat"),
        )?;
        let mut store = Store::new(&engine, PluginHostState::new());
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let run = guest.get_typed_func::<(Resource<World>,), (bool,)>(&mut store, "run")?;
        let world = server.get_world_from_dimension(&pumpkin_data::dimension::Dimension::OVERWORLD);
        let handle = store.data_mut().add::<World>(world)?;
        assert_eq!(run.call_async(&mut store, (handle,)).await?, (true,));
        assert!(store.data().resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn world_border_views_outlive_the_world_handle() -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::world::{HostWorld, HostWorldBorder, WorldBorder};

        let (dir, server) = test_server().await?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/world_border.wat"),
        )?;
        let mut store = Store::new(&engine, PluginHostState::new());
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let run = guest
            .get_typed_func::<(Resource<World>,), (Resource<WorldBorder>,)>(&mut store, "run")?;
        let world = server
            .worlds
            .load()
            .first()
            .cloned()
            .ok_or_else(|| wasmtime::Error::msg("missing test world"))?;
        let handle = store.data_mut().add::<World>(world)?;
        let rep = handle.rep();
        assert!(HostWorld::drop(store.data_mut(), Resource::new_borrow(rep)).is_err());
        let (border,) = run.call_async(&mut store, (handle,)).await?;
        let state = store.data_mut();
        assert!(HostWorld::drop(state, Resource::new_own(rep)).is_err());
        let view = || Resource::new_borrow(border.rep());
        for diameter in [0.000_001, f64::NAN, f64::MAX] {
            assert!(state.resize(view(), diameter, None)?.is_err());
        }
        assert!(state.resize(view(), 12.0, Some(u64::MAX))?.is_err());
        assert!(state.move_center(view(), f64::INFINITY, 0.0)?.is_err());
        state
            .move_center(view(), 10.0, -5.0)?
            .map_err(wasmtime::Error::msg)?;
        // The legacy setter selected a diameter of 42, unchanged by failed resizes.
        assert!(state.contains(view(), -11.0, -5.0)?);
        assert!(!state.contains(view(), 31.0, -5.0)?);
        state
            .resize(view(), 12.0, Some(500))?
            .map_err(wasmtime::Error::msg)?;
        assert!(!state.contains(view(), -11.0, -5.0)?);
        HostWorldBorder::drop(state, border)?;
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn legacy_block_entity_guest_borrows_live_views_and_rejects_missing_containers()
    -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::block_entity::{
            BarrelBlockEntity, CampfireBlockEntity, ContainerBlockEntity,
        };
        use pumpkin_core::block::entities::{barrel, campfire};
        use pumpkin_inventory::Inventory;
        use pumpkin_util::math::position::BlockPos;

        let dir = tempfile::tempdir()?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/block_entity.wat"),
        )?;
        let mut store = Store::new(&engine, PluginHostState::new());
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let viewers = guest
            .get_typed_func::<(Resource<BarrelBlockEntity>,), (u32,)>(&mut store, "viewers")?;
        let container = guest
            .get_typed_func::<(Resource<CampfireBlockEntity>,), (Resource<ContainerBlockEntity>,)>(
                &mut store,
                "container",
            )?;
        let pos = BlockPos::new(0, 64, 0);
        let barrel = Arc::new(barrel::BarrelBlockEntity::new(pos));
        let handle = store.data_mut().add::<BarrelBlockEntity>(barrel.clone())?;
        barrel.on_open();
        for expected in [1, 0] {
            let (count,) = viewers
                .call_async(&mut store, (Resource::new_borrow(handle.rep()),))
                .await?;
            assert_eq!(count, expected);
            if expected == 1 {
                barrel.on_close();
            }
        }
        store.data_mut().drop(handle)?;
        let fire = store
            .data_mut()
            .add::<CampfireBlockEntity>(Arc::new(campfire::CampfireBlockEntity::new(pos)))?;
        let Err(error) = container
            .call_async(&mut store, (Resource::new_borrow(fire.rep()),))
            .await
        else {
            wasmtime::bail!("campfire exposed a container");
        };
        assert!(format!("{error:#}").contains("Block entity inventory not available"));
        store.data_mut().drop(fire)?;
        assert!(store.data().resource_table.is_empty());
        Ok(())
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn rejected_command_releases_the_transferred_player() -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::player::Player;
        use pumpkin_data::dimension::Dimension;
        use pumpkin_util::{GameMode, math::vector3::Vector3};

        let (dir, server) = test_server().await?;
        let (_other_dir, other) = test_server().await?;
        let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
        let player = server
            .spawn_simulated_player(
                &world,
                "Sender",
                Vector3::new(0., 64., 0.),
                GameMode::Survival,
            )
            .await
            .map_err(wasmtime::Error::msg)?;
        let engine = new_engine(dir.path()).map_err(wasmtime::Error::new)?;
        let component = Component::new(
            &engine,
            include_str!("../../tests/fixtures/command_sender.wat"),
        )?;
        let mut state = PluginHostState::new();
        state.server = Some(server);
        let foreign = state.add::<Server>(other)?;
        let sender = state.add::<Player>(player.player().clone())?;
        let mut store = Store::new(&engine, state);
        let guest = setup_linker(&engine)?
            .instantiate_async(&mut store, &component)
            .await?;
        let run =
            guest.get_typed_func::<(Resource<Server>, Resource<Player>), ()>(&mut store, "run")?;
        let Err(err) = run
            .call_async(&mut store, (Resource::new_borrow(foreign.rep()), sender))
            .await
        else {
            wasmtime::bail!("command accepted a foreign server");
        };
        assert!(format!("{err:#}").contains("different server"));
        store.data_mut().drop(foreign)?;
        assert!(store.data().resource_table.is_empty());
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
        let mut loaded = world::Host::loaded(&mut state)?;
        let world = loaded
            .pop()
            .ok_or_else(|| wasmtime::Error::msg("missing test world"))?;
        for other in loaded {
            state.drop(other)?;
        }
        let borrow = || Resource::new_borrow(world.rep());
        assert!(player::Host::in_world(&mut state, borrow())?.is_empty());
        assert_eq!(
            crate::pumpkin::plugin::world::HostWorld::player_count(&mut state, borrow())?,
            0
        );
        let players_world = state.add::<World>(state.get(&world)?.clone())?;
        let mut store = Store::new(&engine, state);
        let guest = linker.instantiate_async(&mut store, &component).await?;
        let probe = guest
            .get_typed_func::<(Resource<Server>, Resource<World>, Resource<World>), (bool,)>(
                &mut store, "probe",
            )?;
        let (enabled,) = probe
            .call_async(
                &mut store,
                (Resource::new_borrow(handle.rep()), world, players_world),
            )
            .await?;
        assert!(enabled);
        store.data_mut().drop(handle)?;
        assert!(store.data().resource_table.is_empty());
        Ok(())
    }
}
