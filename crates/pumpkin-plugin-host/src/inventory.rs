use pumpkin_core::entity::player::Player;
use pumpkin_data::item_stack::ItemStack as Stack;
use pumpkin_inventory::{
    Clearable, Inventory as Storage, player::player_inventory::PlayerInventory as Slots,
};
use pumpkin_macros::api;
use pumpkin_protocol::{
    codec::item_stack_seralizer::ItemStackSerializer,
    java::client::play::{CSetContainerSlot, CSetCursorItem, CSetPlayerInventory},
};
use ref_cast::RefCast;
use std::sync::Arc;
use tokio::sync::Mutex;

pub const API_SINCE: &str = "0.1.0";

#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "common", name = "hand", structural)]
pub type Hand = pumpkin_util::Hand;

#[derive(Clone)]
pub enum InventoryProvider {
    Generic(Arc<dyn Storage>),
    PlayerMain(Arc<Player>),
    PlayerEnderChest(Arc<Player>),
}

#[repr(transparent)]
#[derive(RefCast)]
pub struct Inventory(pub InventoryProvider);

impl<'a> From<&'a InventoryProvider> for &'a Inventory {
    fn from(provider: &'a InventoryProvider) -> Self {
        Inventory::ref_cast(provider)
    }
}

fn snapshot(stack: Stack) -> Option<ItemStack> {
    (!stack.is_empty()).then(|| Arc::new(Mutex::new(stack)))
}

async fn unpack(item: Option<ItemStack>) -> Stack {
    match item {
        Some(item) => item.lock().await.clone(),
        None => Stack::EMPTY.clone(),
    }
}

fn matches_id(stack: &Stack, id: &str) -> bool {
    let key = stack.item.registry_key;
    !stack.is_empty()
        && key.strip_prefix("minecraft:").unwrap_or(key)
            == id.strip_prefix("minecraft:").unwrap_or(id)
}

impl Inventory {
    fn size(&self) -> usize {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.size(),
            InventoryProvider::PlayerMain(_) => Slots::MAIN_SIZE,
            InventoryProvider::PlayerEnderChest(player) => player.ender_chest_inventory().size(),
        }
    }

    fn stack(&self, slot: usize) -> Stack {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.get_stack(slot),
            InventoryProvider::PlayerMain(player) => player.inventory().get_stack(slot),
            InventoryProvider::PlayerEnderChest(player) => {
                player.ender_chest_inventory().get_stack(slot)
            }
        }
    }

    fn set(&self, slot: usize, stack: Stack) {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.set_stack(slot, stack),
            InventoryProvider::PlayerMain(player) => {
                player.inventory().set_stack(slot, stack.clone());
                player.sync_hand_slot(slot, stack);
            }
            InventoryProvider::PlayerEnderChest(player) => {
                player.ender_chest_inventory().set_stack(slot, stack);
                player.sync_inventory_to_client();
            }
        }
    }

    fn stacks(&self) -> impl DoubleEndedIterator<Item = (usize, Stack)> {
        (0..self.size()).map(|slot| (slot, self.stack(slot)))
    }

    fn insert(&self, mut stack: Stack, priority: &[usize]) -> Option<Stack> {
        if stack.is_empty() {
            return None;
        }
        let limit = stack.get_max_stack_size().min(self.get_max_stack_size());
        if limit > 1 && stack.get_damage() == 0 {
            // A player gift may merge into an occupied offhand but never fills an empty one.
            for slot in priority.iter().copied().chain(0..self.size()) {
                let mut existing = self.stack(slot);
                if !existing.is_empty()
                    && existing.item_count < limit
                    && existing.are_items_and_components_equal(&stack)
                {
                    let transfer = stack.item_count.min(limit - existing.item_count);
                    existing.increment(transfer);
                    stack.decrement(transfer);
                    self.set(slot, existing);
                    if stack.is_empty() {
                        return None;
                    }
                }
            }
        }
        for (slot, existing) in self.stacks() {
            if existing.is_empty() && limit > 0 {
                self.set(slot, stack.split(stack.item_count.min(limit)));
                if stack.is_empty() {
                    return None;
                }
            }
        }
        Some(stack)
    }

    fn remove_where(&self, mut amount: u32, matches: impl Fn(&Stack) -> bool) -> u32 {
        for (slot, mut stack) in self.stacks() {
            if amount == 0 {
                break;
            }
            if !stack.is_empty() && matches(&stack) {
                let take = amount.min(u32::from(stack.item_count));
                stack.decrement(take as u8);
                amount -= take;
                self.set(
                    slot,
                    if stack.is_empty() {
                        Stack::EMPTY.clone()
                    } else {
                        stack
                    },
                );
            }
        }
        amount
    }

    fn clear_storage(&self) {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.clear(),
            InventoryProvider::PlayerEnderChest(player) => {
                player.ender_chest_inventory().clear();
                player.sync_inventory_to_client();
            }
            InventoryProvider::PlayerMain(player) => {
                let inv = player.inventory();
                let empty = ItemStackSerializer::from(Stack::EMPTY.clone());
                for slot in 0..Slots::MAIN_SIZE {
                    inv.set_stack(slot, Stack::EMPTY.clone());
                    player.try_send_slot_set_packet(&CSetPlayerInventory::new(
                        (slot as i32).into(),
                        &empty,
                    ));
                }
                player.sync_hand_slot(usize::from(inv.get_selected_slot()), Stack::EMPTY.clone());
            }
        }
    }
}

#[api(resource = "inventory", mapped)]
impl Inventory {
    /// Returns the number of storage slots. Player armor and offhand are excluded.
    #[must_use]
    pub fn get_size(&self) -> u32 {
        self.size() as u32
    }

    /// Returns whether all storage slots are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.is_empty(),
            _ => self.stacks().all(|(_, s)| s.is_empty()),
        }
    }

    /// Returns an independent stack, or none for an empty or out-of-range slot.
    #[must_use]
    pub fn get_item(&self, slot: u32) -> Option<ItemStack> {
        if slot as usize >= self.size() {
            return None;
        }
        snapshot(self.stack(slot as usize))
    }

    /// Consumes the stack and replaces the slot. None clears it. Invalid slots are ignored.
    pub async fn set_item(&self, slot: u32, item: Option<ItemStack>) {
        if (slot as usize) < self.size() {
            self.set(slot as usize, unpack(item).await);
        }
    }

    /// Empties a slot and returns its previous stack, if any.
    #[api(blocking)]
    #[must_use]
    pub fn remove_item(&self, slot: u32) -> Option<ItemStack> {
        let slot = slot as usize;
        if slot >= self.size() {
            return None;
        }
        let stack = match &self.0 {
            InventoryProvider::Generic(inv) => inv.remove_stack(slot),
            InventoryProvider::PlayerMain(player) => {
                let stack = player.inventory().remove_stack(slot);
                player.sync_hand_slot(slot, Stack::EMPTY.clone());
                stack
            }
            InventoryProvider::PlayerEnderChest(player) => {
                let stack = player.ender_chest_inventory().remove_stack(slot);
                player.sync_inventory_to_client();
                stack
            }
        };
        snapshot(stack)
    }

    /// Clears every storage slot, leaving armor and offhand untouched.
    #[api(blocking)]
    pub fn clear(&self) {
        self.clear_storage();
    }

    /// Returns independent stacks in slot order, preserving empty slots as none.
    #[must_use]
    pub fn get_storage_contents(&self) -> Vec<Option<ItemStack>> {
        self.stacks().map(|(_, stack)| snapshot(stack)).collect()
    }

    /// Writes from slot zero. Missing trailing slots stay unchanged and excess stacks are consumed.
    pub async fn set_storage_contents(&self, items: Vec<Option<ItemStack>>) {
        for (slot, item) in items.into_iter().take(self.size()).enumerate() {
            self.set(slot, unpack(item).await);
        }
    }

    /// Counts items by registry ID with or without the minecraft namespace.
    #[must_use]
    pub fn count_item(&self, item_id: &str) -> u32 {
        self.stacks()
            .filter(|(_, s)| matches_id(s, item_id))
            .map(|(_, s)| u32::from(s.item_count))
            .sum()
    }

    /// Returns whether any stack has this registry ID.
    #[must_use]
    pub fn contains_item(&self, item_id: &str) -> bool {
        self.first_by_id(item_id).is_some()
    }

    /// Returns the inventory limit. Individual items can have a lower stack limit.
    #[must_use]
    pub fn get_max_stack_size(&self) -> u8 {
        match &self.0 {
            InventoryProvider::Generic(inv) => inv.get_max_count_per_stack(),
            InventoryProvider::PlayerMain(player) => player.inventory().get_max_count_per_stack(),
            InventoryProvider::PlayerEnderChest(player) => {
                player.ender_chest_inventory().get_max_count_per_stack()
            }
        }
    }

    /// Consumes a stack, filling matching stacks before empty slots. Returns any excess.
    pub async fn add_item(&self, item: ItemStack) -> Option<ItemStack> {
        let stack = item.lock().await.clone();
        self.insert(stack, &[]).and_then(snapshot)
    }

    /// Inserts stacks in order and returns only the leftovers.
    pub async fn add_items(&self, items: Vec<ItemStack>) -> Vec<ItemStack> {
        let mut leftovers = Vec::new();
        for item in items {
            if let Some(rest) = self.add_item(item).await {
                leftovers.push(rest);
            }
        }
        leftovers
    }

    /// Removes matching items from the last slot backwards. Returns the unfulfilled stack.
    pub async fn remove_item_stack(&self, item: ItemStack) -> Option<ItemStack> {
        let mut target = item.lock().await.clone();
        for (slot, mut stack) in self.stacks().rev() {
            if target.is_empty() {
                break;
            }
            if !stack.is_empty() && stack.are_items_and_components_equal(&target) {
                let count = stack.item_count.min(target.item_count);
                stack.decrement(count);
                target.decrement(count);
                self.set(slot, stack);
            }
        }
        snapshot(target)
    }

    /// Consumes removal requests in order and returns only the unfulfilled stacks.
    pub async fn remove_item_stacks(&self, items: Vec<ItemStack>) -> Vec<ItemStack> {
        let mut remaining = Vec::new();
        for item in items {
            if let Some(rest) = self.remove_item_stack(item).await {
                remaining.push(rest);
            }
        }
        remaining
    }

    /// Consumes a stack and removes matching items from slot zero. Returns the unmet count.
    pub async fn remove_matching(&self, item: ItemStack) -> u32 {
        let target = item.lock().await.clone();
        if target.is_empty() {
            return 0;
        }
        self.remove_where(u32::from(target.item_count), |s| {
            s.are_items_and_components_equal(&target)
        })
    }

    /// Removes up to the requested amount and returns the unmet count.
    #[api(blocking)]
    #[must_use]
    pub fn remove_by_id(&self, item_id: &str, amount: u32) -> u32 {
        self.remove_where(amount, |s| matches_id(s, item_id))
    }

    /// Removes every stack of this item and returns the number of items removed.
    #[api(blocking)]
    #[must_use]
    pub fn remove_all_by_id(&self, item_id: &str) -> u32 {
        u32::MAX - self.remove_by_id(item_id, u32::MAX)
    }

    /// Returns the first empty storage slot.
    #[must_use]
    pub fn first_empty(&self) -> Option<u32> {
        self.stacks()
            .find(|(_, s)| s.is_empty())
            .map(|(i, _)| i as u32)
    }

    /// Returns the first slot containing this registry ID.
    #[must_use]
    pub fn first_by_id(&self, item_id: &str) -> Option<u32> {
        self.stacks()
            .find(|(_, s)| matches_id(s, item_id))
            .map(|(i, _)| i as u32)
    }

    /// Consumes a sample and finds the first matching stack, optionally requiring its count.
    pub async fn first_matching(&self, item: ItemStack, check_amount: bool) -> Option<u32> {
        let target = item.lock().await.clone();
        if target.is_empty() {
            return None;
        }
        self.stacks()
            .find(|(_, s)| {
                !s.is_empty()
                    && s.are_items_and_components_equal(&target)
                    && (!check_amount || s.item_count >= target.item_count)
            })
            .map(|(i, _)| i as u32)
    }

    /// Returns all matching slot indices in ascending order.
    #[must_use]
    pub fn all_slots_by_id(&self, item_id: &str) -> Vec<u32> {
        self.stacks()
            .filter(|(_, s)| matches_id(s, item_id))
            .map(|(i, _)| i as u32)
            .collect()
    }

    /// Consumes a sample and checks the total matching count across storage slots.
    pub async fn contains_at_least(&self, item: ItemStack, amount: u32) -> bool {
        amount == 0 || self.count_matching(item).await >= amount
    }

    /// Consumes a sample and counts items with matching type and components.
    pub async fn count_matching(&self, item: ItemStack) -> u32 {
        let target = item.lock().await.clone();
        if target.is_empty() {
            return 0;
        }
        self.stacks()
            .filter(|(_, s)| !s.is_empty() && s.are_items_and_components_equal(&target))
            .map(|(_, s)| u32::from(s.item_count))
            .sum()
    }

    /// Consumes a sample and checks whether the whole stack would fit.
    pub async fn has_space_for(&self, item: ItemStack) -> bool {
        let target = item.lock().await.clone();
        if target.is_empty() {
            return true;
        }
        let limit = target.get_max_stack_size().min(self.get_max_stack_size());
        let mut remaining = target.item_count;
        for (_, s) in self.stacks() {
            if s.is_empty() {
                remaining = remaining.saturating_sub(limit);
            } else if limit > 1
                && target.get_damage() == 0
                && s.are_items_and_components_equal(&target)
            {
                remaining = remaining.saturating_sub(limit.saturating_sub(s.item_count));
            }
            if remaining == 0 {
                return true;
            }
        }
        false
    }
}

#[derive(RefCast)]
#[repr(transparent)]
pub struct PlayerInventory(pub Arc<Player>);

impl<'a> From<&'a Arc<Player>> for &'a PlayerInventory {
    fn from(player: &'a Arc<Player>) -> Self {
        PlayerInventory::ref_cast(player)
    }
}

// Inventory indices and client container slots run in opposite directions for armor.
const BOOTS: (usize, i16) = (36, 8);
const LEGGINGS: (usize, i16) = (37, 7);
const CHESTPLATE: (usize, i16) = (38, 6);
const HELMET: (usize, i16) = (39, 5);
const OFF_HAND: (usize, i16) = (Slots::OFF_HAND_SLOT, 45);
const ARMOR: [(usize, i16); 4] = [BOOTS, LEGGINGS, CHESTPLATE, HELMET];

impl PlayerInventory {
    async fn set_equipment(&self, (index, slot): (usize, i16), item: Option<ItemStack>) {
        let stack = unpack(item).await;
        self.0.inventory().set_slot(index, stack.clone());
        let data = ItemStackSerializer::from(stack);
        self.0
            .send_client_packet(&CSetContainerSlot::new(0, 0, slot, &data))
            .await;
    }

    fn cursor<T>(&self, f: impl FnOnce(&mut Stack) -> T) -> T {
        let screen = self
            .0
            .current_screen_handler
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let handler = screen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut cursor = handler
            .get_behaviour()
            .cursor_stack
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        f(&mut cursor)
    }
}

#[api(resource = "player-inventory", mapped)]
impl PlayerInventory {
    /// Returns a live view of storage and the hotbar, excluding armor and the offhand.
    #[must_use]
    pub fn as_inventory(&self) -> Inventory {
        Inventory(InventoryProvider::PlayerMain(self.0.clone()))
    }

    /// Merges into held stacks first. Returns any remainder unless requested to drop it into the world.
    #[api(blocking)]
    #[must_use]
    pub fn give_item(&self, item: ItemStack, drop_leftover: bool) -> Option<ItemStack> {
        let stack = Arc::try_unwrap(item)
            .map_or_else(|item| item.blocking_lock().clone(), Mutex::into_inner);
        let remaining = self.as_inventory().insert(
            stack,
            &[usize::from(self.get_selected_slot()), Slots::OFF_HAND_SLOT],
        )?;
        if drop_leftover {
            self.0.drop_item(remaining);
            None
        } else {
            snapshot(remaining)
        }
    }

    /// Copies the stack carried by the cursor in the current screen.
    #[must_use]
    pub fn get_cursor_item(&self) -> Option<ItemStack> {
        self.cursor(|stack| snapshot(stack.clone()))
    }

    /// Replaces the cursor stack and updates the client.
    pub async fn set_cursor_item(&self, item: Option<ItemStack>) {
        let stack = unpack(item).await;
        self.cursor(|cursor| cursor.clone_from(&stack));
        let data = ItemStackSerializer::from(stack);
        self.0.send_client_packet(&CSetCursorItem::new(&data)).await;
    }

    /// Resends the inventory to the client.
    pub fn sync(&self) {
        self.0.sync_inventory_to_client();
    }

    /// Copies the hotbar and main storage in slot order.
    #[must_use]
    pub fn get_storage_contents(&self) -> Vec<Option<ItemStack>> {
        self.as_inventory().get_storage_contents()
    }

    /// Writes the supplied storage slots without changing armor or the offhand.
    pub async fn set_storage_contents(&self, items: Vec<Option<ItemStack>>) {
        self.as_inventory().set_storage_contents(items).await;
    }

    /// Copies boots, leggings, chestplate and helmet, in that order.
    #[must_use]
    pub fn get_armor_contents(&self) -> Vec<Option<ItemStack>> {
        ARMOR
            .iter()
            .map(|&(index, _)| snapshot(self.0.inventory().get_slot(index)))
            .collect()
    }

    /// Replaces armor from boots to helmet. Missing slots are cleared and excess stacks consumed.
    pub async fn set_armor_contents(&self, items: Vec<Option<ItemStack>>) {
        let mut items = items.into_iter();
        for slot in ARMOR {
            self.set_equipment(slot, items.next().flatten()).await;
        }
    }

    /// Copies the selected stack for the right hand or the offhand stack for the left.
    #[must_use]
    pub fn get_item_in_hand(&self, hand: Hand) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_stack_in_hand(hand))
    }

    /// Replaces the selected stack or the offhand stack and synchronizes it.
    pub async fn set_item_in_hand(&self, hand: Hand, item: Option<ItemStack>) {
        let stack = unpack(item).await;
        let index = match hand {
            Hand::Right => usize::from(self.get_selected_slot()),
            Hand::Left => Slots::OFF_HAND_SLOT,
        };
        self.as_inventory().set(index, stack);
    }

    /// Copies the selected hotbar stack.
    #[must_use]
    pub fn get_main_hand(&self) -> Option<ItemStack> {
        self.get_item_in_hand(Hand::Right)
    }

    /// Replaces the selected hotbar stack.
    pub async fn set_main_hand(&self, item: Option<ItemStack>) {
        self.set_item_in_hand(Hand::Right, item).await;
    }

    /// Returns the zero-based hotbar selection.
    #[must_use]
    pub fn get_selected_slot(&self) -> u8 {
        self.0.inventory().get_selected_slot()
    }

    /// Selects a hotbar slot. Values outside 0 through 8 are ignored.
    pub fn set_selected_slot(&self, slot: u8) {
        self.0.inventory().set_selected_slot(slot);
    }

    /// Copies the helmet stack.
    #[must_use]
    pub fn get_helmet(&self) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_slot(HELMET.0))
    }

    /// Replaces or clears the helmet stack.
    pub async fn set_helmet(&self, item: Option<ItemStack>) {
        self.set_equipment(HELMET, item).await;
    }

    /// Copies the chestplate stack.
    #[must_use]
    pub fn get_chestplate(&self) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_slot(CHESTPLATE.0))
    }

    /// Replaces or clears the chestplate stack.
    pub async fn set_chestplate(&self, item: Option<ItemStack>) {
        self.set_equipment(CHESTPLATE, item).await;
    }

    /// Copies the leggings stack.
    #[must_use]
    pub fn get_leggings(&self) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_slot(LEGGINGS.0))
    }

    /// Replaces or clears the leggings stack.
    pub async fn set_leggings(&self, item: Option<ItemStack>) {
        self.set_equipment(LEGGINGS, item).await;
    }

    /// Copies the boots stack.
    #[must_use]
    pub fn get_boots(&self) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_slot(BOOTS.0))
    }

    /// Replaces or clears the boots stack.
    pub async fn set_boots(&self, item: Option<ItemStack>) {
        self.set_equipment(BOOTS, item).await;
    }

    /// Copies the offhand stack.
    #[must_use]
    pub fn get_off_hand(&self) -> Option<ItemStack> {
        snapshot(self.0.inventory().get_slot(OFF_HAND.0))
    }

    /// Replaces or clears the offhand stack.
    pub async fn set_off_hand(&self, item: Option<ItemStack>) {
        self.set_equipment(OFF_HAND, item).await;
    }

    /// Clears all four armor slots.
    pub async fn clear_armor(&self) {
        for slot in ARMOR.into_iter().rev() {
            self.set_equipment(slot, None).await;
        }
    }

    /// Clears storage and the hotbar without touching equipment.
    #[api(blocking)]
    pub fn clear_main(&self) {
        self.as_inventory().clear_storage();
    }

    /// Clears storage, armor and the offhand, leaving the cursor alone.
    pub async fn clear_all(&self) {
        self.clear_main();
        self.clear_armor().await;
        self.set_off_hand(None).await;
    }
}
