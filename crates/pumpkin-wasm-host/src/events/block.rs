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
        BlockBurnEvent as BlockBurnEventData, BlockCanBuildEvent as BlockCanBuildEventData,
        BlockDamageEvent as BlockDamageEventData, BlockDestroyEvent as BlockDestroyEventData,
        BlockDispenseArmorEvent as BlockDispenseArmorEventData,
        BlockFadeEvent as BlockFadeEventData, BlockFertilizeEvent as BlockFertilizeEventData,
        BlockFormEvent as BlockFormEventData, BlockFromToEvent as BlockFromToEventData,
        BlockGrowEvent as BlockGrowEventData, BlockIgniteEvent as BlockIgniteEventData,
        BlockMultiPlaceEvent as BlockMultiPlaceEventData, BlockPlaceEvent as BlockPlaceEventData,
        BlockReceiveGameEvent as BlockReceiveGameEventData,
        BlockShearEntityEvent as BlockShearEntityEventData,
        CauldronLevelChangeEvent as CauldronLevelChangeEventData,
        EntityBlockFormEvent as EntityBlockFormEventData,
    },
};
use pumpkin_core::plugin::block::{
    bell_ring::BellRingEvent, block_break::BlockBreakEvent, block_burn::BlockBurnEvent,
    block_can_build::BlockCanBuildEvent, block_damage::BlockDamageEvent,
    block_destroy::BlockDestroyEvent, block_dispense_armor::BlockDispenseArmorEvent,
    block_fade::BlockFadeEvent, block_fertilize::BlockFertilizeEvent, block_form::BlockFormEvent,
    block_from_to::BlockFromToEvent, block_grow::BlockGrowEvent, block_ignite::BlockIgniteEvent,
    block_multi_place::BlockMultiPlaceEvent, block_place::BlockPlaceEvent,
    block_receive_game::BlockReceiveGameEvent, block_shear_entity::BlockShearEntityEvent,
    cauldron_level_change::CauldronLevelChangeEvent, entity_block_form::EntityBlockFormEvent,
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
