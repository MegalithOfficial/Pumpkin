//! Synthetic adjacent contracts on the real event dispatcher and generated host accessors.
use pumpkin_core::{
    plugin::{
        BoxFuture, DynEventHandler, EventPriority, Payload, PluginManager, QueuedEvent,
        entity::entity_air_change::EntityAirChangeEvent,
    },
    server::Server,
};
use pumpkin_wasm_host::{
    pumpkin::plugin::event::{EntityAirChangeEvent as View, Event, HostEvent},
    state::PluginHostState,
};
use std::sync::Arc;
use wasmtime::{
    Engine, Store, Trap,
    component::{Component, InstancePre, Linker, Resource},
};

include!("fixtures/air_change.rs");

struct Slot {
    state: PluginHostState,
    event: Resource<Event>,
}

impl Slot {
    fn write(&mut self, update: impl FnOnce(&mut View)) -> wasmtime::Result<(bool,)> {
        let event = || Resource::new_borrow(self.event.rep());
        let Ok(mut view) = self.state.get_entity_air_change(event())? else {
            wasmtime::bail!("unexpected event type")
        };
        update(&mut view);
        Ok((self.state.set_entity_air_change(event(), view)?.is_ok(),))
    }
}

struct Guest {
    instance: InstancePre<Slot>,
    blocking: bool,
    trap: bool,
}

impl Guest {
    fn run(&self, event: QueuedEvent) -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let event = state.add::<Event>(Some(event))?;
        let Ok(view) = state.get_entity_air_change(Resource::new_borrow(event.rep()))? else {
            wasmtime::bail!("unexpected event type")
        };
        let mut store = Store::new(self.instance.engine(), Slot { state, event });
        let guest = self.instance.instantiate(&mut store)?;
        let handle = guest.get_typed_func::<(i32, bool, bool), (bool,)>(&mut store, "handle")?;
        let result = handle.call(&mut store, (view.amount, view.cancelled, self.trap));
        let Slot { mut state, event } = store.into_data();
        state.drop(event)?;
        assert!(state.resource_table.is_empty());
        if self.trap {
            assert!(matches!(
                result
                    .as_ref()
                    .err()
                    .and_then(wasmtime::Error::downcast_ref::<Trap>),
                Some(Trap::UnreachableCodeReached)
            ));
        } else {
            assert_eq!(result?.0, self.blocking);
        }
        Ok(())
    }
}

impl DynEventHandler for Guest {
    fn handle_dyn<'a>(&'a self, _: &'a Arc<Server>, event: QueuedEvent) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let result = self.run(event);
            assert!(result.is_ok(), "invoke versioned guest: {result:?}");
        })
    }
    fn is_blocking(&self) -> bool {
        self.blocking
    }
    fn get_priority(&self) -> &EventPriority {
        &EventPriority::Normal
    }
}

fn component(
    engine: &Engine,
    version: &str,
    extra: &str,
    params: &str,
    body: &str,
) -> wasmtime::Result<Component> {
    let wat = format!(
        r#"(component
        (import "pumpkin:plugin/event@{version}" (instance $event
            (export "set" (func (param "amount" s32) (param "cancelled" bool) {extra} (result bool)))))
        (core func $set (canon lower (func $event "set")))
        (core module $handler
            (import "" "set" (func $set (param i32 i32 {params}) (result i32)))
            (func (export "handle") (param i32 i32 i32) (result i32)
                local.get 2 if unreachable end
                {body} call $set))
        (core instance $guest (instantiate $handler (with "" (instance (export "set" (func $set))))))
        (func (export "handle") (param "amount" s32) (param "cancelled" bool) (param "trap" bool) (result bool)
            (canon lift (core func $guest "handle"))))"#
    );
    Component::new(engine, wat)
}

include!("fixtures/server.rs");

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn datapack_queries_use_the_active_server_without_handles() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::datapack::Host;

    let mut state = PluginHostState::new();
    let Err(error) = state.list_enabled_packs() else {
        wasmtime::bail!("datapack call succeeded before the server was installed");
    };
    assert_eq!(error.to_string(), "Server not available");

    let (_dir, server) = test_server().await?;
    state.server = Some(server);
    let packs = state.list_enabled_packs()?;
    assert!(
        packs
            .iter()
            .any(|pack| pack.id == "vanilla" && pack.is_enabled)
    );
    assert!(state.is_enabled("vanilla".into())?);
    assert!(state.get_pack("unknown-pack".into())?.is_none());
    assert!(PluginHostState::new().is_enabled("vanilla".into()).is_err());
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn interaction_retargets_only_live_entities() -> wasmtime::Result<()> {
    use pumpkin_core::plugin::player::player_interact_entity_event::PlayerInteractEntityEvent;
    use pumpkin_data::dimension::Dimension;
    use pumpkin_protocol::java::server::play::ActionType;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::events::ToFromWasmEvent;

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let spawn = |name| {
        server.spawn_simulated_player(&world, name, Vector3::new(0., 64., 0.), GameMode::Survival)
    };
    let player = spawn("Viewer").await.map_err(wasmtime::Error::msg)?;
    let target = spawn("Target").await.map_err(wasmtime::Error::msg)?;
    let hit = Some(Vector3::new(0., 1., 0.));
    let mut event = PlayerInteractEntityEvent::new(
        player.player(),
        player.player().clone(),
        ActionType::InteractAt,
        hit,
        false,
    );
    let mut state = PluginHostState::new();
    let mut data = event.to_wasm_event(&mut state)?;
    let nether = server.get_world_from_dimension(&Dimension::THE_NETHER);
    let other = server
        .spawn_simulated_player(
            &nether,
            "Other",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    state.take(data.player)?;
    data.player = state.add(other.player().clone())?;
    data.entity_id = other.entity_id();
    event.apply_wasm_event(data, &mut state)?;
    assert!(state.resource_table.is_empty());
    assert_eq!(event.target.get_entity().entity_id, player.entity_id());
    other.disconnect().await.map_err(wasmtime::Error::msg)?;

    let mut data = event.to_wasm_event(&mut state)?;
    data.entity_id = target.entity_id();
    event.apply_wasm_event(data, &mut state)?;
    assert_eq!(event.target.get_entity().entity_id, target.entity_id());

    let mut data = event.to_wasm_event(&mut state)?;
    data.entity_id = -1;
    data.cancelled = true;
    data.sneaking = true;
    event.apply_wasm_event(data, &mut state)?;
    assert_eq!(event.target.get_entity().entity_id, target.entity_id());
    assert_eq!(event.target_position, hit);
    assert!(event.cancelled && event.sneaking);
    let mut data = event.to_wasm_event(&mut state)?;
    data.entity_id = -1;
    assert!(PlayerInteractEntityEvent::from_wasm_event(data, &mut state).is_err());
    assert!(state.resource_table.is_empty());
    target.disconnect().await.map_err(wasmtime::Error::msg)?;
    player.disconnect().await.map_err(wasmtime::Error::msg)?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn interact_at_dispatch_rechecks_the_redirected_target() -> wasmtime::Result<()> {
    use pumpkin_core::entity::EntityBase;
    use pumpkin_core::plugin::player::player_interact_entity_event::PlayerInteractEntityEvent;
    use pumpkin_core::{
        net::{
            PacketRateLimiter, PlayerConfig,
            java::{JavaClient, pending::PendingConnection},
        },
        plugin::{EventRwHandler, player::player_interact_at_entity::PlayerInteractAtEntityEvent},
    };
    use pumpkin_data::dimension::Dimension;
    use pumpkin_protocol::java::server::play::ActionType;
    use pumpkin_protocol::{codec::var_int::VarInt, java::server::play::SInteract};
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use std::sync::atomic::{AtomicI32, Ordering};

    struct Redirect(Arc<pumpkin_core::entity::player::Player>, AtomicI32);
    impl EventRwHandler<PlayerInteractEntityEvent> for Redirect {
        fn handle<'a>(
            &'a self,
            _: &'a Arc<Server>,
            event: &'a mut PlayerInteractEntityEvent,
        ) -> BoxFuture<'a, ()> {
            Box::pin(async move {
                event.target = self.0.clone();
            })
        }
    }
    impl EventRwHandler<PlayerInteractAtEntityEvent> for Redirect {
        fn handle<'a>(
            &'a self,
            _: &'a Arc<Server>,
            event: &'a mut PlayerInteractAtEntityEvent,
        ) -> BoxFuture<'a, ()> {
            Box::pin(async move {
                self.1.store(event.entity_id, Ordering::Relaxed);
                event.cancelled = true;
            })
        }
    }

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let spawn = |name| {
        server.spawn_simulated_player(&world, name, Vector3::new(0., 64., 0.), GameMode::Survival)
    };
    let player = spawn("Viewer").await.map_err(wasmtime::Error::msg)?;
    let target = spawn("Target").await.map_err(wasmtime::Error::msg)?;
    let hit = Some(Vector3::new(0., 1., 0.));
    let redirect = Arc::new(Redirect(target.player().clone(), AtomicI32::new(-1)));
    server
        .plugin_manager
        .register_blocking::<PlayerInteractEntityEvent, _>(
            redirect.clone(),
            EventPriority::Normal,
            None,
        );
    server
        .plugin_manager
        .register_blocking::<PlayerInteractAtEntityEvent, _>(
            redirect.clone(),
            EventPriority::Normal,
            None,
        );
    let pending = PendingConnection::from_transport(
        Box::new(tokio::io::empty()),
        Box::new(tokio::io::sink()),
        "127.0.0.1:25565".parse()?,
        0,
        PacketRateLimiter::new(false, 0., 0.),
        Arc::downgrade(&server),
    );
    let client = JavaClient::from_pending(
        pending,
        player.player().gameprofile.clone(),
        PlayerConfig::default(),
    );
    let packet = SInteract {
        entity_id: VarInt(player.entity_id()),
        r#type: VarInt(ActionType::InteractAt as i32),
        target_position: hit,
        hand: Some(VarInt(0)),
        sneaking: false,
    };
    client.handle_interact(player.player(), &packet, &server);
    assert_eq!(redirect.1.swap(-1, Ordering::Relaxed), target.entity_id());
    target
        .player()
        .get_entity()
        .set_pos(Vector3::new(50., 64., 0.));
    client.handle_interact(player.player(), &packet, &server);
    assert_eq!(redirect.1.load(Ordering::Relaxed), -1);
    target.disconnect().await.map_err(wasmtime::Error::msg)?;
    player.disconnect().await.map_err(wasmtime::Error::msg)?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn old_and_new_handlers_share_event_without_erasing_hidden_fields() -> wasmtime::Result<()> {
    let (_dir, server) = test_server().await?;
    let engine = Engine::default();
    let mut linker = Linker::<Slot>::new(&engine);
    linker.instance("pumpkin:plugin/event@0.2.0")?.func_wrap(
        "set",
        move |mut store, (amount, cancelled): (i32, bool)| {
            store
                .data_mut()
                .write(|view| apply_previous(view, amount, cancelled))
        },
    )?;
    linker.instance("pumpkin:plugin/event@0.3.0")?.func_wrap(
        "set",
        move |mut store, (amount, cancelled, id): (i32, bool, i32)| {
            store
                .data_mut()
                .write(|view| apply_current(view, amount, cancelled, id))
        },
    )?;
    let old = linker.instantiate_pre(&component(
        &engine,
        "0.2.0",
        "",
        "",
        "local.get 0 i32.const 2 i32.mul i32.const 1",
    )?)?;
    let new = linker.instantiate_pre(&component(
        &engine,
        "0.3.0",
        r#"(param "entity-id" s32)"#,
        "i32",
        "local.get 0 i32.const 1 i32.add local.get 1 i32.const 42",
    )?)?;
    for (first, second, expected) in [(&old, &new, 11), (&new, &old, 12)] {
        let manager = PluginManager::new(Vec::new());
        for (instance, blocking, trap) in [
            (first, true, false),
            (&old, true, true),
            (second, true, false),
            (&old, false, false),
            (&new, false, false),
        ] {
            let handler: Arc<dyn DynEventHandler> = Arc::new(Guest {
                instance: instance.clone(),
                blocking,
                trap,
            });
            manager.register_dyn(EntityAirChangeEvent::get_name_static(), &handler);
        }
        let result = manager.fire(&server, EntityAirChangeEvent::new(7, 5)).await;
        assert_eq!(result.amount, expected);
        assert_eq!(result.entity_id, 42);
        assert!(result.cancelled);
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn whitelist_uses_shared_uuid_without_retaining_a_manager() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::{uuid::Uuid, whitelist::Host};
    let mut state = PluginHostState::new();
    assert!(state.list_entries().is_err());
    let (_dir, server) = test_server().await?;
    let id = Uuid { high: 17, low: 31 };
    server
        .data
        .whitelist_config
        .write()
        .map_err(|_| wasmtime::Error::msg("whitelist lock poisoned"))?
        .whitelist
        .push(pumpkin_config::whitelist::WhitelistEntry::new(
            uuid::Uuid::from_u64_pair(id.high, id.low),
            "Alex".into(),
        ));
    state.server = Some(server);
    assert!(state.is_whitelisted(id)?);
    assert!(!state.is_whitelisted(Uuid { high: 31, low: 17 })?);
    let entries = state.list_entries()?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "Alex");
    assert_eq!((entries[0].uuid.high, entries[0].uuid.low), (17, 31));
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn advancement_display_transfers_two_independent_text_handles() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::advancement::Host;
    let mut state = PluginHostState::new();
    assert!(Host::get(&mut state, "other:story/mine_stone".into())?.is_none());
    assert!(state.resource_table.is_empty());
    for id in ["story/mine_stone", "minecraft:story/mine_stone"] {
        let Some(info) = Host::get(&mut state, id.into())? else {
            wasmtime::bail!("missing advancement {id}");
        };
        let Some(display) = info.display else {
            wasmtime::bail!("missing display for {id}");
        };
        state.drop(display.title)?;
        state.drop(display.description)?;
        assert!(state.resource_table.is_empty());
    }
    Ok(())
}

#[test]
fn failed_link_conversion_consumes_all_owned_labels() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::{
        player::{ServerLink, ServerLinkLabel},
        server_control::Host,
    };
    let mut state = PluginHostState::new();
    let link = |text| ServerLink {
        label: ServerLinkLabel::Custom(text),
        url: "https://example.org".into(),
    };
    let first = state.add(pumpkin_util::text::TextComponent::text("one"))?;
    let last = state.add(pumpkin_util::text::TextComponent::text("three"))?;
    let links = vec![link(first), link(Resource::new_own(u32::MAX)), link(last)];
    assert!(Host::broadcast_links(&mut state, links).is_err());
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn boss_bar_viewers_belong_to_one_player_session() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::boss_bar::BossBar;
    use pumpkin_util::{GameMode, math::vector3::Vector3, text::TextComponent};
    use pumpkin_wasm_host::pumpkin::plugin::boss_bar::{
        BossBarColor, BossBarDivision, HostBossBar,
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let connect = || {
        server.spawn_simulated_player_with_persistence(
            &world,
            "BarViewer",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
            true,
        )
    };
    let mut state = PluginHostState::new();
    state.server = Some(server.clone());
    let title = state.add(TextComponent::text("Progress"))?;
    let handle = HostBossBar::new(
        &mut state,
        title,
        BossBarColor::Blue,
        BossBarDivision::NoDivision,
    )?;
    let bar = BossBar(state.get(&handle)?.clone());
    let first = connect().await.map_err(wasmtime::Error::msg)?;
    tokio::task::block_in_place(|| bar.show_to(first.player()));
    assert_eq!(bar.get_players().await.len(), 1);
    first.disconnect().await.map_err(wasmtime::Error::msg)?;
    let next = connect().await.map_err(wasmtime::Error::msg)?;
    assert_eq!(first.player().gameprofile.id, next.player().gameprofile.id);
    assert!(bar.get_players().await.is_empty());
    tokio::task::block_in_place(|| {
        bar.show_to(next.player());
        bar.show_to(next.player());
        bar.hide_from(first.player());
    });
    let viewers = bar.get_players().await;
    assert_eq!(viewers.len(), 1);
    assert!(Arc::ptr_eq(&viewers[0], next.player()));
    let weak = Arc::downgrade(&bar.0);
    drop(bar);
    HostBossBar::drop(&mut state, handle)?;
    assert!(weak.upgrade().is_none());
    assert!(state.resource_table.is_empty());
    next.disconnect().await.map_err(wasmtime::Error::msg)?;
    Ok(())
}

#[test]
fn translation_failure_releases_all_transferred_components() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::text::HostTextComponent;

    let mut state = PluginHostState::new();
    let first = state.text("first".into())?;
    let last = state.text("last".into())?;
    let args = vec![first, Resource::new_own(u32::MAX), last];
    assert!(state.translate("chat.type.text".into(), args).is_err());
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn text_styles_and_children_survive_owned_transfers() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::text::HostTextComponent;

    let mut state = PluginHostState::new();
    assert!(HostTextComponent::from_json(&mut state, "{".into())?.is_err());
    let title = state.text("Boss".into())?;
    let borrow = || Resource::new_borrow(title.rep());
    state.font(borrow(), "example:hud".into())?;
    let suffix = state.text("!".into())?;
    state.add_child(borrow(), suffix)?;
    assert_eq!(state.get_text(borrow())?, "Boss!");
    let name = state.text("Dragon".into())?;
    state.hover_show_entity(
        borrow(),
        "minecraft:ender_dragon".into(),
        uuid::Uuid::nil().to_string(),
        Some(name),
    )?;
    let json = state.to_json(borrow())?;
    assert!(json.contains("example:hud") && json.contains("Dragon"));
    HostTextComponent::drop(&mut state, title)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn text_json_reports_table_exhaustion_to_the_guest() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::text::HostTextComponent;

    let mut state = PluginHostState::new();
    state.resource_table.set_max_capacity(0);
    assert!(HostTextComponent::from_json(&mut state, r#"{"text":"valid"}"#.into())?.is_err());
    assert!(state.text("plain".into()).is_err());
    Ok(())
}

#[tokio::test]
async fn display_views_share_an_entity_but_own_their_handles() -> wasmtime::Result<()> {
    use pumpkin_core::entity::{Entity, decoration::display::ItemDisplayEntity};
    use pumpkin_data::{dimension::Dimension, entity::EntityType};
    use pumpkin_util::math::vector3::Vector3;
    use pumpkin_wasm_host::pumpkin::plugin::{
        display::{HostBlockDisplayEntity, HostDisplayEntity, HostItemDisplayEntity},
        world::{Entity as GuestEntity, HostEntity},
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let entity = ItemDisplayEntity::new(Entity::new(
        world,
        Vector3::new(0., 64., 0.),
        &EntityType::ITEM_DISPLAY,
    ));
    let mut state = PluginHostState::new();
    let original = state.add::<GuestEntity>(entity.clone())?;
    let borrow = || Resource::new_borrow(original.rep());
    assert!(HostBlockDisplayEntity::from_entity(&mut state, borrow())?.is_none());
    let Some(view) = HostItemDisplayEntity::from_entity(&mut state, borrow())? else {
        wasmtime::bail!("missing item display view");
    };
    let base = HostItemDisplayEntity::get_display(&mut state, Resource::new_borrow(view.rep()))?;
    HostEntity::drop(&mut state, original)?;
    HostItemDisplayEntity::drop(&mut state, view)?;
    HostDisplayEntity::set_interpolation_start(&mut state, Resource::new_borrow(base.rep()), 5)?;
    assert_eq!(entity.display.get_interpolation_start_delta_ticks(), 5);
    let recovered = HostDisplayEntity::get_entity(&mut state, Resource::new_borrow(base.rep()))?;
    let expected: Arc<dyn pumpkin_core::entity::EntityBase> = entity;
    assert!(Arc::ptr_eq(state.get(&recovered)?, &expected));
    HostEntity::drop(&mut state, recovered)?;
    HostDisplayEntity::drop(&mut state, base)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test]
async fn invalid_display_block_ids_do_not_wrap() -> wasmtime::Result<()> {
    use pumpkin_core::entity::{Entity, decoration::display::BlockDisplayEntity};
    use pumpkin_data::{dimension::Dimension, entity::EntityType};
    use pumpkin_util::math::vector3::Vector3;
    use pumpkin_wasm_host::pumpkin::plugin::{
        display::HostBlockDisplayEntity,
        world::{Entity as GuestEntity, HostEntity},
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let entity = BlockDisplayEntity::new(Entity::new(
        world,
        Vector3::new(0., 64., 0.),
        &EntityType::BLOCK_DISPLAY,
    ));
    let mut state = PluginHostState::new();
    let original = state.add::<GuestEntity>(entity.clone())?;
    let Some(view) =
        HostBlockDisplayEntity::from_entity(&mut state, Resource::new_borrow(original.rep()))?
    else {
        wasmtime::bail!("missing block display view");
    };
    HostEntity::drop(&mut state, original)?;
    for invalid in [-1, i32::from(u16::MAX) + 1] {
        entity.set_block_state(invalid);
        assert!(
            HostBlockDisplayEntity::get_block_state_id(
                &mut state,
                Resource::new_borrow(view.rep())
            )
            .is_err()
        );
    }
    HostBlockDisplayEntity::drop(&mut state, view)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn inventory_snapshot_rolls_back_across_empty_slots() -> wasmtime::Result<()> {
    use pumpkin_core::plugin::api::gui::PluginInventory;
    use pumpkin_data::{item::Item, item_stack::ItemStack};
    use pumpkin_inventory::Inventory as _;
    use pumpkin_wasm_host::{
        pumpkin::plugin::inventory::{HostInventory, Inventory},
        state::InventoryProvider,
    };

    let mut state = PluginHostState::new();
    state.resource_table.set_max_capacity(2);
    let slots = Arc::new(PluginInventory::new(3));
    for slot in [0, 2] {
        slots.set_stack(slot, ItemStack::new(1, &Item::STONE));
    }
    let handle = state.add::<Inventory>(InventoryProvider::Generic(slots))?;
    assert!(
        HostInventory::get_storage_contents(&mut state, Resource::new_borrow(handle.rep()))
            .is_err()
    );
    HostInventory::drop(&mut state, handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_storage_excludes_equipment_and_cursor() -> wasmtime::Result<()> {
    use pumpkin_data::{dimension::Dimension, item::Item, item_stack::ItemStack};
    use pumpkin_plugin_host::inventory::PlayerInventory;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{player::Player, players::Host as _};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let player = server
        .spawn_simulated_player(
            &world,
            "Storage",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    let handle = state.add::<Player>(player.player().clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    let storage = state.storage(borrow())?;
    let chest = state.ender_chest(borrow())?;
    state.drop(handle)?;
    let inv = PlayerInventory(state.take(storage)?);
    let chest = pumpkin_plugin_host::inventory::Inventory(state.take(chest)?);
    assert!(state.resource_table.is_empty());
    let stone = || {
        Some(Arc::new(tokio::sync::Mutex::new(ItemStack::new(
            1,
            &Item::STONE,
        ))))
    };
    chest.set_item(0, stone()).await;
    inv.set_selected_slot(3);
    inv.set_selected_slot(9);
    inv.set_main_hand(stone()).await;
    assert_eq!(inv.as_inventory().first_by_id("stone"), Some(3));
    inv.set_helmet(stone()).await;
    inv.set_armor_contents(vec![stone(), None, stone()]).await;
    inv.set_off_hand(stone()).await;
    inv.set_cursor_item(stone()).await;
    inv.clear_main();
    assert!(inv.get_main_hand().is_none());
    assert!(inv.get_boots().is_some() && inv.get_chestplate().is_some());
    assert!(inv.get_leggings().is_none() && inv.get_helmet().is_none());
    assert!(inv.get_off_hand().is_some());
    inv.clear_all().await;
    assert!(inv.get_armor_contents().iter().all(Option::is_none));
    assert!(inv.get_off_hand().is_none() && inv.get_cursor_item().is_some());
    assert!(chest.get_item(0).is_some());
    chest.clear();
    assert!(chest.is_empty());
    Ok(())
}

#[tokio::test]
async fn scoreboard_transfers_clean_up_failed_arguments_and_results() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_wasm_host::{
        pumpkin::plugin::{
            common::NamedColor,
            scoreboard::{
                CollisionRule, HostScoreboard, NametagVisibility, NumberFormat, RenderType,
                Scoreboard, TeamSettings,
            },
            text::HostTextComponent,
        },
        state::ScoreboardProvider,
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let mut state = PluginHostState::new();
    let board = state.add::<Scoreboard>(ScoreboardProvider::World(world))?;
    let borrow = || Resource::new_borrow(board.rep());
    let fixed = state.text("fixed".into())?;
    assert!(
        HostScoreboard::add_objective(
            &mut state,
            borrow(),
            "score".into(),
            Resource::new_own(u32::MAX),
            RenderType::Integer,
            Some(NumberFormat::Fixed(fixed))
        )
        .is_err()
    );
    assert_eq!(state.resource_table.len(), 1);

    let settings = |state: &mut PluginHostState, prefix| -> wasmtime::Result<_> {
        Ok(TeamSettings {
            display_name: state.text("Team".into())?,
            friendly_fire: false,
            see_friendly_invisibles: true,
            nametag_visibility: NametagVisibility::Always,
            collision_rule: CollisionRule::Never,
            color: NamedColor::Red,
            prefix,
            suffix: state.text("!".into())?,
        })
    };
    let invalid = settings(&mut state, Resource::new_own(u32::MAX))?;
    assert!(HostScoreboard::create_team(&mut state, borrow(), "red".into(), invalid).is_err());
    assert_eq!(state.resource_table.len(), 1);
    let prefix = state.text("prefix".into())?;
    let valid = settings(&mut state, prefix)?;
    HostScoreboard::create_team(&mut state, borrow(), "red".into(), valid)?;
    assert_eq!(state.resource_table.len(), 1);
    // Retain one of the three free slots so only the final allocation fails.
    let retained = state.text("retained".into())?;
    state.resource_table.set_max_capacity(4);
    assert!(HostScoreboard::get_team(&mut state, borrow(), "red".into()).is_err());
    HostTextComponent::drop(&mut state, retained)?;
    HostScoreboard::drop(&mut state, board)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scoreboard_updates_preserve_criteria_and_membership() -> wasmtime::Result<()> {
    use pumpkin_core::world::scoreboard::{NoTarget, ScoreboardObjective};
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::scoreboard::{
        CollisionRule, NametagVisibility, NumberFormat, RenderType, Scoreboard, ScoreboardProvider,
        TeamSettings,
    };
    use pumpkin_util::text::{TextComponent, color::NamedColor};
    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let sb = Scoreboard(ScoreboardProvider::World(world.clone()));
    world
        .scoreboard
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .add_objective(
            &NoTarget,
            ScoreboardObjective::new(
                "vote",
                TextComponent::text("Vote"),
                pumpkin_protocol::java::client::play::RenderType::Integer,
                None,
                "trigger",
            ),
        );
    sb.update_score("alex".into(), "vote".into(), 7, None);
    sb.update_objective(
        "vote".into(),
        TextComponent::text("Votes"),
        RenderType::Integer,
        Some(NumberFormat::Blank),
    );
    assert_eq!(sb.get_score("alex", "vote"), Some(7));
    assert_eq!(
        world
            .scoreboard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get_objective("vote")
            .ok_or_else(|| wasmtime::Error::msg("missing vote objective"))?
            .criterion,
        "trigger"
    );
    let settings = TeamSettings {
        display_name: TextComponent::text("Red"),
        friendly_fire: true,
        see_friendly_invisibles: false,
        nametag_visibility: NametagVisibility::Always,
        collision_rule: CollisionRule::Never,
        color: NamedColor::Red,
        prefix: TextComponent::text(""),
        suffix: TextComponent::text(""),
    };
    sb.create_team("red".into(), settings)
        .map_err(wasmtime::Error::msg)?;
    sb.add_player_to_team("red", "alex".into());
    let mut updated = sb
        .get_team("red")
        .ok_or_else(|| wasmtime::Error::msg("missing red team"))?;
    updated.friendly_fire = false;
    sb.update_team("red".into(), updated);
    assert!(
        !sb.get_team("red")
            .ok_or_else(|| wasmtime::Error::msg("missing red team"))?
            .friendly_fire
    );
    assert_eq!(sb.get_team_players("red"), ["alex"]);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn private_scoreboard_reads_do_not_replace_the_active_board() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::scoreboard::{BedrockScoreboard, Scoreboard, ScoreboardProvider};
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let player = server
        .spawn_simulated_player(
            &world,
            "Private",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let java = Scoreboard(ScoreboardProvider::Player(player.player().clone()));
    let bedrock = BedrockScoreboard(player.player().clone());
    assert!(java.get_objectives().is_empty() && bedrock.get_objectives().is_empty());
    assert!(
        player
            .player()
            .custom_scoreboard
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_none()
    );
    bedrock
        .update_score("entry", "score", i32::MAX)
        .map_err(wasmtime::Error::msg)?;
    assert_eq!(
        bedrock
            .add_score("entry".into(), "score".into(), 1)
            .map_err(wasmtime::Error::msg)?,
        i32::MIN
    );
    assert_eq!(java.get_score("entry", "score"), None);
    assert_eq!(
        bedrock.get_score("entry".into(), "score".into()),
        Some(i32::MIN)
    );
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn command_player_arguments_roll_back_on_table_exhaustion() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::args::OwnedArg;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::command::{ConsumedArgs, HostConsumedArgs};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let player = server
        .spawn_simulated_player(
            &world,
            "Target",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    state.resource_table.set_max_capacity(2);
    let players = vec![player.player().clone(); 2];
    let args =
        state.add::<ConsumedArgs>([("targets".into(), OwnedArg::Players(players))].into())?;
    assert!(
        HostConsumedArgs::get_value(
            &mut state,
            Resource::new_borrow(args.rep()),
            "targets".into()
        )
        .is_err()
    );
    HostConsumedArgs::drop(&mut state, args)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn command_rejected_receiver_still_consumes_child() -> wasmtime::Result<()> {
    use pumpkin_wasm_host::pumpkin::plugin::command::{HostCommand, HostCommandNode};

    let mut state = PluginHostState::new();
    let node = HostCommandNode::literal(&mut state, "child".into())?;
    assert!(HostCommand::then(&mut state, Resource::new_borrow(u32::MAX), node).is_err());
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn block_entity_custom_data_follows_live_identity() -> wasmtime::Result<()> {
    use pumpkin_core::block::entities::command_block::CommandBlockEntity;
    use pumpkin_data::dimension::Dimension;
    use pumpkin_nbt::tag::NbtTag;
    use pumpkin_util::math::position::BlockPos;
    use pumpkin_wasm_host::pumpkin::plugin::block_entity::{BlockEntity, HostBlockEntity};

    let (_dir, server) = test_server().await?;
    let overworld = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let nether = server.get_world_from_dimension(&Dimension::THE_NETHER);
    assert!(!Arc::ptr_eq(&overworld, &nether));
    let pos = BlockPos::new(8, 64, 8);
    let new_entity = || Arc::new(CommandBlockEntity::new(pos, true, false));
    let target = new_entity();
    overworld
        .block_entities
        .entry(pos.chunk_position())
        .or_default()
        .insert(pos, new_entity());
    nether
        .block_entities
        .entry(pos.chunk_position())
        .or_default()
        .insert(pos, target.clone());
    overworld.set_block_entity_custom_data(&pos, "test", "key", NbtTag::Int(1));
    let mut state = PluginHostState::new();
    state.server = Some(server);
    let handle = state.add::<BlockEntity>(target)?;
    let borrow = || Resource::new_borrow(handle.rep());
    let write = |state: &mut PluginHostState| {
        HostBlockEntity::set_custom_data(
            state,
            borrow(),
            "test".into(),
            "key".into(),
            NbtTag::Int(2).into(),
        )
    };
    assert!(!HostBlockEntity::has_custom_data(
        &mut state,
        borrow(),
        "test".into(),
        "key".into()
    )?);
    write(&mut state)?;
    assert!(matches!(
        nether.get_block_entity_custom_data(&pos, "test", "key"),
        Some(NbtTag::Int(2))
    ));
    HostBlockEntity::remove_custom_data(&mut state, borrow(), "test".into(), "key".into())?;
    assert!(!nether.has_block_entity_custom_data(&pos, "test", "key"));
    nether
        .block_entities
        .entry(pos.chunk_position())
        .or_default()
        .insert(pos, new_entity());
    write(&mut state)?;
    assert!(!nether.has_block_entity_custom_data(&pos, "test", "key"));
    assert!(matches!(
        overworld.get_block_entity_custom_data(&pos, "test", "key"),
        Some(NbtTag::Int(1))
    ));
    HostBlockEntity::drop(&mut state, handle)?;
    Ok(())
}

#[test]
fn sign_writes_replace_filtered_text_without_parsing_commands() -> wasmtime::Result<()> {
    use pumpkin_core::block::entities::sign::SignBlockEntity as NativeSign;
    use pumpkin_util::math::position::BlockPos;
    use pumpkin_wasm_host::pumpkin::plugin::block_entity::{
        DyeColor, HostSignBlockEntity, SignBlockEntity, SignText,
    };

    let mut state = PluginHostState::new();
    let sign = Arc::new(NativeSign::empty(BlockPos::new(0, 64, 0)));
    let handle = state.add::<SignBlockEntity>(sign.clone())?;
    let line = r#"{"text":"link","click_event":{"action":"run_command","command":"/stop"}}"#;
    HostSignBlockEntity::set_front_text(
        &mut state,
        Resource::new_borrow(handle.rep()),
        SignText {
            messages: vec![line.into()],
            color: DyeColor::Blue,
            has_glowing_text: true,
        },
    )?;
    let front = &sign.front_text;
    assert!(!front.has_any_click_commands(false));
    assert_eq!(front.get_messages(false), front.get_messages(true));
    assert!(front.has_glowing_text());
    assert!(!sign.back_text.has_glowing_text());
    let read = HostSignBlockEntity::get_front_text(&mut state, Resource::new_borrow(handle.rep()))?;
    assert!(matches!(read.color, DyeColor::Blue));
    assert!(read.messages[0].contains("click_event"));
    HostSignBlockEntity::drop(&mut state, handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[test]
fn block_entity_views_share_state_and_drop_independently() -> wasmtime::Result<()> {
    use pumpkin_core::block::entities::shulker_box::ShulkerBoxBlockEntity;
    use pumpkin_inventory::Inventory;
    use pumpkin_util::math::position::BlockPos;
    use pumpkin_wasm_host::pumpkin::plugin::block_entity::{
        BlockEntityType, HostBlockEntity, HostContainerBlockEntity, HostShulkerBoxBlockEntity,
    };
    let pos = BlockPos::new(-2, 60, 8);
    let shulker = Arc::new(ShulkerBoxBlockEntity::new(pos));
    let mut state = PluginHostState::new();
    let Some(BlockEntityType::ShulkerBoxBlockEntity(handle)) =
        BlockEntityType::from_host(&mut state, shulker.clone())?
    else {
        wasmtime::bail!("world returned the wrong block entity type");
    };
    shulker.on_open();
    assert_eq!(
        HostShulkerBoxBlockEntity::viewer_count(&mut state, Resource::new_borrow(handle.rep()))?,
        1
    );
    shulker.on_close();
    let container =
        HostShulkerBoxBlockEntity::get_container(&mut state, Resource::new_borrow(handle.rep()))?;
    HostShulkerBoxBlockEntity::drop(&mut state, handle)?;
    let base = HostContainerBlockEntity::get_block_entity(
        &mut state,
        Resource::new_borrow(container.rep()),
    )?;
    HostContainerBlockEntity::drop(&mut state, container)?;
    assert_eq!(state.get(&base)?.get_position(), pos);
    HostBlockEntity::drop(&mut state, base)?;
    assert!(state.resource_table.is_empty());
    assert_eq!(Arc::strong_count(&shulker), 1);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ray_hits_release_earlier_entities_when_the_table_fills() -> wasmtime::Result<()> {
    use pumpkin_data::{dimension::Dimension, item::Item, item_stack::ItemStack};
    use pumpkin_plugin_host::world_spawns;
    use pumpkin_util::math::vector3::Vector3;
    use pumpkin_wasm_host::pumpkin::plugin::world::{HostWorld, World};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    tokio::task::block_in_place(|| {
        let stack = Arc::new(tokio::sync::Mutex::new(ItemStack::new(1, &Item::STONE)));
        for y in [195., 200.] {
            let pos = Vector3::new(0.5, y, 0.5);
            assert!(world_spawns::drop_item(&world, pos, &stack, false).is_some());
        }
    });
    let mut state = PluginHostState::new();
    state.resource_table.set_max_capacity(2);
    let handle = state.add::<World>(world)?;
    let trace = |state: &mut PluginHostState| {
        HostWorld::trace_entities(
            state,
            Resource::new_borrow(handle.rep()),
            (0.5, 210., 0.5),
            (0.5, 185., 0.5),
        )
    };
    assert!(trace(&mut state).is_err());
    state.resource_table.set_max_capacity(3);
    let hits = trace(&mut state)?;
    assert_eq!(hits.len(), 2);
    for hit in hits {
        state.drop(hit.entity)?;
    }
    HostWorld::drop(&mut state, handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_overrides_preserve_borrowed_handles() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_util::{GameMode, math::vector3::Vector3, text::TextComponent};
    use pumpkin_wasm_host::pumpkin::plugin::{player::Player, players::Host, text};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Profile",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    let player = state.add::<Player>(simulated.player().clone())?;
    let borrow = || Resource::new_borrow(player.rep());
    let node = "probe.test";
    assert!(state.permission_override(borrow(), node.into()).is_err());
    state.server = Some(server);
    state.set_permission(borrow(), node.into(), false)?;
    assert_eq!(
        state.permission_override(borrow(), node.into())?,
        Some(false)
    );
    state.unset_permission(borrow(), node.into())?;
    assert_eq!(state.permission_override(borrow(), node.into())?, None);

    let label = state.add::<text::TextComponent>(TextComponent::text("Alias"))?;
    state.set_display_name(borrow(), Some(Resource::new_borrow(label.rep())))?;
    state.set_tab_list_name(borrow(), Some(Resource::new_borrow(label.rep())))?;
    state.drop(label)?;
    assert_eq!(state.name(borrow())?, "Profile");
    let display = state.display_name(borrow())?;
    assert_eq!(state.take(display)?, TextComponent::text("Alias"));
    let saved = state
        .tab_list_name(borrow())?
        .ok_or_else(|| wasmtime::Error::msg("missing alias"))?;
    state.set_tab_list_name(borrow(), None)?;
    state.set_display_name(borrow(), None)?;
    assert!(state.tab_list_name(borrow())?.is_none());
    state.drop(player)?;
    assert_eq!(state.take(saved)?, TextComponent::text("Alias"));
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_visibility_and_clock_are_per_viewer() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{player::Player, players::Host};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let spawn = |name| {
        server.spawn_simulated_player(&world, name, Vector3::new(0., 64., 0.), GameMode::Survival)
    };
    let viewer = spawn("Viewer").await.map_err(wasmtime::Error::msg)?;
    let target = spawn("Target").await.map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    let a = state.add::<Player>(viewer.player().clone())?;
    let b = state.add::<Player>(target.player().clone())?;
    let first = || Resource::new_borrow(a.rep());
    let second = || Resource::new_borrow(b.rep());
    state.hide(first(), second())?;
    assert!(!state.can_see(first(), second())?);
    assert!(state.can_see(second(), first())?);
    state.show(first(), second())?;
    assert!(state.can_see(first(), second())?);
    state.set_time(first(), 2, true)?;
    assert_eq!(viewer.player().client_time_of_day(-1), 1);
    assert_eq!(state.time_override(second())?, None);
    state.set_time(first(), u64::MAX, true)?;
    assert_eq!(viewer.player().client_time_of_day(5), 4);
    state.reset_time(first())?;
    assert_eq!(state.time_override(first())?, None);
    state.drop(a)?;
    state.drop(b)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_progress_survives_across_generated_views() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::{advancement, players};
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{
        advancement::Host as _, player::Player, players::Host as _,
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Progress",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let player = simulated.player();
    let mut state = PluginHostState::new();
    let handle = state.add::<Player>(player.clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    let cost = state.points_per_level(borrow())?;
    assert!(players::set_experience_points(player, cost - 1));
    assert!(!players::set_experience_points(player, cost + 1));
    assert_eq!(state.experience_points(borrow())?, cost - 1);
    assert!(
        (state.experience_progress(borrow())? - (cost - 1) as f32 / cost as f32).abs()
            < f32::EPSILON
    );
    let id = "story/mine_stone";
    assert!(
        state
            .progress(borrow(), "unknown:missing".into())?
            .is_none()
    );
    assert!(advancement::award(player, id));
    assert!(!advancement::award(player, id));
    let info = state
        .progress(borrow(), id.into())?
        .ok_or_else(|| wasmtime::Error::msg("missing advancement"))?;
    assert!(info.done && !info.awarded_criteria.is_empty());
    assert!(state.revoke(borrow(), id.into())?);
    assert!(!state.is_complete(borrow(), id.into())?);
    let living = state.as_living(borrow())?;
    pumpkin_wasm_host::pumpkin::plugin::world::HostLivingEntity::set_absorption(
        &mut state,
        Resource::new_borrow(living.rep()),
        -2.0,
    )?;
    state.drop(handle)?;
    let points = pumpkin_wasm_host::pumpkin::plugin::world::HostLivingEntity::absorption(
        &mut state,
        Resource::new_borrow(living.rep()),
    )?;
    assert!(points.abs() < f32::EPSILON);
    state.drop(living)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_effects_borrow_text_and_camera_targets() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_util::{GameMode, math::vector3::Vector3, text::TextComponent};
    use pumpkin_wasm_host::pumpkin::plugin::{
        player::{HostPlayer as _, Player},
        player_effects::Host as _,
        players::Host as _,
        text,
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let spawn = |name| {
        server.spawn_simulated_player(&world, name, Vector3::new(0., 64., 0.), GameMode::Survival)
    };
    let viewer = spawn("Viewer").await.map_err(wasmtime::Error::msg)?;
    let target = spawn("Target").await.map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    let player = state.add::<Player>(viewer.player().clone())?;
    let borrow = || Resource::new_borrow(player.rep());
    let label = state.add::<text::TextComponent>(TextComponent::text("Score"))?;
    let shared = || Resource::new_borrow(label.rep());
    state.send_system_message(borrow(), shared(), false)?;
    state.set_tab_list_header_footer(borrow(), shared(), shared())?;
    state.show_title(borrow(), shared())?;
    let saved = state.take(label)?;
    for field in [
        &viewer.player().tab_list_header,
        &viewer.player().tab_list_footer,
    ] {
        assert_eq!(
            *field
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            saved
        );
    }
    let other = state.add::<Player>(target.player().clone())?;
    let entity = state.as_entity(Resource::new_borrow(other.rep()))?;
    state.drop(other)?;
    let own_id = state.camera_entity_id(borrow())?;
    state.set_camera(borrow(), Some(Resource::new_borrow(entity.rep())))?;
    assert_eq!(
        state.camera_entity_id(borrow())?,
        target.player().get_camera_entity_id()
    );
    assert_ne!(state.camera_entity_id(borrow())?, own_id);
    state.drop(entity)?;
    state.set_camera(borrow(), None)?;
    assert_eq!(state.camera_entity_id(borrow())?, own_id);
    state.drop(player)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn compass_and_respawn_keep_separate_positions() -> wasmtime::Result<()> {
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::players;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{
        common::BlockPos, player::Player, players::Host as _,
    };
    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Compass",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let player = simulated.player();
    let mut state = PluginHostState::new();
    let handle = state.add::<Player>(player.clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    assert!(state.compass_target(borrow())?.is_none());
    state.set_compass_target(borrow(), BlockPos { x: 0, y: 0, z: 0 })?;
    let pos = players::BlockPos::new(-3, 70, 9);
    player.set_respawn_location(players::BlockPos::new(5, 34, 81));
    assert!(state.respawn_point(borrow())?.is_none());
    assert!(players::set_respawn_point(
        player, &world, pos, 90., -15., true
    ));
    let point = state
        .respawn_point(borrow())?
        .ok_or_else(|| wasmtime::Error::msg("missing respawn point"))?;
    assert!(point.forced);
    assert_eq!(
        (point.position.x, point.position.y, point.position.z),
        (-3, 70, 9)
    );
    assert_eq!((point.yaw, point.pitch), (90., -15.));
    assert_eq!(
        player.get_respawn_location(),
        Some(players::BlockPos::new(5, 34, 81))
    );
    state.clear_respawn_point(borrow())?;
    assert!(state.respawn_point(borrow())?.is_none());
    assert!(player.get_respawn_location().is_none());
    let target = state
        .compass_target(borrow())?
        .ok_or_else(|| wasmtime::Error::msg("missing compass target"))?;
    assert_eq!((target.x, target.y, target.z), (0, 0, 0));
    state.drop(handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_statistics_share_named_and_registry_counters() -> wasmtime::Result<()> {
    use pumpkin_data::{dimension::Dimension, statistic::CustomStatistic as Counter};
    use pumpkin_plugin_host::players;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{
        player::Player,
        players::Host as _,
        statistics::{CustomStatistic, StatisticCategory},
    };
    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Counters",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let player = simulated.player();
    let mut state = PluginHostState::new();
    let handle = state.add::<Player>(player.clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    state.set_custom_statistic(borrow(), CustomStatistic::Jump, 7)?;
    let id = Counter::Jump as i32;
    assert_eq!(state.statistic(borrow(), StatisticCategory::Custom, id)?, 7);
    state.set_statistic(borrow(), StatisticCategory::Mined, id, 5)?;
    players::increment_custom_statistic(player, Counter::Jump, 2);
    assert_eq!(
        state.custom_statistic_value(borrow(), CustomStatistic::Jump)?,
        9
    );
    assert_eq!(state.statistic(borrow(), StatisticCategory::Mined, id)?, 5);
    state.drop(handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn player_profile_preserves_other_properties_and_filters_client_views() -> wasmtime::Result<()>
{
    use pumpkin_data::dimension::Dimension;
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{
        player::{Player, PlayerSkin, SkinParts},
        players::Host as _,
    };
    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Profile",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let player = simulated.player();
    player
        .gameprofile
        .properties
        .store(Arc::new(vec![pumpkin_protocol::Property {
            name: "other".into(),
            value: "kept".into(),
            signature: None,
        }]));
    let mut state = PluginHostState::new();
    let handle = state.add::<Player>(player.clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    assert!(state.as_java(borrow())?.is_none());
    assert!(state.as_bedrock(borrow())?.is_none());
    for value in ["first", "second"] {
        state.set_skin(
            borrow(),
            PlayerSkin {
                value: value.into(),
                signature: Some(value.into()),
            },
        )?;
    }
    let skin = state
        .skin(borrow())?
        .ok_or_else(|| wasmtime::Error::msg("missing textures"))?;
    assert_eq!(skin.signature.as_deref(), Some("second"));
    let properties = player.gameprofile.properties.load_full();
    assert_eq!(properties.len(), 2);
    assert_eq!(properties[0].value.as_ref(), "kept");
    assert_eq!(properties[1].value.as_ref(), "second");
    state.set_skin_parts(
        borrow(),
        SkinParts::CAPE | SkinParts::RIGHT_SLEEVE | SkinParts::HAT,
    )?;
    assert_eq!(player.config.load().skin_parts, 0x49);
    assert_eq!(
        state.visible_skin_parts(borrow())?,
        SkinParts::CAPE | SkinParts::RIGHT_SLEEVE | SkinParts::HAT
    );
    state.drop(handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn open_gui_shares_slots_but_snapshots_permissions() -> wasmtime::Result<()> {
    use pumpkin_data::{dimension::Dimension, item::Item, item_stack::ItemStack};
    use pumpkin_plugin_host::{
        gui::{Gui, Screen},
        players,
    };
    use pumpkin_util::{GameMode, math::vector3::Vector3, text::TextComponent};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Viewer",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let player = simulated.player();
    let gui = Gui::new(Screen::Generic9x3, TextComponent::text("Shared"));
    gui.set_allow_grab_items(false).await;
    tokio::task::block_in_place(|| gui.open(player));
    gui.set_allow_grab_items(true).await;
    gui.set_item(
        0,
        Arc::new(tokio::sync::Mutex::new(ItemStack::new(3, &Item::STONE))),
    )
    .await;
    drop(gui);

    let current = player
        .current_screen_handler
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    let handler = current
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let screen = handler.get_behaviour();
    assert!(!screen.allow_grab_items && screen.allow_put_items);
    assert_eq!(screen.slots[0].get_cloned_stack().item_count, 3);
    drop(handler);
    tokio::task::block_in_place(|| players::close_inventory(player));
    assert!(!players::has_open_inventory(player));
    Ok(())
}

#[tokio::test]
async fn rejected_mob_data_preserves_enderman_state() -> wasmtime::Result<()> {
    use pumpkin_core::entity::{Entity, mob::enderman::EndermanEntity};
    use pumpkin_data::{Block, BlockStateId, dimension::Dimension, entity::EntityType};
    use pumpkin_util::math::vector3::Vector3;
    use pumpkin_wasm_host::pumpkin::plugin::world::{
        EndermanData, HostMob, Mob, MobData, SlimeData,
    };

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let enderman = EndermanEntity::new(Entity::new(
        world,
        Vector3::new(0., 64., 0.),
        &EntityType::ENDERMAN,
    ));
    let mut state = PluginHostState::new();
    let mob = state.add::<Mob>(enderman)?;
    let borrow = || Resource::new_borrow(mob.rep());
    let carrying = |id, is_screaming| {
        MobData::Enderman(EndermanData {
            carried_block_state: Some(id),
            is_screaming,
        })
    };
    let stone = Block::STONE.default_state.id.as_u16();
    assert!(HostMob::set_mob_data(
        &mut state,
        borrow(),
        carrying(stone, true)
    )?);
    assert!(!HostMob::set_mob_data(
        &mut state,
        borrow(),
        carrying(BlockStateId::COUNT, false)
    )?);
    assert!(!HostMob::set_mob_data(
        &mut state,
        borrow(),
        MobData::Slime(SlimeData { size: 2 })
    )?);
    let MobData::Enderman(data) = HostMob::mob_data(&mut state, borrow())? else {
        wasmtime::bail!("expected enderman data after rejected updates");
    };
    assert_eq!(data.carried_block_state, Some(stone));
    assert!(data.is_screaming);
    HostMob::drop(&mut state, mob)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bedrock_packet_binding_encodes_radius_and_rejects_non_bedrock_players()
-> wasmtime::Result<()> {
    use pumpkin_core::net::bedrock::split_raw_packet;
    use pumpkin_data::dimension::Dimension;
    use pumpkin_plugin_host::bedrock_clients::BedrockPacket;
    use pumpkin_protocol::{Packet, bedrock::client::CChunkRadiusUpdated};
    use pumpkin_util::{GameMode, math::vector3::Vector3};
    use pumpkin_wasm_host::pumpkin::plugin::{
        bedrock_clients::Host as _,
        bedrock_packets::{self, ClientboundPacket},
        player::BedrockPlayer,
    };

    let packet = ClientboundPacket::CChunkRadiusUpdated(bedrock_packets::CChunkRadiusUpdated {
        chunk_radius: 12,
    });
    let bytes = BedrockPacket::from(packet)
        .ok_or_else(|| wasmtime::Error::msg("failed to encode chunk radius"))?;
    let (id, payload) = split_raw_packet(&bytes)
        .ok_or_else(|| wasmtime::Error::msg("missing Bedrock packet header"))?;
    assert_eq!(i32::from(id), CChunkRadiusUpdated::PACKET_ID);
    // Bedrock encodes the signed radius as a ZigZag VarInt.
    assert_eq!(&payload[..], &[24]);

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let simulated = server
        .spawn_simulated_player(
            &world,
            "Packet",
            Vector3::new(0., 64., 0.),
            GameMode::Survival,
        )
        .await
        .map_err(wasmtime::Error::msg)?;
    let mut state = PluginHostState::new();
    let handle = state.add::<BedrockPlayer>(simulated.player().clone())?;
    let result = state.send_raw_packet(Resource::new_borrow(handle.rep()), id, payload.to_vec());
    assert!(result.is_err_and(|error| error.to_string().contains("Not a Bedrock player")));
    state.drop(handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}

#[tokio::test]
async fn java_packet_bindings_preserve_wire_framing_and_order() -> wasmtime::Result<()> {
    use pumpkin_core::{
        entity::player::Player,
        net::{
            ClientPlatform, GameProfile, PacketRateLimiter, PlayerConfig,
            java::{JavaClient, pending::PendingConnection},
            offline_uuid,
        },
    };
    use pumpkin_data::{
        dimension::Dimension,
        packet::{CURRENT_MC_VERSION, clientbound::play::PING},
    };
    use pumpkin_protocol::{ConnectionState, java::packet_decoder::TCPNetworkDecoder};
    use pumpkin_util::GameMode;
    use pumpkin_wasm_host::pumpkin::plugin::{
        java_clients::Host,
        java_packets::{CPlayPing, ClientboundPacket},
        player::{HostJavaPlayer, JavaPlayer},
    };
    use std::{net::Ipv4Addr, time::Duration};

    let (_dir, server) = test_server().await?;
    let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
    let (transport, peer) = tokio::io::duplex(4096);
    let (read, write) = tokio::io::split(transport);
    let pending = PendingConnection::from_transport(
        Box::new(read),
        Box::new(write),
        (Ipv4Addr::LOCALHOST, 0).into(),
        1,
        PacketRateLimiter::new(false, 0.0, 0.0),
        Arc::downgrade(&server),
    );
    let profile = GameProfile {
        id: offline_uuid("PacketTest"),
        name: "PacketTest".into(),
        properties: Arc::new(Vec::new()).into(),
        profile_actions: None,
    };
    let mut client = JavaClient::from_pending(pending, profile.clone(), PlayerConfig::default());
    client.connection_state.store(ConnectionState::Play);
    client.start_outgoing_packet_task();
    let player = Arc::new(Player::new(
        Arc::new(ClientPlatform::Java(client)),
        profile,
        PlayerConfig::default(),
        &world,
        GameMode::Survival,
    ));
    let mut state = PluginHostState::new();
    let handle = state.add::<JavaPlayer>(player.clone())?;
    let borrow = || Resource::new_borrow(handle.rep());
    let id: i32 = -123_456;
    let ping = ClientboundPacket::CPlayPing(CPlayPing { id });
    assert!(Host::send_packet(&mut state, borrow(), ping)?);
    assert!(Host::send_raw_packet(
        &mut state,
        borrow(),
        300,
        vec![1, 2]
    )?);
    // The unobserved form already includes the VarInt packet ID (301).
    assert!(Host::send_unobserved(
        &mut state,
        borrow(),
        vec![0xad, 0x02, 3]
    )?);

    let mut packets = TCPNetworkDecoder::new(peer);
    for (packet_id, payload) in [
        (PING.to_id(CURRENT_MC_VERSION), id.to_be_bytes().as_slice()),
        (300, [1, 2].as_slice()),
        (301, [3].as_slice()),
    ] {
        let packet =
            tokio::time::timeout(Duration::from_secs(5), packets.get_raw_packet()).await??;
        assert_eq!(packet.id, packet_id);
        assert_eq!(packet.payload.as_ref(), payload);
    }

    let client = player
        .client
        .java()
        .ok_or_else(|| wasmtime::Error::msg("expected a Java client"))?;
    client.close();
    client.await_tasks().await;
    assert!(!Host::send_raw_packet(&mut state, borrow(), 300, vec![])?);
    HostJavaPlayer::drop(&mut state, handle)?;
    assert!(state.resource_table.is_empty());
    Ok(())
}
