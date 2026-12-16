use crate::{
    events::{
        ToFromWasmEvent, from_wasm_entity_interaction_action, take_event_resource,
        to_wasm_entity_interaction_action,
    },
    pumpkin::plugin::event::{
        InteractAction as WasmInteractAction, PlayerFishState as WasmPlayerFishState,
        PlayerInteractEntityEvent as PlayerInteractEntityEventData,
    },
    state::PluginHostState,
};
use pumpkin_core::plugin::player::{
    fish::PlayerFishState, player_animation::PlayerAnimationType,
    player_interact_entity_event::PlayerInteractEntityEvent, player_interact_event::InteractAction,
};

pub(super) fn animation_type(name: &str) -> PlayerAnimationType {
    match name {
        "ArmSwingOff" => PlayerAnimationType::ArmSwingOff,
        "LeaveBed" => PlayerAnimationType::LeaveBed,
        _ => PlayerAnimationType::ArmSwingMain,
    }
}

pub(super) const fn to_wasm_fish_state(state: PlayerFishState) -> WasmPlayerFishState {
    match state {
        PlayerFishState::Fishing => WasmPlayerFishState::Fishing,
        PlayerFishState::CaughtFish => WasmPlayerFishState::CaughtFish,
        PlayerFishState::CaughtEntity => WasmPlayerFishState::CaughtEntity,
        PlayerFishState::InGround => WasmPlayerFishState::InGround,
        PlayerFishState::FailedAttempt => WasmPlayerFishState::FailedAttempt,
        PlayerFishState::ReelIn => WasmPlayerFishState::ReelIn,
        PlayerFishState::Bite => WasmPlayerFishState::Bite,
    }
}

pub(super) const fn from_wasm_fish_state(state: WasmPlayerFishState) -> PlayerFishState {
    match state {
        WasmPlayerFishState::Fishing => PlayerFishState::Fishing,
        WasmPlayerFishState::CaughtFish => PlayerFishState::CaughtFish,
        WasmPlayerFishState::CaughtEntity => PlayerFishState::CaughtEntity,
        WasmPlayerFishState::InGround => PlayerFishState::InGround,
        WasmPlayerFishState::FailedAttempt => PlayerFishState::FailedAttempt,
        WasmPlayerFishState::ReelIn => PlayerFishState::ReelIn,
        WasmPlayerFishState::Bite => PlayerFishState::Bite,
    }
}

pub(super) const fn to_wasm_interact_action(action: &InteractAction) -> WasmInteractAction {
    match action {
        InteractAction::LeftClickBlock => WasmInteractAction::LeftClickBlock,
        InteractAction::LeftClickAir => WasmInteractAction::LeftClickAir,
        InteractAction::RightClickAir => WasmInteractAction::RightClickAir,
        InteractAction::RightClickBlock => WasmInteractAction::RightClickBlock,
    }
}

pub(super) const fn from_wasm_interact_action(action: WasmInteractAction) -> InteractAction {
    match action {
        WasmInteractAction::LeftClickBlock => InteractAction::LeftClickBlock,
        WasmInteractAction::LeftClickAir => InteractAction::LeftClickAir,
        WasmInteractAction::RightClickAir => InteractAction::RightClickAir,
        WasmInteractAction::RightClickBlock => InteractAction::RightClickBlock,
    }
}

impl ToFromWasmEvent for PlayerInteractEntityEvent {
    type Wit = PlayerInteractEntityEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state.add(self.player.clone())?;

        Ok(Self::Wit {
            player,
            entity_id: self.target.get_entity().entity_id,
            action: to_wasm_entity_interaction_action(self.action),
            sneaking: self.sneaking,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        let player = take_event_resource(state, data.player)?;
        if data.entity_id != self.target.get_entity().entity_id
            && let Some(target) = player.world().get_entity_by_id(data.entity_id)
        {
            self.target = target;
        }
        self.action = from_wasm_entity_interaction_action(data.action);
        self.sneaking = data.sneaking;
        self.cancelled = data.cancelled;
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        let player = take_event_resource(state, data.player)?;
        let target = player
            .world()
            .get_entity_by_id(data.entity_id)
            .ok_or_else(|| wasmtime::Error::msg("entity not found"))?;
        Ok(Self {
            player,
            target,
            action: from_wasm_entity_interaction_action(data.action),
            target_position: None,
            sneaking: data.sneaking,
            cancelled: data.cancelled,
        })
    }
}
