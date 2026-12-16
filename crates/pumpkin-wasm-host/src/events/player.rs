use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::PluginHostState;
use crate::{
    events::{
        CleanupEvent, ToFromWasmEvent, consume_player, consume_text_component,
        from_wasm_block_name, from_wasm_block_position, from_wasm_click_type,
        from_wasm_entity_interaction_action, from_wasm_entity_type, from_wasm_game_mode,
        from_wasm_hand, to_wasm_block_position, to_wasm_click_type,
        to_wasm_entity_interaction_action, to_wasm_entity_type, to_wasm_game_mode, to_wasm_hand,
    },
    gui::{from_wit_screen, to_wit_screen},
    pumpkin::plugin::{
        event::{
            AsyncPlayerPreLoginEvent as AsyncPlayerPreLoginEventData,
            InteractAction as WasmInteractAction, InventoryClickEvent as InventoryClickEventData,
            InventoryCloseEvent as InventoryCloseEventData,
            PlayerAnimationEvent as PlayerAnimationEventData,
            PlayerChangedMainHandEvent as PlayerChangedMainHandEventData,
            PlayerChatEvent as PlayerChatEventData,
            PlayerCustomPayloadEvent as PlayerCustomPayloadEventData,
            PlayerEggThrowEvent as PlayerEggThrowEventData, PlayerFishEvent as PlayerFishEventData,
            PlayerFishState as WasmPlayerFishState,
            PlayerGamemodeChangeEvent as PlayerGamemodeChangeEventData,
            PlayerHarvestBlockEvent as PlayerHarvestBlockEventData,
            PlayerInteractEntityEvent as PlayerInteractEntityEventData,
            PlayerInteractEvent as PlayerInteractEventData,
            PlayerInteractUnknownEntityEvent as PlayerInteractUnknownEntityEventData,
            PlayerPortalEvent as PlayerPortalEventData,
            PlayerPreLoginEvent as PlayerPreLoginEventData,
            PlayerSpawnChangeEvent as PlayerSpawnChangeEventData,
            PlayerTakeLecternBookEvent as PlayerTakeLecternBookEventData,
        },
        uuid::Uuid as WitUuid,
    },
    uuid::UuidExt,
};
use bytes::Bytes;
use pumpkin_core::plugin::player::{
    async_player_pre_login::AsyncPlayerPreLoginEvent,
    changed_main_hand::PlayerChangedMainHandEvent,
    egg_throw::PlayerEggThrowEvent,
    fish::{PlayerFishEvent, PlayerFishState},
    inventory_close::InventoryCloseEvent,
    inventory_interact::InventoryClickEvent,
    player_animation::{PlayerAnimationEvent, PlayerAnimationType},
    player_chat::PlayerChatEvent,
    player_custom_payload::PlayerCustomPayloadEvent,
    player_gamemode_change::PlayerGamemodeChangeEvent,
    player_harvest_block::PlayerHarvestBlockEvent,
    player_interact_entity_event::PlayerInteractEntityEvent,
    player_interact_event::{InteractAction, PlayerInteractEvent},
    player_interact_unknown_entity_event::PlayerInteractUnknownEntityEvent,
    player_portal::PlayerPortalEvent,
    player_pre_login::PlayerPreLoginEvent,
    player_spawn_change::PlayerSpawnChangeEvent,
    player_take_lectern_book::PlayerTakeLecternBookEvent,
};

const fn to_wasm_fish_state(state: PlayerFishState) -> WasmPlayerFishState {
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

const fn from_wasm_fish_state(state: WasmPlayerFishState) -> PlayerFishState {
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

impl ToFromWasmEvent for InventoryCloseEvent {
    type Wit = InventoryCloseEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            window_type: self.window_type.map(to_wit_screen),
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            window_type: data.window_type.map(from_wit_screen),
        })
    }
}

impl ToFromWasmEvent for InventoryClickEvent {
    type Wit = InventoryClickEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            window_type: self.window_type.map(to_wit_screen),
            click_type: to_wasm_click_type(self.click_type),
            slot: self.slot,
            raw_slot: self.raw_slot,
            clicked_item: self.clicked_item.as_ref().map(|stack| {
                state
                    .add(Arc::new(Mutex::new(stack.clone())))
                    .expect("failed to add item stack resource")
            }),
            cursor: self.cursor.as_ref().map(|stack| {
                state
                    .add(Arc::new(Mutex::new(stack.clone())))
                    .expect("failed to add item stack resource")
            }),
            hotbar_button: self.hotbar_button,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        // Both item snapshots are owned even though writeback ignores them.
        data.clicked_item.cleanup_event(state);
        data.cursor.cleanup_event(state);
        Ok(Self {
            player: consume_player(state, &data.player),
            window_type: data.window_type.map(from_wit_screen),
            click_type: from_wasm_click_type(data.click_type),
            slot: data.slot,
            raw_slot: data.raw_slot,
            clicked_item: None, // We don't change clicked_item from WASM
            cursor: None,       // We don't change cursor from WASM
            hotbar_button: data.hotbar_button,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerChatEvent {
    type Wit = PlayerChatEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let recipients = self
            .recipients
            .iter()
            .cloned()
            .map(|recipient| state.add(recipient).expect("failed to add player resource"))
            .collect();

        Ok(Self::Wit {
            player,
            message: self.message.clone(),
            recipients,
            signature: self.signature.clone(),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            message: data.message,
            recipients: data
                .recipients
                .into_iter()
                .map(|recipient| consume_player(state, &recipient))
                .collect(),
            signature: data.signature,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerChangedMainHandEvent {
    type Wit = PlayerChangedMainHandEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            main_hand: to_wasm_hand(self.main_hand),
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            main_hand: from_wasm_hand(data.main_hand),
        })
    }
}

impl ToFromWasmEvent for PlayerGamemodeChangeEvent {
    type Wit = PlayerGamemodeChangeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            previous_gamemode: to_wasm_game_mode(self.previous_gamemode),
            new_gamemode: to_wasm_game_mode(self.new_gamemode),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            previous_gamemode: from_wasm_game_mode(data.previous_gamemode),
            new_gamemode: from_wasm_game_mode(data.new_gamemode),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerCustomPayloadEvent {
    type Wit = PlayerCustomPayloadEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            channel: self.channel.clone(),
            data: self.data.to_vec(),
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            channel: data.channel,
            data: Bytes::from(data.data),
        })
    }
}

impl ToFromWasmEvent for PlayerFishEvent {
    type Wit = PlayerFishEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            caught_uuid: self.caught_uuid.as_ref().map(WitUuid::to_wit),
            caught_type: self.caught_type.clone(),
            hook_uuid: WitUuid::to_wit(&self.hook_uuid),
            state: to_wasm_fish_state(self.state),
            hand: to_wasm_hand(self.hand),
            exp_to_drop: self.exp_to_drop,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            caught_uuid: data.caught_uuid.map(|id| WitUuid::from_wit(&id)),
            caught_type: data.caught_type,
            hook_uuid: WitUuid::from_wit(&data.hook_uuid),
            state: from_wasm_fish_state(data.state),
            hand: from_wasm_hand(data.hand),
            exp_to_drop: data.exp_to_drop,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerEggThrowEvent {
    type Wit = PlayerEggThrowEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            egg_uuid: WitUuid::to_wit(&self.egg_uuid),
            hatching: self.hatching,
            num_hatches: self.num_hatches,
            hatching_type: to_wasm_entity_type(self.hatching_type),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            egg_uuid: WitUuid::from_wit(&data.egg_uuid),
            hatching: data.hatching,
            num_hatches: data.num_hatches,
            hatching_type: from_wasm_entity_type(&data.hatching_type),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerInteractUnknownEntityEvent {
    type Wit = PlayerInteractUnknownEntityEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            entity_id: self.entity_id,
            action: to_wasm_entity_interaction_action(self.action),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            entity_id: data.entity_id,
            action: from_wasm_entity_interaction_action(data.action),
            cancelled: data.cancelled,
        })
    }
}

const fn to_wasm_interact_action(action: &InteractAction) -> WasmInteractAction {
    match action {
        InteractAction::LeftClickBlock => WasmInteractAction::LeftClickBlock,
        InteractAction::LeftClickAir => WasmInteractAction::LeftClickAir,
        InteractAction::RightClickAir => WasmInteractAction::RightClickAir,
        InteractAction::RightClickBlock => WasmInteractAction::RightClickBlock,
    }
}

const fn from_wasm_interact_action(action: WasmInteractAction) -> InteractAction {
    match action {
        WasmInteractAction::LeftClickBlock => InteractAction::LeftClickBlock,
        WasmInteractAction::LeftClickAir => InteractAction::LeftClickAir,
        WasmInteractAction::RightClickAir => InteractAction::RightClickAir,
        WasmInteractAction::RightClickBlock => InteractAction::RightClickBlock,
    }
}

impl ToFromWasmEvent for PlayerInteractEvent {
    type Wit = PlayerInteractEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

        Ok(Self::Wit {
            player,
            action: to_wasm_interact_action(&self.action),
            clicked_pos: self.clicked_pos.map(to_wasm_block_position),
            clicked_face: self.clicked_face.map(crate::mob::to_wit_block_direction),
            hand: to_wasm_hand(self.hand),
            block: self.block.name.to_string(),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            action: from_wasm_interact_action(data.action),
            clicked_pos: data.clicked_pos.map(from_wasm_block_position),
            clicked_face: data.clicked_face.map(crate::mob::from_wit_block_direction),
            hand: from_wasm_hand(data.hand),
            block: from_wasm_block_name(&data.block),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerInteractEntityEvent {
    type Wit = PlayerInteractEntityEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");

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
        let player = consume_player(state, &data.player);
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
        let player = consume_player(state, &data.player);
        let target = player
            .world()
            .get_entity_by_id(data.entity_id)
            .expect("entity not found");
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

impl ToFromWasmEvent for AsyncPlayerPreLoginEvent {
    type Wit = AsyncPlayerPreLoginEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let kick_message = state
            .add(self.kick_message.clone())
            .expect("failed to add text-component resource");
        Ok(Self::Wit {
            player_name: self.player_name.clone(),
            player_uuid: self.player_uuid.to_string(),
            ip_address: self.ip_address.to_string(),
            kick_message,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        let returned = Self::from_wasm_event(data, state)?;
        self.cancelled = returned.cancelled;
        self.kick_message = returned.kick_message;
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player_name: data.player_name,
            player_uuid: data.player_uuid.parse().unwrap_or_default(),
            ip_address: data.ip_address.parse().unwrap_or_else(|_| {
                std::net::SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 0)
            }),
            kick_message: consume_text_component(state, &data.kick_message),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerAnimationEvent {
    type Wit = PlayerAnimationEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let animation_type = match self.animation_type {
            PlayerAnimationType::ArmSwingOff => "ArmSwingOff".to_string(),
            PlayerAnimationType::LeaveBed => "LeaveBed".to_string(),
            PlayerAnimationType::ArmSwingMain => "ArmSwingMain".to_string(),
        };
        Ok(Self::Wit {
            player,
            animation_type,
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

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            animation_type: match data.animation_type.as_str() {
                "ArmSwingOff" => PlayerAnimationType::ArmSwingOff,
                "LeaveBed" => PlayerAnimationType::LeaveBed,
                _ => PlayerAnimationType::ArmSwingMain,
            },
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerHarvestBlockEvent {
    type Wit = PlayerHarvestBlockEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let harvested_items = self
            .harvested_items
            .iter()
            .map(|i| {
                state
                    .add(Arc::new(Mutex::new(i.clone())))
                    .expect("failed to add item stack resource")
            })
            .collect();
        Ok(Self::Wit {
            player,
            block_pos: to_wasm_block_position(self.block_pos),
            harvested_items,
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

impl ToFromWasmEvent for PlayerPortalEvent {
    type Wit = PlayerPortalEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        Ok(Self::Wit {
            player,
            from_pos: to_wasm_block_position(self.from_pos),
            to_pos: self.to_pos.map(to_wasm_block_position),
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
        self.to_pos = data.to_pos.map(from_wasm_block_position);
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            from_pos: from_wasm_block_position(data.from_pos),
            to_pos: data.to_pos.map(from_wasm_block_position),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerPreLoginEvent {
    type Wit = PlayerPreLoginEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let kick_message = state
            .add(self.kick_message.clone())
            .expect("failed to add text-component resource");
        Ok(Self::Wit {
            player_name: self.player_name.clone(),
            player_uuid: self.player_uuid.to_string(),
            ip_address: self.ip_address.to_string(),
            kick_message,
            cancelled: self.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        let returned = Self::from_wasm_event(data, state)?;
        self.cancelled = returned.cancelled;
        self.kick_message = returned.kick_message;
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player_name: data.player_name,
            player_uuid: data.player_uuid.parse().unwrap_or_default(),
            ip_address: data.ip_address.parse().unwrap_or_else(|_| {
                std::net::SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 0)
            }),
            kick_message: consume_text_component(state, &data.kick_message),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerSpawnChangeEvent {
    type Wit = PlayerSpawnChangeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        Ok(Self::Wit {
            player,
            new_spawn: self.new_spawn.map(to_wasm_block_position),
            forced: self.forced,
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
        self.new_spawn = data.new_spawn.map(from_wasm_block_position);
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            player: consume_player(state, &data.player),
            new_spawn: data.new_spawn.map(from_wasm_block_position),
            forced: data.forced,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PlayerTakeLecternBookEvent {
    type Wit = PlayerTakeLecternBookEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = state
            .add(self.player.clone())
            .expect("failed to add player resource");
        let book = state
            .add(Arc::new(Mutex::new(self.book.clone())))
            .expect("failed to add item stack resource");
        Ok(Self::Wit {
            player,
            block_pos: to_wasm_block_position(self.block_pos),
            book,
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
