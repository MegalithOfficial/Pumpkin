use pumpkin_data::BlockStateId;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::PluginHostState;
use crate::{
    events::{
        CleanupEvent, ToFromWasmEvent, consume_player, consume_world, from_wasm_block_name,
        from_wasm_block_position, to_wasm_block_name, to_wasm_block_position,
    },
    pumpkin::plugin::event::{
        BellRingEvent as BellRingEventData, BlockBreakEvent as BlockBreakEventData,
        BlockBrushEvent as BlockBrushEventData, BlockBurnEvent as BlockBurnEventData,
        BlockCanBuildEvent as BlockCanBuildEventData, BlockCookEvent as BlockCookEventData,
        BlockDamageAbortEvent as BlockDamageAbortEventData,
        BlockDamageEvent as BlockDamageEventData, BlockDestroyEvent as BlockDestroyEventData,
        BlockDispenseArmorEvent as BlockDispenseArmorEventData,
        BlockDispenseLootEvent as BlockDispenseLootEventData,
        BlockDropItemEvent as BlockDropItemEventData, BlockExplodeEvent as BlockExplodeEventData,
        BlockFadeEvent as BlockFadeEventData, BlockFertilizeEvent as BlockFertilizeEventData,
        BlockFormEvent as BlockFormEventData, BlockFromToEvent as BlockFromToEventData,
        BlockGrowEvent as BlockGrowEventData, BlockIgniteEvent as BlockIgniteEventData,
        BlockMultiPlaceEvent as BlockMultiPlaceEventData,
        BlockPistonExtendEvent as BlockPistonExtendEventData,
        BlockPistonRetractEvent as BlockPistonRetractEventData,
        BlockPlaceEvent as BlockPlaceEventData, BlockReceiveGameEvent as BlockReceiveGameEventData,
        BlockShearEntityEvent as BlockShearEntityEventData,
        CampfireStartEvent as CampfireStartEventData,
        CauldronLevelChangeEvent as CauldronLevelChangeEventData,
        CrafterCraftEvent as CrafterCraftEventData,
        EntityBlockFormEvent as EntityBlockFormEventData,
        VaultDisplayItemEvent as VaultDisplayItemEventData,
    },
};
use pumpkin_core::plugin::block::{
    bell_ring::BellRingEvent,
    block_break::BlockBreakEvent,
    block_brush::BlockBrushEvent,
    block_burn::BlockBurnEvent,
    block_can_build::BlockCanBuildEvent,
    block_cook::BlockCookEvent,
    block_damage::BlockDamageEvent,
    block_damage_abort::BlockDamageAbortEvent,
    block_destroy::BlockDestroyEvent,
    block_dispense_armor::BlockDispenseArmorEvent,
    block_dispense_loot::BlockDispenseLootEvent,
    block_drop_item::BlockDropItemEvent,
    block_explode::BlockExplodeEvent,
    block_fade::BlockFadeEvent,
    block_fertilize::BlockFertilizeEvent,
    block_form::BlockFormEvent,
    block_from_to::BlockFromToEvent,
    block_grow::BlockGrowEvent,
    block_ignite::BlockIgniteEvent,
    block_multi_place::BlockMultiPlaceEvent,
    block_piston::{BlockPistonExtendEvent, BlockPistonRetractEvent},
    block_place::BlockPlaceEvent,
    block_receive_game::BlockReceiveGameEvent,
    block_shear_entity::BlockShearEntityEvent,
    campfire_start::CampfireStartEvent,
    cauldron_level_change::CauldronLevelChangeEvent,
    crafter_craft::CrafterCraftEvent,
    entity_block_form::EntityBlockFormEvent,
    vault_display_item::VaultDisplayItemEvent,
};

impl ToFromWasmEvent for BlockBreakEvent {
    type Wit = BlockBreakEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let player = self.player.as_ref().map(|player| {
            state
                .add(player.clone())
                .expect("failed to add player resource")
        });

        Ok(Self::Wit {
            target_world,
            player,
            block: to_wasm_block_name(self.block),
            block_pos: to_wasm_block_position(self.block_position),
            exp: self.exp,
            should_drop: self.drop,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            player: data.player.map(|player| consume_player(state, &player)),
            block: from_wasm_block_name(&data.block),
            block_position: from_wasm_block_position(data.block_pos),
            exp: data.exp,
            drop: data.should_drop,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockDestroyEvent {
    type Wit = BlockDestroyEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block: to_wasm_block_name(self.block),
            block_pos: to_wasm_block_position(self.block_pos),
            should_drop: self.should_drop,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block: from_wasm_block_name(&data.block),
            block_pos: from_wasm_block_position(data.block_pos),
            should_drop: data.should_drop,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockBurnEvent {
    type Wit = BlockBurnEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            igniting_block: to_wasm_block_name(self.igniting_block),
            block: to_wasm_block_name(self.block),
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            igniting_block: from_wasm_block_name(&data.igniting_block),
            block: from_wasm_block_name(&data.block),
            block_pos: from_wasm_block_position(data.block_pos),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockCanBuildEvent {
    type Wit = BlockCanBuildEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            block_to_build: to_wasm_block_name(self.block_to_build),
            buildable: self.buildable,
            player,
            block: to_wasm_block_name(self.block),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            block_to_build: from_wasm_block_name(&data.block_to_build),
            buildable: data.buildable,
            player: consume_player(state, &data.player),
            block: from_wasm_block_name(&data.block),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockGrowEvent {
    type Wit = BlockGrowEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");

        Ok(Self::Wit {
            target_world,
            old_block: to_wasm_block_name(self.old_block),
            old_state_id: self.old_state_id.as_u16(),
            new_block: to_wasm_block_name(self.new_block),
            new_state_id: self.new_state_id.as_u16(),
            block_pos: to_wasm_block_position(self.block_pos),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            old_block: from_wasm_block_name(&data.old_block),
            old_state_id: BlockStateId::new_or_air(data.old_state_id),
            new_block: from_wasm_block_name(&data.new_block),
            new_state_id: BlockStateId::new_or_air(data.new_state_id),
            block_pos: from_wasm_block_position(data.block_pos),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockPlaceEvent {
    type Wit = BlockPlaceEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            block_placed: to_wasm_block_name(self.block_placed),
            block_placed_against: to_wasm_block_name(self.block_placed_against),
            block_pos: to_wasm_block_position(self.block_position),
            can_build: self.can_build,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            block_placed: from_wasm_block_name(&data.block_placed),
            block_placed_against: from_wasm_block_name(&data.block_placed_against),
            block_position: from_wasm_block_position(data.block_pos),
            can_build: data.can_build,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockDamageEvent {
    type Wit = BlockDamageEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            block_pos: to_wasm_block_position(self.block_pos),
            insta_break: self.insta_break,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            block: &pumpkin_data::Block::AIR,
            block_pos: from_wasm_block_position(data.block_pos),
            insta_break: data.insta_break,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockIgniteEvent {
    type Wit = BlockIgniteEventData;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            block_pos: from_wasm_block_position(data.block_pos),
            igniting_block: &pumpkin_data::Block::FIRE,
            player: None,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockFromToEvent {
    type Wit = BlockFromToEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            from_pos: to_wasm_block_position(self.from_pos),
            to_pos: to_wasm_block_position(self.to_pos),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            from_pos: from_wasm_block_position(data.from_pos),
            to_pos: from_wasm_block_position(data.to_pos),
            block: &pumpkin_data::Block::WATER,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        self.world = consume_world(state, &data.target_world);
        self.from_pos = from_wasm_block_position(data.from_pos);
        self.to_pos = from_wasm_block_position(data.to_pos);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockFormEvent {
    type Wit = BlockFormEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block_pos: to_wasm_block_position(self.block_pos),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block_pos: from_wasm_block_position(data.block_pos),
            block: &pumpkin_data::Block::SNOW,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        self.world = consume_world(state, &data.target_world);
        self.block_pos = from_wasm_block_position(data.block_pos);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockFadeEvent {
    type Wit = BlockFadeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block_pos: to_wasm_block_position(self.block_pos),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block_pos: from_wasm_block_position(data.block_pos),
            block: &pumpkin_data::Block::ICE,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        self.world = consume_world(state, &data.target_world);
        self.block_pos = from_wasm_block_position(data.block_pos);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockExplodeEvent {
    type Wit = BlockExplodeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block_pos: to_wasm_block_position(self.block_pos),
            yield_rate: self.yield_rate,
            affected_blocks: self
                .affected_blocks
                .iter()
                .copied()
                .map(to_wasm_block_position)
                .collect(),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block_pos: from_wasm_block_position(data.block_pos),
            yield_rate: data.yield_rate,
            affected_blocks: data
                .affected_blocks
                .into_iter()
                .map(from_wasm_block_position)
                .collect(),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockPistonExtendEvent {
    type Wit = BlockPistonExtendEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block_pos: to_wasm_block_position(self.block_pos),
            direction: self.direction.clone(),
            blocks: self
                .blocks
                .iter()
                .copied()
                .map(to_wasm_block_position)
                .collect(),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block_pos: from_wasm_block_position(data.block_pos),
            direction: data.direction,
            blocks: data
                .blocks
                .into_iter()
                .map(from_wasm_block_position)
                .collect(),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BlockPistonRetractEvent {
    type Wit = BlockPistonRetractEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            block_pos: to_wasm_block_position(self.block_pos),
            direction: self.direction.clone(),
            blocks: self
                .blocks
                .iter()
                .copied()
                .map(to_wasm_block_position)
                .collect(),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            block_pos: from_wasm_block_position(data.block_pos),
            direction: data.direction,
            blocks: data
                .blocks
                .into_iter()
                .map(from_wasm_block_position)
                .collect(),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for BellRingEvent {
    type Wit = BellRingEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            entity_id: self.entity.as_ref().map(|e| e.get_entity().entity_id),
            direction: self.direction.map(|d| format!("{d:?}")),
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockBrushEvent {
    type Wit = BlockBrushEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let item = state
            .add(Arc::new(Mutex::new(self.item.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            player,
            item,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockCookEvent {
    type Wit = BlockCookEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let source = state
            .add(Arc::new(Mutex::new(self.source.clone())))
            .expect("failed to add item stack resource");
        let result = state
            .add(Arc::new(Mutex::new(self.result.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            source,
            result,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockDamageAbortEvent {
    type Wit = BlockDamageAbortEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let item_in_hand = state
            .add(Arc::new(Mutex::new(self.item_in_hand.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            player,
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            item_in_hand,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        Ok(())
    }
}

impl ToFromWasmEvent for BlockDispenseArmorEvent {
    type Wit = BlockDispenseArmorEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let item = state
            .add(Arc::new(Mutex::new(self.item.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            target_entity_id: self.target.get_entity().entity_id,
            item,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockDispenseLootEvent {
    type Wit = BlockDispenseLootEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let items = self
            .items
            .iter()
            .map(|i| {
                state
                    .add(Arc::new(Mutex::new(i.clone())))
                    .expect("failed to add item stack resource")
            })
            .collect();
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            items,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockDropItemEvent {
    type Wit = BlockDropItemEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let player = self
            .player
            .as_ref()
            .map(|p| state.add(p.clone()).expect("failed to add player resource"));
        let items = self
            .items
            .iter()
            .map(|i| {
                state
                    .add(Arc::new(Mutex::new(i.clone())))
                    .expect("failed to add item stack resource")
            })
            .collect();
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            player,
            items,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockFertilizeEvent {
    type Wit = BlockFertilizeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let player = self
            .player
            .as_ref()
            .map(|p| state.add(p.clone()).expect("failed to add player resource"));
        let changed_blocks = self
            .changed_blocks
            .iter()
            .map(|(pos, id)| (to_wasm_block_position(*pos), id.as_u16()))
            .collect();
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            player,
            changed_blocks,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockMultiPlaceEvent {
    type Wit = BlockMultiPlaceEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let placed_blocks = self
            .placed_blocks
            .iter()
            .map(|(pos, id)| (to_wasm_block_position(*pos), id.as_u16()))
            .collect();
        Ok(Self::Wit {
            player,
            target_world,
            placed_blocks,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}
impl ToFromWasmEvent for BlockReceiveGameEvent {
    type Wit = BlockReceiveGameEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            game_event: self.game_event.clone(),
            source_entity_id: self
                .source_entity
                .as_ref()
                .map(|e| e.get_entity().entity_id),
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for BlockShearEntityEvent {
    type Wit = BlockShearEntityEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let item = state
            .add(Arc::new(Mutex::new(self.item.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            target_entity_id: self.target.get_entity().entity_id,
            item,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for CampfireStartEvent {
    type Wit = CampfireStartEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let item = state
            .add(Arc::new(Mutex::new(self.item.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            item,
            slot: self.slot,
            cooking_time: self.cooking_time,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cooking_time = data.cooking_time;
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for CauldronLevelChangeEvent {
    type Wit = CauldronLevelChangeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            old_level: self.old_level,
            new_level: self.new_level,
            reason: format!("{:?}", self.reason),
            entity_id: self.entity.as_ref().map(|e| e.get_entity().entity_id),
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.new_level = data.new_level;
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for CrafterCraftEvent {
    type Wit = CrafterCraftEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let result = state
            .add(Arc::new(Mutex::new(self.result.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            result,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for EntityBlockFormEvent {
    type Wit = EntityBlockFormEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            entity_id: self.entity.get_entity().entity_id,
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            new_state_id: self.new_state_id.as_u16(),
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.new_state_id = BlockStateId::new_or_air(data.new_state_id);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for VaultDisplayItemEvent {
    type Wit = VaultDisplayItemEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        let item = state
            .add(Arc::new(Mutex::new(self.item.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            block_pos: to_wasm_block_position(self.block_pos),
            target_world,
            item,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}
