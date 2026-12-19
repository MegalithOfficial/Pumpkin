//! Builds the fixture in `tests/fixture` into a component and runs it on Wasmtime
//!
//! The fixture is compiled for `wasm32-wasip3`, so the first run needs
//! `rustup target add wasm32-wasip3`

// The Android emulator job has no cargo to build the fixture with
#![cfg(not(target_os = "android"))]
#![expect(
    clippy::expect_used,
    reason = "test setup failures should stop the test"
)]

use std::{
    path::PathBuf,
    process::Command,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use tokio::sync::{Notify, oneshot};
use wasmtime::{
    Config, Engine, Store,
    component::{Accessor, Component, Func, Instance, Linker, Type, Val, types::ComponentItem},
};

fn plugin_instance(name: &str) -> String {
    let version = include_str!("../wit/plugin.wit")
        .strip_prefix("package pumpkin:plugin@")
        .and_then(|wit| wit.split_once(';'))
        .expect("plugin package version")
        .0;
    format!("pumpkin:plugin/{name}@{version}")
}

const ASYNC_CALLBACKS: [&str; 13] = [
    "on-load",
    "on-unload",
    "handle-event",
    "handle-command",
    "handle-command-suggestion",
    "handle-task",
    "handle-ipc-message",
    "handle-ai-goal-can-start",
    "handle-ai-goal-should-continue",
    "handle-ai-goal-start",
    "handle-ai-goal-tick",
    "handle-ai-goal-stop",
    "handle-generate-phase",
];

fn fixture_path() -> &'static PathBuf {
    static FIXTURE: OnceLock<PathBuf> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let target_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("component-fixture");
        let status = Command::new(env!("CARGO"))
            .args([
                "build",
                "--package",
                "pumpkin-plugin-api",
                "--locked",
                "--example",
                "component_fixture",
                "--target",
                "wasm32-wasip3",
                "--target-dir",
            ])
            .arg(&target_dir)
            .status()
            .expect("failed to run cargo to build the fixture");
        assert!(status.success(), "building the fixture component failed");
        target_dir.join("wasm32-wasip3/debug/examples/component_fixture.wasm")
    })
}

fn engine() -> Engine {
    let mut config = Config::new();
    config.wasm_component_model(true);
    config.wasm_component_model_async(true);
    config.concurrency_support(true);
    Engine::new(&config).expect("failed to create the Wasmtime engine")
}

fn load(engine: &Engine) -> Component {
    Component::from_file(engine, fixture_path())
        .expect("the built fixture is not a valid component")
}

fn instance_funcs(
    engine: &Engine,
    component: &Component,
    instance: &str,
    imports: bool,
) -> Vec<(String, bool)> {
    let ty = component.component_type();
    let mut items: Box<dyn Iterator<Item = (&str, ComponentItem)>> = if imports {
        Box::new(ty.imports(engine).map(|(name, item)| (name, item.ty)))
    } else {
        Box::new(ty.exports(engine).map(|(name, item)| (name, item.ty)))
    };
    let Some((_, ComponentItem::ComponentInstance(instance))) =
        items.find(|(name, _)| *name == instance)
    else {
        return Vec::new();
    };
    instance
        .exports(engine)
        .filter_map(|(name, item)| match item.ty {
            ComponentItem::ComponentFunc(func) => Some((name.to_string(), func.async_())),
            _ => None,
        })
        .collect()
}

fn is_async(funcs: &[(String, bool)], name: &str) -> bool {
    funcs
        .iter()
        .find(|(candidate, _)| candidate == name)
        .map(|(_, is_async)| *is_async)
        .expect("the function is missing from the component type")
}

#[test]
fn component_declares_the_current_world() {
    let engine = engine();
    let component = load(&engine);
    let ty = component.component_type();

    for name in ASYNC_CALLBACKS {
        let export = ty.get_export(&engine, name).map(|export| export.ty);
        assert!(
            matches!(export, Some(ComponentItem::ComponentFunc(func)) if func.async_()),
            "{name} should be an async export"
        );
    }

    let handle_event = ty
        .get_export(&engine, "handle-event")
        .map(|export| export.ty);
    assert!(
        matches!(handle_event, Some(ComponentItem::ComponentFunc(func))
            if func.params().len() == 2
                && matches!(func.params().next(), Some((_, Type::U32)))
                && matches!(func.params().nth(1), Some((_, Type::Borrow(_))))
                && func.results().len() == 0),
        "handle-event should receive just the handler ID and a borrowed event and return nothing"
    );

    let init = ty
        .get_export(&engine, "init-plugin")
        .map(|export| export.ty);
    assert!(
        matches!(init, Some(ComponentItem::ComponentFunc(func)) if !func.async_()),
        "bootstrap initialization should stay synchronous"
    );

    // Metadata and the non-async GameTest callbacks keep their synchronous signatures
    let metadata = instance_funcs(&engine, &component, &plugin_instance("metadata"), false);
    assert!(
        !is_async(&metadata, "get-metadata"),
        "get-metadata should stay synchronous"
    );
    let gametest = instance_funcs(
        &engine,
        &component,
        &plugin_instance("gametest-callbacks"),
        false,
    );
    assert!(
        is_async(&gametest, "invoke-async-test"),
        "invoke-async-test should be async"
    );
    for sync in [
        "invoke-void",
        "invoke-test",
        "invoke-block-predicate",
        "invoke-entity-predicate",
    ] {
        assert!(!is_async(&gametest, sync), "{sync} should stay synchronous");
    }

    // The fixture imports one async host function and one synchronous one
    let ipc = instance_funcs(&engine, &component, &plugin_instance("ipc"), true);
    assert!(is_async(&ipc, "send"), "send should be an async import");
    let scheduler = instance_funcs(&engine, &component, &plugin_instance("scheduler"), true);
    assert!(
        !is_async(&scheduler, "cancel"),
        "cancel should be a synchronous import"
    );
}

#[derive(Default)]
struct State {
    ids: std::sync::Mutex<std::collections::BTreeMap<&'static str, u32>>,
    calls: std::sync::Mutex<Vec<String>>,
    texts: std::sync::Mutex<Vec<String>>,
    custom_data: std::sync::Mutex<Option<Val>>,
    cancelled_tasks: AtomicU32,
    ender_chest_slots: std::sync::Mutex<Vec<(u8, bool)>>,
    // Signals that the guest entered the host import and is now waiting on it
    entered: Notify,
    // Held by the host import until the test lets the awaited work finish
    release: std::sync::Mutex<Option<oneshot::Receiver<()>>>,
}

async fn instantiate(
    engine: &Engine,
    component: &Component,
    state: State,
) -> (Store<Arc<State>>, Instance) {
    let state = Arc::new(state);
    let mut store = Store::new(engine, Arc::clone(&state));
    let mut linker = Linker::<Arc<State>>::new(engine);

    linker
        .instance(&plugin_instance("scheduler"))
        .expect("failed to define the scheduler import instance")
        .func_wrap("cancel", |store, (_task,): (u32,)| {
            store.data().cancelled_tasks.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
        .expect("failed to define cancel");

    // The reply is produced only after the test releases the host side, so the guest has to
    // suspend at its await and resume when the host completes the import
    linker
        .instance(&plugin_instance("ipc"))
        .expect("failed to define the ipc import instance")
        .func_wrap_concurrent(
            "send",
            |accessor: &Accessor<Arc<State>>, (recipient, mut message): (String, Vec<u8>)| {
                Box::pin(async move {
                    let state = accessor.with(|mut store| Arc::clone(store.data_mut()));
                    if recipient == "slow" {
                        let release = state
                            .release
                            .lock()
                            .expect("release lock was poisoned")
                            .take()
                            .expect("only one send should wait on the release");
                        state.entered.notify_one();
                        release.await.expect(
                            "the test dropped the release sender before the host import finished",
                        );
                    }
                    message.extend_from_slice(b"!");
                    Ok((Ok::<_, ()>(Ok::<_, String>(message)),))
                })
            },
        )
        .expect("failed to define send");

    // Recipe builders use HashMap; a deterministic WASI hash seed keeps the fixture reproducible.
    linker
        .instance("wasi:random/insecure-seed@0.3.0")
        .expect("WASI seed")
        .func_wrap("get-insecure-seed", |_, (): ()| Ok(((1u64, 2u64),)))
        .expect("hash seed");
    install_sdk_host(&mut linker);

    linker
        .define_unknown_imports_as_traps(component)
        .expect("failed to stub the remaining imports");
    let instance = linker
        .instantiate_async(&mut store, component)
        .await
        .expect("failed to instantiate the component");
    (store, instance)
}

fn export_func(store: &mut Store<Arc<State>>, instance: &Instance, name: &str) -> Func {
    instance
        .get_func(store, name)
        .expect("the export is missing from the component")
}

fn ipc_params(sender: &str, bytes: &[u8]) -> [Val; 2] {
    [
        Val::String(sender.into()),
        Val::List(bytes.iter().map(|byte| Val::U8(*byte)).collect()),
    ]
}

fn ipc_reply(result: &Val) -> Option<Vec<u8>> {
    let Val::Result(Ok(Some(reply))) = result else {
        return None;
    };
    let Val::List(bytes) = &**reply else {
        return None;
    };
    bytes
        .iter()
        .map(|byte| match byte {
            Val::U8(byte) => Some(*byte),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn async_handler_awaits_a_host_import_while_other_calls_proceed() {
    let engine = engine();
    let component = load(&engine);
    let (release, released) = oneshot::channel();
    let (mut store, instance) = instantiate(
        &engine,
        &component,
        State {
            cancelled_tasks: AtomicU32::new(0),
            entered: Notify::new(),
            release: std::sync::Mutex::new(Some(released)),
            ..State::default()
        },
    )
    .await;
    let state = Arc::clone(store.data());

    let init = export_func(&mut store, &instance, "init-plugin");
    let handle_ipc = export_func(&mut store, &instance, "handle-ipc-message");
    let metadata_instance = instance
        .get_export_index(&mut store, None, &plugin_instance("metadata"))
        .expect("the metadata instance export is missing");
    let get_metadata_index = instance
        .get_export_index(&mut store, Some(&metadata_instance), "get-metadata")
        .expect("the get-metadata export is missing");
    let get_metadata = instance
        .get_func(&mut store, get_metadata_index)
        .expect("failed to look up get-metadata");

    store
        .run_concurrent(async |accessor| {
            init.call_concurrent(accessor, &[], &mut [])
                .await
                .expect("calling init-plugin failed");

            let mut metadata = [Val::Bool(false)];
            get_metadata
                .call_concurrent(accessor, &[], &mut metadata)
                .await
                .expect("calling get-metadata failed");
            let name = ("name".to_string(), Val::String("fixture".into()));
            assert!(
                matches!(&metadata[0], Val::Record(fields) if fields.first() == Some(&name)),
                "metadata should start with the fixture name"
            );

            // The slow call stays suspended in the guest on its host import while a second
            // call into the same instance completes, which a blocking wait could not allow
            let slow_params = ipc_params("slow", b"slow");
            let mut slow_result = [Val::Bool(false)];
            let slow = handle_ipc.call_concurrent(accessor, &slow_params, &mut slow_result);
            let fast = async {
                state.entered.notified().await;
                let params = ipc_params("fast", b"fast");
                let mut result = [Val::Bool(false)];
                handle_ipc
                    .call_concurrent(accessor, &params, &mut result)
                    .await
                    .expect("the fast handle-ipc-message call failed");
                assert_eq!(ipc_reply(&result[0]).as_deref(), Some(&b"fast!"[..]));
                release
                    .send(())
                    .expect("the slow import was no longer waiting for the release");
            };
            let (slow, ()) = tokio::join!(slow, fast);
            slow.expect("the slow handle-ipc-message call failed");
            assert_eq!(ipc_reply(&slow_result[0]).as_deref(), Some(&b"slow!"[..]));
        })
        .await
        .expect("running the guest calls failed");

    // The synchronous import ran once per handled message
    assert_eq!(state.cancelled_tasks.load(Ordering::SeqCst), 2);
}

struct ContextResource;
struct PlayerResource;
struct InventoryResource;
struct CommandResource;
struct NodeResource;
struct SenderResource;
struct ArgsResource;
struct EntityResource;
struct ChunkResource;
struct ItemResource;
struct TextResource;

#[expect(
    clippy::too_many_lines,
    reason = "fixture host definitions mirror the interfaces exercised by one component"
)]
fn install_sdk_host(linker: &mut Linker<Arc<State>>) {
    macro_rules! interface {
        ($name:literal, $($resource:literal => $ty:ty),* $(,)?) => {{
            let mut interface = linker.instance(&plugin_instance($name)).expect("interface");
            $(interface.resource($resource, wasmtime::component::ResourceType::host::<$ty>(), |_, _| Ok(())).expect("resource");)*
            interface
        }};
    }
    use wasmtime::component::Resource;
    let mut context = interface!("context", "context" => ContextResource);
    context
        .func_new(
            "[method]context.register-event",
            |mut store, _, params, _| release_values(&mut store, params),
        )
        .expect("context event registration");
    context
        .func_new_concurrent(
            "[method]context.register-command",
            |accessor, _, params, _| {
                Box::pin(
                    async move { accessor.with(|mut store| release_values(&mut store, params)) },
                )
            },
        )
        .expect("context command registration");
    let mut command = interface!("command", "command" => CommandResource, "command-node" => NodeResource,
        "command-sender" => SenderResource, "consumed-args" => ArgsResource);
    command
        .func_wrap(
            "[constructor]command",
            |_, (_names, _description): (Vec<String>, String)| {
                Ok((Resource::<CommandResource>::new_own(0),))
            },
        )
        .expect("command constructor");
    command
        .func_wrap("[static]command-node.literal", |_, (_name,): (String,)| {
            Ok((Resource::<NodeResource>::new_own(0),))
        })
        .expect("literal node");
    for (name, key) in [
        ("[method]command.execute-with-handler-id", "command"),
        ("[method]command-node.suggest-with-handler-id", "suggestion"),
    ] {
        command
            .func_new(name, move |mut store, _, params, _| {
                let Val::U32(id) = params[1] else {
                    return Err(wasmtime::Error::msg("expected a handler id"));
                };
                store.data().ids.lock().expect("ids").insert(key, id);
                release_values(&mut store, params)
            })
            .expect("handler registration");
    }
    command
        .func_new("[method]command.then", |mut store, _, params, _| {
            release_values(&mut store, params)
        })
        .expect("command child");
    command
        .func_wrap_concurrent(
            "[method]command-sender.has-permission",
            |_, (_sender, permission): (Resource<SenderResource>, String)| {
                Box::pin(async move {
                    assert_eq!(permission, "fixture.ping");
                    Ok((true,))
                })
            },
        )
        .expect("command permission");
    let mut scheduler = linker
        .instance(&plugin_instance("scheduler"))
        .expect("scheduler");
    scheduler
        .func_wrap("after", |store, (id, delay): (u32, u64)| {
            assert_eq!(delay, 20);
            store.data().ids.lock().expect("ids").insert("task", id);
            Ok((400 + id,))
        })
        .expect("schedule task");
    scheduler
        .func_wrap("every", |store, (id, delay, period): (u32, u64, u64)| {
            assert_eq!((delay, period), (20, 40));
            store
                .data()
                .ids
                .lock()
                .expect("ids")
                .insert("repeating", id);
            Ok((400 + id,))
        })
        .expect("schedule repeating task");
    linker
        .instance(&plugin_instance("players"))
        .expect("players")
        .func_wrap("by-name", |_, (name,): (String,)| {
            assert_eq!(name, "fixture");
            Ok((Some(Resource::<PlayerResource>::new_own(0)),))
        })
        .expect("fixture player");
    linker
        .instance(&plugin_instance("messages"))
        .expect("messages")
        .func_wrap_concurrent(
            "broadcast",
            |accessor: &Accessor<Arc<State>>,
             (message, _sender): (Resource<TextResource>, Resource<TextResource>)| {
                Box::pin(async move {
                    accessor.with(|mut store| {
                        let text = store
                            .data_mut()
                            .texts
                            .lock()
                            .expect("texts")
                            .get(message.rep() as usize)
                            .cloned()
                            .unwrap_or_default();
                        store.data_mut().calls.lock().expect("calls").push(text);
                    });
                    Ok(())
                })
            },
        )
        .expect("broadcast");
    interface!("player", "player" => PlayerResource);
    let mut players = linker
        .instance(&plugin_instance("players"))
        .expect("players");
    players
        .func_wrap_concurrent(
            "has-permission",
            |_, (player, permission): (Resource<PlayerResource>, String)| {
                Box::pin(async move {
                    assert!(!player.owned());
                    tokio::task::yield_now().await;
                    Ok((permission == "fixture.sdk",))
                })
            },
        )
        .expect("player permission");
    players
        .func_wrap(
            "cooldown-ticks",
            |_, (_player, item): (Resource<PlayerResource>, String)| {
                assert_eq!(item, "minecraft:diamond");
                Ok((Some(12i32),))
            },
        )
        .expect("get item cooldown");
    players
        .func_wrap(
            "ender-chest",
            |_, (_player,): (Resource<PlayerResource>,)| {
                Ok((Resource::<InventoryResource>::new_own(0),))
            },
        )
        .expect("ender chest");
    let mut inventory = interface!("inventory", "inventory" => InventoryResource);
    inventory
        .func_wrap(
            "[method]inventory.get-size",
            |_, (_chest,): (Resource<InventoryResource>,)| Ok((27u32,)),
        )
        .expect("inventory size");
    inventory
        .func_new_concurrent(
            "[method]inventory.set-storage-contents",
            |accessor, _, params, _| {
                Box::pin(async move {
                    let Val::List(items) = &params[1] else {
                        return Err(wasmtime::Error::msg("expected storage contents"));
                    };
                    assert_eq!(items.len(), 27);
                    accessor.with(|mut store| {
                        store
                            .data_mut()
                            .ender_chest_slots
                            .lock()
                            .expect("ender chest")
                            .extend(
                                (0u8..).zip(
                                    items
                                        .iter()
                                        .map(|item| matches!(item, Val::Option(Some(_)))),
                                ),
                            );
                        release_values(&mut store, params)
                    })
                })
            },
        )
        .expect("set ender chest contents");
    let mut recipes = linker.instance(&plugin_instance("recipe")).expect("recipe");
    recipes
        .func_new_concurrent("register-shaped", |accessor, _, params, _| {
            Box::pin(async move {
                assert_eq!(params[0], Val::String("fixture:diamond".into()));
                let Val::Record(fields) = &params[1] else {
                    return Err(wasmtime::Error::msg("expected a shaped recipe"));
                };
                assert_eq!(
                    fields
                        .iter()
                        .find(|(name, _)| name == "pattern")
                        .map(|(_, value)| value),
                    Some(&Val::List(vec![
                        Val::String("D".into()),
                        Val::String("D".into())
                    ]))
                );
                accessor.with(|mut store| {
                    store
                        .data_mut()
                        .calls
                        .lock()
                        .expect("calls")
                        .push("recipe".into());
                    release_values(&mut store, params)
                })
            })
        })
        .expect("register recipe");
    let mut enchantments = linker
        .instance(&plugin_instance("enchantments"))
        .expect("enchantments");
    enchantments
        .func_new_concurrent("register-enchantment", |accessor, _, params, results| {
            Box::pin(async move {
                accessor.with(|mut store| {
                    store
                        .data_mut()
                        .calls
                        .lock()
                        .expect("calls")
                        .push("enchantment".into());
                    release_values(&mut store, params)
                })?;
                results[0] = Val::Result(Ok(None));
                Ok(())
            })
        })
        .expect("register enchantment");
    let mut world =
        interface!("world", "entity" => EntityResource, "chunk-buffer" => ChunkResource);
    world
        .func_wrap(
            "[method]chunk-buffer.min-y",
            |_, (_chunk,): (Resource<ChunkResource>,)| Ok((-64i32,)),
        )
        .expect("min y");
    world
        .func_wrap(
            "[method]chunk-buffer.fill-layer",
            |store, (_chunk, y, block): (Resource<ChunkResource>, i32, u16)| {
                assert_eq!((y, block), (-64, 1));
                store
                    .data()
                    .calls
                    .lock()
                    .expect("calls")
                    .push("surface".into());
                Ok(())
            },
        )
        .expect("fill layer");
    let mut display = linker
        .instance(&plugin_instance("display"))
        .expect("display");
    for name in [
        "[static]display-entity.from-entity",
        "[static]interaction-entity.from-entity",
    ] {
        display
            .func_new(name, |mut store, _, params, results| {
                results[0] = Val::Option(None);
                release_values(&mut store, params)
            })
            .expect("display cast");
    }
    let mut text = interface!("text", "text-component" => TextResource);
    text.func_wrap(
        "[static]text-component.text",
        |store: wasmtime::StoreContextMut<'_, Arc<State>>, (value,): (String,)| {
            let mut texts = store.data().texts.lock().expect("texts");
            let id = texts.len() as u32;
            texts.push(value);
            Ok((Resource::<TextResource>::new_own(id),))
        },
    )
    .expect("text constructor");
    let mut items = interface!("item-stack", "item-stack" => ItemResource);
    items
        .func_wrap(
            "[constructor]item-stack",
            |_, (key, count): (String, u8)| {
                assert_eq!((key.as_str(), count), ("minecraft:diamond", 2));
                Ok((Resource::<ItemResource>::new_own(0),))
            },
        )
        .expect("item constructor");
    items
        .func_wrap_concurrent(
            "[method]item-stack.get-registry-key",
            |_, (_item,): (Resource<ItemResource>,)| {
                Box::pin(async { Ok(("minecraft:diamond".to_string(),)) })
            },
        )
        .expect("item key");
    items
        .func_new_concurrent(
            "[method]item-stack.set-custom-data",
            |accessor, _, params, _| {
                Box::pin(async move {
                    accessor.with(|mut store| {
                        *store.data_mut().custom_data.lock().expect("custom data") =
                            Some(params[3].clone());
                        release_values(&mut store, params)
                    })
                })
            },
        )
        .expect("set data");
    items
        .func_new_concurrent(
            "[method]item-stack.get-custom-data",
            |accessor, _, params, results| {
                Box::pin(async move {
                    let data = accessor.with(|mut store| {
                        store
                            .data_mut()
                            .custom_data
                            .lock()
                            .expect("custom data")
                            .clone()
                    });
                    results[0] = Val::Option(data.map(Box::new));
                    accessor.with(|mut store| release_values(&mut store, params))
                })
            },
        )
        .expect("get data");
    let mut logging = linker
        .instance(&plugin_instance("logging"))
        .expect("logging");
    logging
        .func_wrap("log-tracing", |store, (bytes,): (Vec<u8>,)| {
            assert!(!bytes.is_empty());
            store
                .data()
                .calls
                .lock()
                .expect("calls")
                .push("tracing".into());
            Ok(())
        })
        .expect("tracing");
}

fn owned<T: 'static>(accessor: &Accessor<Arc<State>>) -> Val {
    accessor.with(|mut store| {
        Val::Resource(
            wasmtime::component::ResourceAny::try_from_resource(
                wasmtime::component::Resource::<T>::new_own(0),
                &mut store,
            )
            .expect("host resource"),
        )
    })
}

#[tokio::test]
async fn sdk_helpers_and_registered_callbacks_run_in_a_component() {
    let engine = engine();
    let component = load(&engine);
    let (mut store, instance) = instantiate(&engine, &component, State::default()).await;
    let state = Arc::clone(store.data());
    let init = export_func(&mut store, &instance, "init-plugin");
    let on_load = export_func(&mut store, &instance, "on-load");
    let on_unload = export_func(&mut store, &instance, "on-unload");
    let ipc = export_func(&mut store, &instance, "handle-ipc-message");
    let command = export_func(&mut store, &instance, "handle-command");
    let suggest = export_func(&mut store, &instance, "handle-command-suggestion");
    let task = export_func(&mut store, &instance, "handle-task");
    let generate = export_func(&mut store, &instance, "handle-generate-phase");
    let mut ai = Vec::new();
    for hook in ["can-start", "should-continue", "start", "tick", "stop"] {
        ai.push(export_func(
            &mut store,
            &instance,
            &format!("handle-ai-goal-{hook}"),
        ));
    }
    store.run_concurrent(async |accessor| {
        init.call_concurrent(accessor, &[], &mut []).await.expect("init");
        let mut result = [Val::Bool(false)];
        ipc.call_concurrent(accessor, &ipc_params("helpers", b""), &mut result).await.expect("helpers");
        assert_eq!(ipc_reply(&result[0]).as_deref(), Some(&b"helpers passed"[..]), "{:?}", result[0]);
        on_load.call_concurrent(accessor, &[owned::<ContextResource>(accessor)], &mut result).await.expect("load");
        assert!(matches!(&result[0], Val::Result(Ok(None))));
        let id = |key| *state.ids.lock().expect("ids").get(key).expect("registered id");
        command.call_concurrent(accessor, &[Val::U32(id("command")), owned::<SenderResource>(accessor), owned::<ArgsResource>(accessor)], &mut result).await.expect("command");
        assert_eq!(result[0], Val::Result(Ok(Some(Box::new(Val::S32(1))))));
        let request = Val::Record(vec![("input".into(), Val::String("fixture f".into())), ("cursor".into(), Val::U32(9)), ("start".into(), Val::U32(8)), ("remaining".into(), Val::String("f".into()))]);
        suggest.call_concurrent(accessor, &[Val::U32(id("suggestion")), owned::<SenderResource>(accessor), request], &mut result).await.expect("suggestions");
        assert!(matches!(&result[0], Val::Record(fields) if fields[0].1 == Val::U32(8) && fields[1].1 == Val::U32(1)));
        for key in ["task", "task", "repeating", "repeating"] {
            task.call_concurrent(accessor, &[Val::U32(id(key))], &mut []).await.expect("task");
        }
        for (index, hook) in ai.iter().enumerate() {
            let params = [Val::U32(0), owned::<EntityResource>(accessor)];
            if index < 2 {
                hook.call_concurrent(accessor, &params, &mut result).await.expect("AI predicate");
                assert_eq!(result[0], Val::Bool(index == 0));
            } else {
                hook.call_concurrent(accessor, &params, &mut []).await.expect("AI action");
            }
        }
        for phase in ["biomes", "noise", "surface", "features"] {
            generate.call_concurrent(accessor, &[Val::U32(0), Val::Enum(phase.into()), owned::<ChunkResource>(accessor)], &mut []).await.expect("generation");
        }
        on_unload.call_concurrent(accessor, &[owned::<ContextResource>(accessor)], &mut result).await.expect("unload");
        assert!(matches!(&result[0], Val::Result(Ok(None))));
    }).await.expect("SDK exercise");
    assert_eq!(state.cancelled_tasks.load(Ordering::SeqCst), 6);
    let slots = state.ender_chest_slots.lock().expect("ender chest");
    assert_eq!(slots.len(), 81);
    for (batch, writes) in slots.as_chunks::<27>().0.iter().enumerate() {
        for (slot, &(actual_slot, has_item)) in writes.iter().enumerate() {
            assert_eq!(usize::from(actual_slot), slot);
            assert_eq!(has_item, batch == 0 && slot == 0);
        }
    }
    assert_eq!(
        *state.calls.lock().expect("calls"),
        [
            "recipe",
            "enchantment",
            "tracing",
            "fixture task ran",
            "fixture repeating task ran",
            "fixture repeating task ran",
            "surface"
        ]
    );
}

// Converting the fixture's stateless host handles releases dynamic borrow-table entries.
fn release_values(
    store: &mut impl wasmtime::AsContextMut<Data = Arc<State>>,
    values: &[Val],
) -> wasmtime::Result<()> {
    for value in values {
        release_value(store, value)?;
    }
    Ok(())
}

fn release_value(
    store: &mut impl wasmtime::AsContextMut<Data = Arc<State>>,
    value: &Val,
) -> wasmtime::Result<()> {
    match value {
        Val::Resource(resource) => {
            macro_rules! release {
                ($($ty:ty),*) => { $(
                    if resource.ty() == wasmtime::component::ResourceType::host::<$ty>() {
                        let _resource = resource.try_into_resource::<$ty>(store)?;
                        return Ok(());
                    }
                )* };
            }
            release!(
                ContextResource,
                PlayerResource,
                InventoryResource,
                CommandResource,
                NodeResource,
                SenderResource,
                ArgsResource,
                EntityResource,
                ChunkResource,
                ItemResource,
                TextResource
            );
            Err(wasmtime::Error::msg("unrecognized fixture resource"))
        }
        Val::List(values) | Val::Tuple(values) => release_values(store, values),
        Val::Record(fields) => {
            for (_, value) in fields {
                release_value(store, value)?;
            }
            Ok(())
        }
        Val::Option(Some(value))
        | Val::Variant(_, Some(value))
        | Val::Result(Ok(Some(value)) | Err(Some(value))) => release_value(store, value),
        _ => Ok(()),
    }
}
