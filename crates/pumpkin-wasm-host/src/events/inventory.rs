use crate::state::PluginHostState;
use crate::{
    events::{ToFromWasmEvent, consume_player, from_wasm_block_position, to_wasm_block_position},
    pumpkin::plugin::event::InventoryOpenEvent as InventoryOpenEventData,
};
use pumpkin_core::plugin::inventory::inventory_open::InventoryOpenEvent;

impl ToFromWasmEvent for InventoryOpenEvent {
    type Wit = InventoryOpenEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            target_world,
            player,
            block_pos: self.block_pos.map(to_wasm_block_position),
            window_type: self.window_type.map(crate::gui::to_wit_screen),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: crate::events::consume_world(state, &data.target_world),
            player: consume_player(state, &data.player),
            block_pos: data.block_pos.map(from_wasm_block_position),
            window_type: data.window_type.map(crate::gui::from_wit_screen),
            cancelled: data.cancelled,
        })
    }
}
