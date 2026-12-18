use crate::{HostContext, HostResult, inventory::InventoryProvider};
use pumpkin_core::{
    block::entities::{self, sign::SignText as NativeText},
    world::World,
};
use pumpkin_macros::api;
use ref_cast::RefCast;
use std::sync::{Arc, atomic::Ordering};

#[api(import = "common", name = "block-pos")]
pub type BlockPos = pumpkin_util::math::position::BlockPos;
#[api(import = "common", name = "nbt-tree")]
pub type NbtInput = crate::item_stack::NbtInput;
#[api(import = "common", name = "nbt-tree")]
pub type NbtOutput = crate::item_stack::NbtOutput;
#[api(import = "block-entity")]
pub type DyeColor = entities::sign::DyeColor;

#[api]
pub struct SignText {
    /// Reads return component JSON. Writes treat the first four lines as literal text.
    pub messages: Vec<String>,
    pub color: DyeColor,
    pub has_glowing_text: bool,
}

impl From<&NativeText> for SignText {
    fn from(text: &NativeText) -> Self {
        Self {
            messages: text
                .get_messages(false)
                .into_iter()
                .map(String::from)
                .collect(),
            color: text.get_color(),
            has_glowing_text: text.has_glowing_text(),
        }
    }
}

#[api(resource = "inventory")]
pub type Inventory = InventoryProvider;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;

#[repr(transparent)]
#[derive(RefCast)]
pub struct BlockEntity(pub Arc<dyn entities::BlockEntity>);

impl<'a> From<&'a Arc<dyn entities::BlockEntity>> for &'a BlockEntity {
    fn from(entity: &'a Arc<dyn entities::BlockEntity>) -> Self {
        BlockEntity::ref_cast(entity)
    }
}

impl BlockEntity {
    // A position can refer to different entities across dimensions or after replacement.
    fn with_world<T>(
        &self,
        ctx: &HostContext<'_>,
        action: impl FnOnce(&World, &BlockPos) -> T,
    ) -> Option<T> {
        let pos = self.get_position();
        for world in ctx.server?.worlds.load().iter() {
            let Some(chunk) = world.block_entities.get(&pos.chunk_position()) else {
                continue;
            };
            if chunk
                .get(&pos)
                .is_some_and(|current| Arc::ptr_eq(current, &self.0))
            {
                return Some(action(world, &pos));
            }
        }
        None
    }
}

#[api(resource = "block-entity", mapped)]
impl BlockEntity {
    /// Namespaced identifier of the block entity type.
    #[must_use]
    pub fn resource_location(&self) -> String {
        self.0.resource_location().to_owned()
    }

    #[must_use]
    pub fn get_position(&self) -> BlockPos {
        self.0.get_position()
    }

    /// Numeric registry ID of the type, shared by all instances of that type.
    #[must_use]
    pub fn get_id(&self) -> u32 {
        self.0.get_id()
    }

    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.0.is_dirty()
    }

    pub fn clear_dirty(&self) {
        self.0.clear_dirty();
    }

    /// Stores a namespaced value only while this exact block entity is loaded.
    /// Malformed NBT traps without modifying the previous value.
    pub fn set_custom_data(
        &self,
        ctx: &HostContext<'_>,
        namespace: &str,
        key: &str,
        value: NbtInput,
    ) -> HostResult<(), String> {
        let tag = value?;
        self.with_world(ctx, |world, pos| {
            world.set_block_entity_custom_data(pos, namespace, key, tag);
        });
        Ok(())
    }

    /// Returns none for a missing key or an unloaded or replaced block entity.
    #[must_use]
    pub fn get_custom_data(
        &self,
        ctx: &HostContext<'_>,
        namespace: &str,
        key: &str,
    ) -> Option<NbtOutput> {
        self.with_world(ctx, |world, pos| {
            world.get_block_entity_custom_data(pos, namespace, key)
        })
        .flatten()
    }

    /// Removes only this instance's value. Stale handles have no effect.
    pub fn remove_custom_data(&self, ctx: &HostContext<'_>, namespace: &str, key: &str) {
        self.with_world(ctx, |world, pos| {
            world.remove_block_entity_custom_data(pos, namespace, key);
        });
    }

    #[must_use]
    pub fn has_custom_data(&self, ctx: &HostContext<'_>, namespace: &str, key: &str) -> bool {
        self.with_world(ctx, |world, pos| {
            world.has_block_entity_custom_data(pos, namespace, key)
        })
        .unwrap_or(false)
    }
}

#[derive(Clone)]
pub struct Container {
    pub provider: Arc<dyn entities::BlockEntity>,
    pub inventory: Arc<dyn pumpkin_inventory::Inventory>,
}
#[repr(transparent)]
#[derive(RefCast)]
pub struct ContainerBlockEntity(pub Container);

impl<'a> From<&'a Container> for &'a ContainerBlockEntity {
    fn from(entity: &'a Container) -> Self {
        ContainerBlockEntity::ref_cast(entity)
    }
}

impl ContainerBlockEntity {
    fn inventory(&self) -> crate::inventory::Inventory {
        crate::inventory::Inventory(self.get_inventory())
    }
}

#[api(resource = "container-block-entity", mapped)]
impl ContainerBlockEntity {
    #[must_use]
    pub fn get_block_entity(&self) -> BlockEntity {
        BlockEntity(self.0.provider.clone())
    }

    /// Returns a live view of the same slots.
    #[must_use]
    pub fn get_inventory(&self) -> Inventory {
        InventoryProvider::Generic(self.0.inventory.clone())
    }

    #[must_use]
    pub fn get_size(&self) -> u32 {
        self.inventory().get_size()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.inventory().is_empty()
    }

    /// Returns a snapshot, or none for an empty or out-of-range slot.
    #[must_use]
    pub fn get_stack(&self, slot: u32) -> Option<ItemStack> {
        self.inventory().get_item(slot)
    }

    /// Consumes the stack even for an invalid slot. None clears the slot.
    pub async fn set_stack(&self, slot: u32, stack: Option<ItemStack>) {
        self.inventory().set_item(slot, stack).await;
    }

    /// Empties the slot and transfers its previous contents to the caller.
    #[must_use]
    pub fn remove_stack(&self, slot: u32) -> Option<ItemStack> {
        self.inventory().remove_item(slot)
    }

    pub fn clear(&self) {
        self.inventory().clear();
    }
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct CommandBlockEntity(pub Arc<entities::command_block::CommandBlockEntity>);

impl<'a> From<&'a Arc<entities::command_block::CommandBlockEntity>> for &'a CommandBlockEntity {
    fn from(entity: &'a Arc<entities::command_block::CommandBlockEntity>) -> Self {
        CommandBlockEntity::ref_cast(entity)
    }
}

#[api(resource = "command-block-entity", mapped)]
impl CommandBlockEntity {
    #[must_use]
    pub fn get_block_entity(&self) -> BlockEntity {
        BlockEntity(self.0.clone())
    }

    #[must_use]
    pub fn last_output(&self) -> String {
        self.0
            .last_output
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    #[must_use]
    pub fn track_output(&self) -> bool {
        self.0.track_output.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn success_count(&self) -> u32 {
        self.0.success_count.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn command(&self) -> String {
        self.0
            .command
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    #[must_use]
    pub fn auto(&self) -> bool {
        self.0.auto.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn condition_met(&self) -> bool {
        self.0.condition_met.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn powered(&self) -> bool {
        self.0.powered.load(Ordering::Relaxed)
    }
}

fn update_text(target: &NativeText, text: SignText) {
    target.set_has_glowing_text(text.has_glowing_text);
    target.set_color(text.color);
    // Replace each view as a unit so readers never see a mixture of old and new lines.
    let mut messages = text.messages.into_iter();
    let lines = std::array::from_fn(|_| {
        pumpkin_util::text::TextComponent::text(messages.next().unwrap_or_default())
            .to_json_for_version(&pumpkin_data::packet::CURRENT_MC_VERSION)
            .into_boxed_str()
    });
    target
        .messages
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone_from(&lines);
    *target
        .filtered_messages
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = lines;
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct SignBlockEntity(pub Arc<entities::sign::SignBlockEntity>);

impl<'a> From<&'a Arc<entities::sign::SignBlockEntity>> for &'a SignBlockEntity {
    fn from(entity: &'a Arc<entities::sign::SignBlockEntity>) -> Self {
        SignBlockEntity::ref_cast(entity)
    }
}

#[api(resource = "sign-block-entity", mapped)]
impl SignBlockEntity {
    #[must_use]
    pub fn get_block_entity(&self) -> BlockEntity {
        BlockEntity(self.0.clone())
    }

    #[must_use]
    pub fn get_front_text(&self) -> SignText {
        (&self.0.front_text).into()
    }

    /// Replaces all four front lines. Missing lines are cleared and extra lines ignored.
    pub fn set_front_text(&self, text: SignText) {
        update_text(&self.0.front_text, text);
    }

    #[must_use]
    pub fn get_back_text(&self) -> SignText {
        (&self.0.back_text).into()
    }

    /// Replaces all four back lines without changing the front.
    pub fn set_back_text(&self, text: SignText) {
        update_text(&self.0.back_text, text);
    }

    #[must_use]
    pub fn is_waxed(&self) -> bool {
        self.0.is_waxed.load(Ordering::Relaxed)
    }

    pub fn set_waxed(&self, waxed: bool) {
        self.0.is_waxed.store(waxed, Ordering::Relaxed);
    }
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct HangingSignBlockEntity(pub Arc<entities::hanging_sign::HangingSignBlockEntity>);

impl<'a> From<&'a Arc<entities::hanging_sign::HangingSignBlockEntity>>
    for &'a HangingSignBlockEntity
{
    fn from(entity: &'a Arc<entities::hanging_sign::HangingSignBlockEntity>) -> Self {
        HangingSignBlockEntity::ref_cast(entity)
    }
}

#[api(resource = "hanging-sign-block-entity", mapped)]
impl HangingSignBlockEntity {
    #[must_use]
    pub fn get_block_entity(&self) -> BlockEntity {
        BlockEntity(self.0.clone())
    }

    #[must_use]
    pub fn get_front_text(&self) -> SignText {
        (&self.0.front_text).into()
    }

    /// Replaces all four front lines. Missing lines are cleared and extra lines ignored.
    pub fn set_front_text(&self, text: SignText) {
        update_text(&self.0.front_text, text);
    }

    #[must_use]
    pub fn get_back_text(&self) -> SignText {
        (&self.0.back_text).into()
    }

    /// Replaces all four back lines without changing the front.
    pub fn set_back_text(&self, text: SignText) {
        update_text(&self.0.back_text, text);
    }

    #[must_use]
    pub fn is_waxed(&self) -> bool {
        self.0.is_waxed.load(Ordering::Relaxed)
    }

    pub fn set_waxed(&self, waxed: bool) {
        self.0.is_waxed.store(waxed, Ordering::Relaxed);
    }
}
