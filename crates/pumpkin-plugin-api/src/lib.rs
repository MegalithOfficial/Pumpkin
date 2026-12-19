//! Rust SDK for plugins targeting `pumpkin:plugin@0.3.0`.
//!
//! Implement [`Plugin`] and export it with [`register_plugin!`]. Register handlers in
//! [`Plugin::on_load`]; [`Plugin::new`] and [`Plugin::metadata`] stay synchronous.
//!
//! Generated imports are available through [`host`]. Their signatures follow the WIT:
//! await async calls. Constructors and event/task registration remain synchronous.
//! Recipe and enchantment registration helpers are async, as are the typed methods on
//! [`PersistentDataHolder`]. Initialization installs the SDK's `tracing` subscriber.
//!
//! A suspended callback may overlap another invocation in the same component. Do not
//! hold locks or mutable borrows across `.await`. Callback futures need not be `Send`.
//! Dropping a future does not undo host operations that have already completed.
//!
//! ## Early Development Warning
//! This SDK is in preview. Events are borrowed host resources that handlers read and edit
//! through [`events::EventRef`].
//!

use std::sync::{Arc, OnceLock};

pub use registry::LocalBoxFuture;

include!(concat!(env!("OUT_DIR"), "/sdk.rs"));

pub mod block;
pub mod datapack;
pub mod enchantment;
mod ext;
pub mod forms;
pub mod inventory;
pub mod item;
mod keys;
pub mod logging;
pub mod mobs;
pub mod permissions;
pub mod persistent_data;
pub mod recipe;
pub mod team;

pub mod ai;
pub mod commands;
pub mod display;
pub mod events;
pub mod gametest;
mod registry;
pub mod scheduler;
pub mod worldgen;

/// The generated `pumpkin:plugin@0.3.0` guest bindings
#[allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::too_many_arguments,
    missing_docs
)]
pub mod wit {
    include!(concat!(env!("OUT_DIR"), "/wit_path.rs"));
    plugin_bindgen!(wit_bindgen::generate {
        world: "plugin",
        pub_export_macro: true,
        additional_type_attributes: {
            "pumpkin:plugin/uuid@0.3.0/uuid": [#[derive(PartialEq, Eq, Hash)]],
        },
        chainable_methods: [
            "pumpkin:plugin/command@0.3.0#command",
            "pumpkin:plugin/command@0.3.0#command-node",
            "pumpkin:plugin/text@0.3.0#text-component"
        ]
    });
}

/// Host interfaces, with the async and synchronous functions the WIT declares
pub use wit::pumpkin::plugin as host;

/// Command WIT API re-exports.
pub mod command {
    pub use crate::wit::pumpkin::plugin::command::{
        Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, CommandSuggestion,
        CommandSuggestions, ConsumedArgs, StringType, SuggestionRequest,
    };
}

pub use wit::pumpkin::plugin::{
    advancement as advancement_wit, bans, bedrock_clients, bedrock_packets, biome_registry,
    block_entity, blocks, boss_bar, chunks, command as command_wit, common,
    context::{self, MarketplaceMetadata},
    damage_types as damage_types_wit, data_components, datapack as datapack_wit,
    display as display_wit, enchantments as enchantments_wit, entity, entity_movement,
    entity_queries, entity_state, entity_statuses as entity_statuses_wit,
    entity_types::EntityType,
    event as events_wit, game_events as game_events_wit, gui, i18n, inventory as inventory_wit,
    ipc, item_stack, java_clients, java_dialogs, java_packets, living, messages, mob_control,
    operators, particles, permission, player, player_effects, players, potions as potions_wit,
    recipe as recipe_wit, scoreboard, screens as screens_wit, server, server_control,
    server_status, statistics as statistics_wit, tags, terrain, uuid, weather, whitelist, world,
    world_block_entities, world_blocks, world_effects, world_generation, world_queries,
    world_spawns, worlds,
};

// Convenience re-exports of commonly-used plugin types so plugin authors can
// name them directly (e.g. build an `ItemStack` for a GUI or `/give`).
pub use block::{BlockStateTypeExt, BlockTypeExt, IntoBlockKey};
pub use damage_types_wit::DamageType;
pub use datapack::{DatapackInfo, EnablePosition};
pub use display::{
    BillboardMode, BlockDisplayEntity, DisplayEntity, DisplayEntityExt, DisplayTransformation,
    EntityDisplayExt, InteractionEntity, ItemDisplayEntity, ItemDisplayMode, Quaternionf,
    TextAlignment, TextDisplayEntity, TextDisplayEntityExt, TransformationBuilder, Vector3f,
};
pub use enchantment::{
    AttributeModifierSlot, CustomEnchantment, CustomEnchantmentValue, Enchantment,
    EnchantmentBuilder, EnchantmentError, RegistrableEnchantment,
};
pub use entity_statuses_wit::EntityStatus;
pub use events::{EventAccessError, EventHandler, EventKind, EventRef};
pub use ext::player::{PlayerCooldownExt, PlayerEnderChestExt};
pub use game_events_wit::GameEvent;
pub use host::game_rules::{GameRule, GameRuleValue};
pub use host::world::{ChunkBuffer, GenerationPhase};
pub use inventory::{Inventory, PlayerInventory};
pub use item::{IntoItemKey, ItemStackExt};
pub use mobs::{
    Ageable, AgeableData, Cat, CatData, Creeper, CreeperData, DyeColor, Enderman, EndermanData,
    EntityCastExt, Fox, FoxData, IronGolem, IronGolemData, MobCast, MobData, Sheep, SheepData,
    Shulker, ShulkerData, Slime, SlimeData, Villager, VillagerData, VillagerProfession, Wolf,
    WolfData, Zombie, ZombieData,
};
pub use persistent_data::PersistentDataHolder;
pub use potions_wit::PotionType;
pub use recipe::{
    CookingRecipeBuilder, Ingredient, RecipeCategory, RecipeError, RegistrableRecipe,
    ShapedRecipeBuilder, ShapelessRecipeBuilder,
};
pub use screens_wit::Screen;
pub use statistics_wit::{CustomStatistic, StatisticCategory};
pub use team::{PlayerTeamExt, ScoreboardTeamExt, Team, TeamSettingsBuilder};
pub use wit::pumpkin::plugin::attributes::{Attribute, AttributeModifier, ModifierOperation};
pub use wit::pumpkin::plugin::item_stack::{ItemAttributeModifier, ItemStack};
pub use wit::pumpkin::plugin::player::{
    BedrockMinecraftVersion, BedrockPlayer, JavaMinecraftVersion, JavaPlayer, Player,
};
pub use wit::pumpkin::plugin::scoreboard::{CollisionRule, NametagVisibility, TeamSettings};
pub use wit::pumpkin::plugin::server::Dimension;
pub use wit::pumpkin::plugin::world::{
    Block, BlockDirection, BlockState, BlockStateInfo, Flammable, LivingEntity, Mob, PathNodeType,
    RayTraceBlockResult, RayTraceEntityResult, World, WorldBorder,
};
pub use worldgen::{ChunkGenerator, GeneratorManager, register_chunk_generator};

/// Advancement WIT API re-exports.
pub mod advancement {
    sdk_exports!(advancement);
}

/// Java dialog WIT API re-exports.
pub mod java_dialog {
    sdk_exports!(java_dialogs);
}

// The types most plugins name directly
pub use host::{
    context::Context,
    event::{Event, EventPriority, EventType},
    ipc::{IpcMessage, PluginId},
    text::{self, TextComponent},
    world::Entity,
};

/// The result type used by plugin callbacks
pub type Result<T, E = String> = core::result::Result<T, E>;

pub use wit::exports::pumpkin::plugin::metadata::PluginMetadata;

/// The entry point of a plugin
///
/// Implement it on one type and hand that type to [`register_plugin!`]; the host creates it once
/// and then drives it through [`on_load`](Self::on_load), the callbacks and [`on_unload`](Self::on_unload)
///
/// Only [`new`](Self::new) and [`metadata`](Self::metadata) are required
#[allow(
    async_fn_in_trait,
    unused_variables,
    reason = "guest futures are intentionally not Send and defaults ignore their arguments"
)]
pub trait Plugin: Send + Sync + 'static {
    /// Creates the plugin
    ///
    /// The host calls this once from the synchronous `init-plugin` export for bootstrap wiring
    /// The [`Context`] and awaitable setup belong in [`on_load`](Self::on_load)
    fn new() -> Self
    where
        Self: Sized;

    /// Returns a pure snapshot of the plugin metadata
    ///
    /// The host reads this once, right after `init-plugin`; it is a synchronous export that
    /// returns by value, so it must not call host imports
    fn metadata(&self) -> PluginMetadata;

    /// Called when the plugin is loaded
    ///
    /// This is where handlers are registered, through the [`Context`] for events, commands and
    /// permissions and through the [`scheduler`], [`ai`] and [`worldgen`] modules for the rest
    ///
    /// # Errors
    ///
    /// An error fails the load: the host reports it as an initialization failure, calls
    /// [`on_unload`](Self::on_unload) and discards the plugin
    async fn on_load(&self, context: Context) -> Result<()> {
        Ok(())
    }

    /// Called before the plugin goes away
    ///
    /// The host also calls this after a failed [`on_load`](Self::on_load), so it has to cope with
    /// registrations that are only partly done
    ///
    /// # Errors
    ///
    /// The host ignores the result at every call site, so an error here is dropped
    async fn on_unload(&self, context: Context) -> Result<()> {
        Ok(())
    }

    /// Called when another plugin sends this one a message with [`host::ipc::send`]
    ///
    /// `sender` is the name of the sending plugin, and the sender awaits the reply; the default
    /// rejects every message
    ///
    /// # Errors
    ///
    /// The error string reaches the sender as the inner `Err` of its `send` call
    async fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<IpcMessage, String> {
        Err("this plugin cannot receive messages".to_string())
    }
}

trait ErasedPlugin: Send + Sync {
    fn metadata(&self) -> PluginMetadata;
    fn on_load(&self, context: Context) -> LocalBoxFuture<'_, Result<()>>;
    fn on_unload(&self, context: Context) -> LocalBoxFuture<'_, Result<()>>;
    fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> LocalBoxFuture<'_, Result<IpcMessage, String>>;
}

impl<P: Plugin> ErasedPlugin for P {
    fn metadata(&self) -> PluginMetadata {
        Plugin::metadata(self)
    }

    fn on_load(&self, context: Context) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(Plugin::on_load(self, context))
    }

    fn on_unload(&self, context: Context) -> LocalBoxFuture<'_, Result<()>> {
        Box::pin(Plugin::on_unload(self, context))
    }

    fn handle_ipc_message(
        &self,
        sender: PluginId,
        message: IpcMessage,
    ) -> LocalBoxFuture<'_, Result<IpcMessage, String>> {
        Box::pin(Plugin::handle_ipc_message(self, sender, message))
    }
}

static PLUGIN: OnceLock<Arc<dyn ErasedPlugin>> = OnceLock::new();

// The plugin is cloned out of the cell, so no borrow of the cell outlives the lookup
fn plugin() -> Arc<dyn ErasedPlugin> {
    #[allow(
        clippy::expect_used,
        reason = "the host calls init-plugin before any callback"
    )]
    PLUGIN
        .get()
        .cloned()
        .expect("init-plugin must run before other plugin callbacks")
}

/// The functions [`register_plugin!`] forwards every export to, not part of the public API
///
/// Each one is a thin hop into a table in this crate; keeping them here instead of in the macro
/// means the logic is compiled once and the expansion stays easy to read
#[doc(hidden)]
pub mod runtime {
    use super::{
        Arc, Context, IpcMessage, PLUGIN, Plugin, PluginId, PluginMetadata, Result, plugin,
    };
    pub use crate::gametest::{
        invoke_async_test, invoke_block_predicate, invoke_entity_predicate, invoke_test,
        invoke_void,
    };
    pub use crate::{
        ai::{
            can_start as handle_ai_goal_can_start,
            should_continue as handle_ai_goal_should_continue, start as handle_ai_goal_start,
            stop as handle_ai_goal_stop, tick as handle_ai_goal_tick,
        },
        commands::{
            dispatch_command as handle_command, dispatch_suggestion as handle_command_suggestion,
        },
        events::dispatch as handle_event,
        scheduler::dispatch as handle_task,
        worldgen::dispatch as handle_generate_phase,
    };

    pub struct Component<P>(std::marker::PhantomData<P>);

    // Only initialization needs the concrete plugin type. The remaining exports
    // delegate to the SDK runtime using the name and signature from the world.
    macro_rules! dispatch {
        (init_plugin()) => { init_plugin::<P>() };
        ($method:ident($($arg:expr),*)) => { $method($($arg),*) };
    }

    impl<P: Plugin> crate::wit::Guest for Component<P> {
        sdk_guest_methods!();
    }

    impl<P: Plugin> crate::wit::exports::pumpkin::plugin::metadata::Guest for Component<P> {
        fn get_metadata() -> crate::wit::exports::pumpkin::plugin::metadata::PluginMetadata {
            crate::runtime::metadata()
        }
    }

    impl<P: Plugin> crate::wit::exports::pumpkin::plugin::gametest_callbacks::Guest for Component<P> {
        fn invoke_void(callback: crate::gametest::VoidCallbackId) {
            crate::runtime::invoke_void(&callback);
        }

        fn invoke_test(callback: crate::gametest::TestCallbackId, test: crate::gametest::Test) {
            crate::runtime::invoke_test(&callback, test);
        }

        async fn invoke_async_test(
            callback: crate::gametest::AsyncTestCallbackId,
            test: crate::gametest::Test,
        ) {
            crate::runtime::invoke_async_test(&callback, test).await;
        }

        fn invoke_block_predicate(
            callback: crate::gametest::BlockPredicateCallbackId,
            permutation: crate::gametest::BlockPermutation,
        ) -> bool {
            crate::runtime::invoke_block_predicate(&callback, permutation)
        }

        fn invoke_entity_predicate(
            callback: crate::gametest::EntityPredicateCallbackId,
            entity: &crate::host::world::Entity,
        ) -> bool {
            crate::runtime::invoke_entity_predicate(&callback, entity)
        }
    }

    pub fn init_plugin<P: Plugin>() {
        let _ = tracing::subscriber::set_global_default(crate::logging::WitSubscriber::new());
        PLUGIN.get_or_init(|| Arc::new(P::new()));
    }

    #[must_use]
    pub fn metadata() -> PluginMetadata {
        plugin().metadata()
    }

    pub async fn on_load(context: Context) -> Result<()> {
        plugin().on_load(context).await
    }

    pub async fn on_unload(context: Context) -> Result<()> {
        plugin().on_unload(context).await
    }

    pub async fn handle_ipc_message(
        sender: PluginId,
        message: IpcMessage,
    ) -> Result<IpcMessage, String> {
        plugin().handle_ipc_message(sender, message).await
    }
}

/// Runtime glue used by [`register_plugin!`] on native (`cdylib`) targets to bridge
/// `wit-bindgen`'s Rust-level `register_import_resolver` and `cabi_realloc` to the host loader
#[cfg(not(target_family = "wasm"))]
#[doc(hidden)]
pub mod native_wit_rt {
    use core::ptr::NonNull;

    struct SendPtr(*mut ());

    // SAFETY: The host passes a thread-safe context pointer (or null) alongside a `'static`
    // resolver function pointer whose lifetime spans the loaded dynamic library.
    unsafe impl Send for SendPtr {}
    // SAFETY: Same as `Send`; the host resolver is required to be safe to invoke concurrently.
    unsafe impl Sync for SendPtr {}

    pub unsafe fn cabi_realloc(
        old_ptr: *mut u8,
        old_len: usize,
        align: usize,
        new_len: usize,
    ) -> *mut u8 {
        // SAFETY: forwards the host's allocation request unchanged to wit-bindgen's allocator.
        unsafe { wit_bindgen::rt::cabi_realloc(old_ptr, old_len, align, new_len) }
    }

    pub unsafe fn set_import_resolver(
        resolver: unsafe extern "C" fn(*mut (), *const u8, usize, *const u8, usize) -> *mut (),
        ctx: *mut (),
    ) {
        let ctx = SendPtr(ctx);
        // SAFETY: the resolver and context stay valid for the lifetime of the loaded library.
        unsafe {
            wit_bindgen::rt::register_import_resolver(move |module, name| {
                let ctx = &ctx;
                let ptr = resolver(
                    ctx.0,
                    module.as_ptr(),
                    module.len(),
                    name.as_ptr(),
                    name.len(),
                );
                NonNull::new(ptr)
            });
        }
    }
}

/// Registers a type as the plugin and exports the plugin world from the final component
///
/// Call it once, at the top level of the plugin crate, with a type that implements [`Plugin`]
///
/// # Why this is a macro
///
/// The SDK implements the guest traits once for a generic component. This macro
/// selects the concrete plugin and exports its symbols from the final crate.
///
/// ```rust,ignore
/// register_plugin!(MyPlugin);
/// ```
#[macro_export]
macro_rules! register_plugin {
    ($plugin_type:ty) => {
        const _: () = {
            type PumpkinPluginComponent = $crate::runtime::Component<$plugin_type>;

    $crate::wit::export!(PumpkinPluginComponent with_types_in $crate::wit);

            #[cfg(not(target_family = "wasm"))]
            #[unsafe(export_name = "__pumpkin_native_wit_cabi_realloc")]
            pub unsafe extern "C" fn __pumpkin_native_wit_cabi_realloc(
                old_ptr: *mut u8,
                old_len: usize,
                align: usize,
                new_len: usize,
            ) -> *mut u8 {
                unsafe { $crate::native_wit_rt::cabi_realloc(old_ptr, old_len, align, new_len) }
            }

            #[cfg(not(target_family = "wasm"))]
            #[unsafe(export_name = "__pumpkin_native_wit_set_import_resolver")]
            pub unsafe extern "C" fn __pumpkin_native_wit_set_import_resolver(
                resolver: unsafe extern "C" fn(
                    *mut (),
                    *const u8,
                    usize,
                    *const u8,
                    usize,
                ) -> *mut (),
                ctx: *mut (),
            ) {
                unsafe { $crate::native_wit_rt::set_import_resolver(resolver, ctx) };
            }
        };
    };
}
