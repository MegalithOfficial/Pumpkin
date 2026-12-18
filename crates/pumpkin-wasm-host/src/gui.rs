mod tests {
    use crate::{
        pumpkin::plugin::{gui, screens::Screen as WitScreen},
        state::PluginHostState,
    };
    use pumpkin_data::{item::Item, item_stack::ItemStack};
    use pumpkin_inventory::Inventory;
    use pumpkin_util::text::TextComponent;

    #[test]
    fn nine_slot_gui_keeps_items_in_the_last_slot() {
        let mut state = PluginHostState::new();
        for screen in [
            WitScreen::Generic9x1,
            WitScreen::Generic3x3,
            WitScreen::Crafter3x3,
        ] {
            let title = state
                .add(TextComponent::text("Test GUI"))
                .expect("insert title");
            let resource = gui::HostGui::new(&mut state, screen, title).expect("create GUI");
            let handle = state.get(&resource).expect("get GUI").clone();
            let inventory = handle.blocking_lock().inventory.clone();
            inventory.set_stack(8, ItemStack::new(1, &Item::DIAMOND));

            let stack = inventory.get_stack(8);
            assert_eq!(stack.item, &Item::DIAMOND);
            assert_eq!(stack.item_count, 1);
            inventory.set_stack(9, ItemStack::new(1, &Item::DIAMOND));
            assert!(inventory.get_stack(9).is_empty());
            gui::HostGui::drop(&mut state, resource).expect("drop GUI");
        }
    }
}
