use pumpkin_core::plugin::api::gui::{PluginGui, PluginInventory, PluginScreenHandler};
use pumpkin_inventory::{Clearable, Inventory as _};
use pumpkin_macros::api;
use std::sync::{Arc, atomic::Ordering};
use tokio::sync::Mutex;

pub const API_SINCE: &str = "0.1.0";

#[api(import = "screens")]
pub type Screen = pumpkin_data::screen::WindowType;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(resource = "inventory")]
pub type Inventory = crate::inventory::InventoryProvider;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;

#[api(resource = "player")]
pub type Player = crate::players::Player;

#[repr(transparent)]
#[derive(ref_cast::RefCast)]
pub struct Gui(pub Arc<Mutex<PluginGui>>);

#[api(resource = "gui", mapped)]
impl Gui {
    /// Creates an empty screen. Players may take and place items by default.
    #[api(constructor)]
    #[must_use]
    pub fn new(screen: Screen, title: TextComponent) -> Self {
        let size = PluginGui::inventory_size(screen);
        Self(Arc::new(Mutex::new(PluginGui {
            window_type: screen,
            title,
            inventory: Arc::new(PluginInventory::new(size)),
            allow_grab_items: true,
            allow_put_items: true,
        })))
    }

    /// Opens the GUI for a player. Each viewer gets a separate screen sharing the same slots.
    /// The title and item permissions are captured when the screen opens.
    #[api(blocking)]
    pub fn open(&self, player: &Player) {
        let (window_type, inventory, allow_grab, allow_put, title) = {
            let gui = self.0.blocking_lock();
            (
                gui.window_type,
                gui.inventory.clone(),
                gui.allow_grab_items,
                gui.allow_put_items,
                gui.title.clone(),
            )
        };
        player.increment_screen_handler_sync_id();
        let handler = PluginScreenHandler::new(
            player.screen_handler_sync_id.load(Ordering::Relaxed),
            window_type,
            player.inventory(),
            &inventory,
            allow_grab,
            allow_put,
        );
        player.open_handled_screen_direct(Arc::new(std::sync::Mutex::new(handler)), &title);
    }

    /// Returns a live inventory view that can outlive this GUI handle.
    pub async fn get_inventory(&self) -> Inventory {
        Inventory::Generic(self.0.lock().await.inventory.clone())
    }

    /// Consumes the stack and replaces the slot if it exists.
    pub async fn set_item(&self, slot: u32, item: ItemStack) {
        crate::inventory::Inventory(self.get_inventory().await)
            .set_item(slot, Some(item))
            .await;
    }

    /// Copies a stack, returning none for an empty or out-of-range slot.
    pub async fn get_item(&self, slot: u32) -> Option<ItemStack> {
        crate::inventory::Inventory(self.get_inventory().await).get_item(slot)
    }

    /// Returns the screen layout chosen at construction.
    pub async fn get_type(&self) -> Screen {
        self.0.lock().await.window_type
    }

    /// Returns a copy of the title.
    pub async fn get_title(&self) -> TextComponent {
        self.0.lock().await.title.clone()
    }

    /// Returns the number of GUI slots, excluding the player's inventory.
    pub async fn get_size(&self) -> u32 {
        self.0.lock().await.inventory.size() as u32
    }

    /// Empties the GUI and all live views of its inventory.
    pub async fn clear_items(&self) {
        self.0.lock().await.inventory.clear();
    }

    /// Controls whether players may take items from this GUI.
    pub async fn set_allow_grab_items(&self, allow: bool) {
        self.0.lock().await.allow_grab_items = allow;
    }

    /// Returns whether players may take items.
    pub async fn get_allow_grab_items(&self) -> bool {
        self.0.lock().await.allow_grab_items
    }

    /// Controls whether players may place items into this GUI.
    pub async fn set_allow_put_items(&self, allow: bool) {
        self.0.lock().await.allow_put_items = allow;
    }

    /// Returns whether players may place items.
    pub async fn get_allow_put_items(&self) -> bool {
        self.0.lock().await.allow_put_items
    }
}
