//! Test fixture compiled to a component by `tests/component.rs`, not a distributable plugin

// The component exports only link on wasm, so on native targets this example is empty
#![cfg(target_family = "wasm")]

use pumpkin_plugin_api::{
    Context, EventPriority, Plugin, PluginMetadata, Result,
    ai::{AiGoal, register_ai_goal},
    commands::{CommandHandler, CommandSuggestionHandler},
    events::{EventHandler, EventRef, PlayerChatEvent},
    gametest::{register_async_test, register_entity_predicate, register_void_callback},
    host::{
        command::{
            Command, CommandError, CommandNode, CommandSender, CommandSuggestion,
            CommandSuggestions, ConsumedArgs, SuggestionRequest,
        },
        ipc, scheduler,
        world::{ChunkBuffer, Entity},
    },
    register_plugin,
    scheduler::{schedule_delayed_task, schedule_repeating_task},
    worldgen::{ChunkGenerator, register_chunk_generator},
};

struct Fixture;

struct ChatGuard;

impl EventHandler<PlayerChatEvent> for ChatGuard {
    async fn handle(&self, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(mut chat) = event.get() else {
            return;
        };
        // has_permission is an async import, so the handler suspends here
        if !chat.player.has_permission("fixture.chat".to_string()).await {
            chat.cancelled = true;
            let _ = event.set(chat);
        }
    }
}

struct Ping;

impl CommandHandler for Ping {
    async fn handle(
        &self,
        sender: CommandSender,
        _args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        Ok(i32::from(
            sender.has_permission("fixture.ping".to_string()).await,
        ))
    }
}

struct Suggest;

impl CommandSuggestionHandler for Suggest {
    async fn suggest(
        &self,
        _sender: CommandSender,
        request: SuggestionRequest,
    ) -> CommandSuggestions {
        CommandSuggestions {
            start: request.start,
            length: request.remaining.len() as u32,
            values: vec![CommandSuggestion {
                value: "fixture".into(),
                tooltip: None,
            }],
        }
    }
}

struct NotDisplay;

impl AiGoal for NotDisplay {
    async fn can_start(&self, entity: Entity) -> bool {
        // A failed cast leaves the original entity available for another cast
        entity.as_display().is_none() && entity.as_interaction().is_none()
    }

    async fn start(&self, _entity: Entity) {
        scheduler::cancel(101);
    }
    async fn tick(&self, _entity: Entity) {
        scheduler::cancel(102);
    }
    async fn stop(&self, _entity: Entity) {
        scheduler::cancel(103);
    }
}

struct Flat;

impl ChunkGenerator for Flat {
    async fn generate_surface(&self, chunk: ChunkBuffer) {
        chunk.fill_layer(chunk.min_y(), 1);
    }
}

impl Plugin for Fixture {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "fixture".into(),
            version: "0.0.0".into(),
            authors: Vec::new(),
            description: "pumpkin-plugin-api test fixture".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        use pumpkin_plugin_api::{
            ItemStack, ItemStackExt, PlayerCooldownExt, PlayerEnderChestExt, TextComponent,
            enchantment::EnchantmentBuilder, recipe::ShapedRecipeBuilder,
        };
        context.register_event_handler::<PlayerChatEvent, _>(
            ChatGuard,
            EventPriority::Normal,
            true,
        );
        let ping = Command::new(&["ping".to_string()], "replies when allowed").execute(Ping);
        let node = CommandNode::literal("complete").suggest(Suggest);
        context
            .register_command(ping.then(node), "fixture.ping".to_string())
            .await;
        let player =
            pumpkin_plugin_api::players::by_name("fixture").ok_or("missing fixture player")?;
        assert!(player.has_permission("fixture.sdk".into()).await);
        assert_eq!(player.cooldown_ticks("minecraft:diamond"), Some(12));
        assert_eq!(player.get_cooldown_ticks("diamond"), Some(12));
        player
            .set_all_ender_chest_items([Some(ItemStack::new("minecraft:diamond", 2))])
            .await;
        player.set_all_ender_chest_items([]).await;
        player
            .set_all_ender_chest_items(std::iter::repeat_with(|| None).take(30))
            .await;
        ShapedRecipeBuilder::new("fixture:diamond", ItemStack::of("diamond", 2))
            .pattern(["   ", " D ", " D "])
            .key('D', "diamond")
            .register()
            .await
            .map_err(|error| error.to_string())?;
        EnchantmentBuilder::new("fixture:test", TextComponent::text("Test"))
            .register()
            .await
            .map_err(|error| error.to_string())?;
        tracing::info!("fixture loaded");
        register_ai_goal(NotDisplay);
        register_entity_predicate(Entity::is_on_ground);
        register_chunk_generator(Flat);
        register_void_callback(|| {});
        register_async_test(move |test| async move {
            let _ = test.tick_limit();
        });
        let message = std::cell::Cell::new("fixture task ran".to_string());
        schedule_delayed_task(20, move || async move {
            pumpkin_plugin_api::messages::broadcast(
                &TextComponent::text(&message.into_inner()),
                &TextComponent::text("Server"),
            )
            .await;
        });
        schedule_repeating_task(20, 40, || async move {
            pumpkin_plugin_api::messages::broadcast(
                &TextComponent::text("fixture repeating task ran"),
                &TextComponent::text("Server"),
            )
            .await;
        });
        Ok(())
    }

    async fn on_unload(&self, _context: Context) -> Result<()> {
        scheduler::cancel(77);
        Ok(())
    }

    async fn handle_ipc_message(
        &self,
        sender: ipc::PluginId,
        message: ipc::IpcMessage,
    ) -> Result<ipc::IpcMessage> {
        if sender == "helpers" {
            use pumpkin_plugin_api::{
                IntoBlockKey, IntoItemKey, ItemStack, ItemStackExt, PersistentDataHolder,
                TextComponent, TransformationBuilder,
                enchantment::EnchantmentBuilder,
                forms::{FormResponse, SimpleFormBuilder},
                recipe::{Ingredient, ShapedRecipeBuilder},
            };
            let item = ItemStack::of("diamond", 2);
            assert!(item.matches_item("diamond").await);
            assert_eq!("diamond".into_item_key(), "minecraft:diamond");
            assert_eq!("custom:item".into_item_key(), "custom:item");
            assert_eq!("stone".into_block_key(), "minecraft:stone");
            assert_eq!("custom:block".into_block_key(), "custom:block");
            item.set_string("fixture", "owner", "guest").await;
            assert_eq!(
                item.get_string("fixture", "owner").await.as_deref(),
                Some("guest")
            );
            assert!(
                ShapedRecipeBuilder::new("fixture:invalid", item)
                    .pattern(["DD"])
                    .key('D', "minecraft:diamond")
                    .validate()
                    .is_ok()
            );
            assert_eq!(
                Ingredient::tag("planks"),
                Ingredient::Tag("minecraft:planks".into())
            );
            assert_eq!(
                Ingredient::from("custom:ruby"),
                Ingredient::Item("custom:ruby".into())
            );
            assert_eq!(
                Ingredient::from("#logs"),
                Ingredient::Tag("minecraft:logs".into())
            );
            assert_eq!(
                Ingredient::from("#minecraft:planks"),
                Ingredient::Tag("minecraft:planks".into())
            );
            assert_eq!(
                Ingredient::from(["coal", "charcoal"]),
                Ingredient::OneOf(vec!["minecraft:coal".into(), "minecraft:charcoal".into()])
            );
            assert!(
                EnchantmentBuilder::new("", TextComponent::text("Invalid"))
                    .validate()
                    .is_err()
            );
            let _form =
                SimpleFormBuilder::new(TextComponent::text("Title"), TextComponent::text("Body"))
                    .button(TextComponent::text("OK"), None)
                    .build();
            assert!(matches!(
                FormResponse::parse(Some("0".into())),
                FormResponse::Simple(0)
            ));
            assert_eq!(
                TransformationBuilder::new()
                    .uniform_scale(2.0)
                    .build()
                    .scale
                    .x,
                2.0
            );
            check_cancelled_tasks()?;
            return Ok(b"helpers passed".to_vec());
        }
        // The cancellation import is synchronous. Sending a message can suspend.
        scheduler::cancel(0);
        ipc::send(sender, message)
            .await
            .map_err(|()| "ipc send failed".to_string())?
    }
}

fn check_cancelled_tasks() -> Result<()> {
    use std::sync::Arc;
    let captured = Arc::new(());
    let delayed = Arc::downgrade(&captured);
    let task = schedule_delayed_task(20, move || async move {
        drop(captured);
    });
    pumpkin_plugin_api::scheduler::cancel_task(task);
    if delayed.upgrade().is_some() {
        return Err("cancelled delayed task retains its closure".into());
    }

    let captured = Arc::new(());
    let repeating = Arc::downgrade(&captured);
    let task = schedule_repeating_task(20, 40, move || {
        let captured = Arc::clone(&captured);
        async move { drop(captured) }
    });
    pumpkin_plugin_api::scheduler::cancel_task(task);
    if repeating.upgrade().is_some() {
        return Err("cancelled repeating task retains its closure".into());
    }
    Ok(())
}

register_plugin!(Fixture);

// Compile both extension traits and generated methods with their public call syntax.
pub async fn check_helpers(
    entity: &Entity,
    player: &pumpkin_plugin_api::host::player::Player,
    tree: &pumpkin_plugin_api::common::NbtTree,
) {
    use pumpkin_plugin_api::{PersistentDataHolder, PlayerCooldownExt};
    entity.set_custom_data("fixture", "data", tree);
    PersistentDataHolder::set_custom_data(entity, "fixture", "data", tree).await;
    entity.set_string("fixture", "data", "value").await;
    player.set_cooldown("stone", 2);
    let _: bool = player.has_cooldown("stone");
    let _: Option<pumpkin_plugin_api::host::display::DisplayEntity> = entity.as_display();
}
