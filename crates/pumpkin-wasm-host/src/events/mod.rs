use std::sync::Arc;

use pumpkin_data::{Block, entity::EntityType};
use pumpkin_inventory::screen_handler::ClickType;
use pumpkin_protocol::java::server::play::ActionType;
use pumpkin_util::{
    GameMode, Hand,
    math::{position::BlockPos, vector3::Vector3},
};
use wasmtime::component::Resource;

use crate::pumpkin::{
    self,
    plugin::event::{Event as WasmEvent, EventType},
};
use crate::{plugin::WasmPlugin, state::PluginHostState};
use pumpkin_core::{
    entity::player::Player,
    plugin::{BoxFuture, DynEventHandler, EventPriority, Payload, QueuedEvent},
    server::Server,
    world::World,
};

pub mod block;
pub mod cleanup;
pub mod dialog;
pub mod enchantment;
pub mod entity;
pub mod hanging;
pub mod inventory;
pub mod player;
pub mod server;
pub mod world;

pub use cleanup::*;

impl pumpkin::plugin::event::Host for PluginHostState {}

fn map_event_resources<I: Iterator, T: CleanupEvent>(
    state: &mut PluginHostState,
    values: I,
    mut add: impl FnMut(&mut PluginHostState, I::Item) -> wasmtime::Result<T>,
) -> wasmtime::Result<Vec<T>> {
    let mut handles = Vec::with_capacity(values.size_hint().0);
    for value in values {
        match add(state, value) {
            Ok(handle) => handles.push(handle),
            Err(error) => {
                handles.cleanup_event(state);
                return Err(error);
            }
        }
    }
    Ok(handles)
}

fn consume_event_resources<T: CleanupEvent, V>(
    state: &mut PluginHostState,
    handles: Vec<T>,
    mut take: impl FnMut(&mut PluginHostState, T) -> wasmtime::Result<V>,
) -> wasmtime::Result<Vec<V>> {
    let mut values = Vec::with_capacity(handles.len());
    let mut handles = handles.into_iter();
    while let Some(handle) = handles.next() {
        match take(state, handle) {
            Ok(value) => values.push(value),
            Err(error) => {
                for remaining in handles {
                    remaining.cleanup_event(state);
                }
                return Err(error);
            }
        }
    }
    Ok(values)
}

fn take_event_resource<T: crate::state::FromResource>(
    state: &mut PluginHostState,
    resource: Resource<T>,
) -> wasmtime::Result<T::Internal> {
    if !resource.owned() {
        return Err(wasmtime::Error::msg("expected an owned event resource"));
    }
    // ResourceTable::delete removes the entry before checking its type.
    state.get(&resource)?;
    state.take(resource)
}

fn take_event(
    state: &mut PluginHostState,
    event: &Resource<WasmEvent>,
) -> wasmtime::Result<QueuedEvent> {
    state
        .get_mut(event)?
        .take()
        .ok_or_else(|| wasmtime::Error::msg("event resource is empty"))
}

fn get_event_inner<E: Payload + ToFromWasmEvent + 'static>(
    state: &mut PluginHostState,
    event: &Resource<WasmEvent>,
) -> wasmtime::Result<Result<E::Wit, ()>> {
    let handle = take_event(state, event)?;

    let result = handle
        .read::<E>()
        .map_or_else(|| Ok(Err(())), |value| value.to_wasm_event(state).map(Ok));

    match state.get_mut(event) {
        Ok(slot) => {
            if slot.is_some() {
                if let Ok(Ok(data)) = result {
                    data.cleanup_event(state);
                }
                return Err(wasmtime::Error::msg("event resource isn't empty"));
            }
            slot.replace(handle);
        }
        Err(error) => {
            if let Ok(Ok(data)) = result {
                data.cleanup_event(state);
            }
            return Err(error);
        }
    }

    result
}

fn set_event_inner<E: Payload + ToFromWasmEvent + 'static>(
    state: &mut PluginHostState,
    event: &Resource<WasmEvent>,
    data: E::Wit,
) -> wasmtime::Result<Result<(), ()>> {
    let mut handle = match take_event(state, event) {
        Ok(handle) => handle,
        Err(error) => {
            data.cleanup_event(state);
            return Err(error);
        }
    };

    let result = if let Some(value) = handle.write::<E>() {
        value.apply_wasm_event(data, state).map(Ok)
    } else {
        data.cleanup_event(state);
        Ok(Err(()))
    };

    match state.get_mut(event) {
        Ok(slot) => {
            if slot.is_some() {
                return Err(wasmtime::Error::msg("event resource isn't empty"));
            }
            slot.replace(handle);
        }
        Err(error) => {
            return Err(error);
        }
    }

    result
}

macro_rules! impl_event_getter_setter {
    ($event_type:path, $getter:ident, $setter:ident) => {
        fn $getter(
            &mut self,
            event: Resource<WasmEvent>,
        ) -> wasmtime::Result<Result<<$event_type as ToFromWasmEvent>::Wit, ()>> {
            get_event_inner::<$event_type>(self, &event)
        }

        fn $setter(
            &mut self,
            event: Resource<pumpkin::plugin::event::Event>,
            data: <$event_type as ToFromWasmEvent>::Wit,
        ) -> wasmtime::Result<Result<(), ()>> {
            set_event_inner::<$event_type>(self, &event, data)
        }
    };
}

// Keep dispatch names and resource accessors tied to the same core payload.
macro_rules! host_events {
    ($($variant:ident => $payload:path, $getter:ident, $setter:ident, $record:ident { $($field:ident),* };)*) => {
        $(
            impl CleanupEvent for pumpkin::plugin::event::$record {
                fn cleanup_event(&self, _state: &mut PluginHostState) {
                    $(self.$field.cleanup_event(_state);)*
                }
            }
        )*

        pub(crate) fn event_type_to_name(event_type: EventType) -> &'static str {
            match event_type {
                $(EventType::$variant => <$payload>::get_name_static(),)*
            }
        }

        impl pumpkin::plugin::event::HostEvent for PluginHostState {
            fn drop(&mut self, rep: Resource<WasmEvent>) -> wasmtime::Result<()> {
                self.drop(rep)
            }

            $(impl_event_getter_setter!($payload, $getter, $setter);)*
        }
    };
}

include!(concat!(env!("OUT_DIR"), "/event_bindings.rs"));

pub struct WasmPluginEventHandler {
    pub handler_id: u32,
    pub priority: EventPriority,
    pub blocking: bool,
    pub plugin: Arc<WasmPlugin>,
    pub source: String,
}

pub trait ToFromWasmEvent {
    type Wit: CleanupEvent;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit>;

    // Some events can only update a live payload, e.g. those with entity references.
    fn from_wasm_event(event: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self>
    where
        Self: Sized,
    {
        event.cleanup_event(state);
        Err(wasmtime::Error::msg("event requires an existing payload"))
    }

    fn apply_wasm_event(
        &mut self,
        event: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()>
    where
        Self: Sized,
    {
        *self = Self::from_wasm_event(event, state)?;
        Ok(())
    }
}

pub(super) const fn to_wasm_position(position: Vector3<f64>) -> pumpkin::plugin::common::Position {
    (position.x, position.y, position.z)
}

pub(super) const fn from_wasm_position(
    position: pumpkin::plugin::common::Position,
) -> Vector3<f64> {
    Vector3::new(position.0, position.1, position.2)
}

pub(super) const fn to_wasm_block_position(
    position: BlockPos,
) -> pumpkin::plugin::common::BlockPos {
    pumpkin::plugin::common::BlockPos {
        x: position.0.x,
        y: position.0.y,
        z: position.0.z,
    }
}

pub(super) const fn from_wasm_block_position(
    position: pumpkin::plugin::common::BlockPos,
) -> BlockPos {
    BlockPos::new(position.x, position.y, position.z)
}

pub(super) fn to_wasm_block_name(block: &'static Block) -> String {
    format!("minecraft:{}", block.name)
}

pub(super) fn from_wasm_block_name(block_name: &str) -> &'static Block {
    Block::from_registry_key(block_name.strip_prefix("minecraft:").unwrap_or(block_name))
        .unwrap_or(&Block::AIR)
}

pub(super) fn to_wasm_entity_type(entity_type: &'static EntityType) -> String {
    format!("minecraft:{}", entity_type.resource_name)
}

pub(super) fn from_wasm_entity_type(entity_type: &str) -> &'static EntityType {
    EntityType::from_name(
        entity_type
            .strip_prefix("minecraft:")
            .unwrap_or(entity_type),
    )
    .unwrap_or(&EntityType::PLAYER)
}

pub(super) const fn to_wasm_hand(hand: Hand) -> pumpkin::plugin::common::Hand {
    match hand {
        Hand::Left => pumpkin::plugin::common::Hand::Left,
        Hand::Right => pumpkin::plugin::common::Hand::Right,
    }
}

pub(super) const fn from_wasm_hand(hand: pumpkin::plugin::common::Hand) -> Hand {
    match hand {
        pumpkin::plugin::common::Hand::Left => Hand::Left,
        pumpkin::plugin::common::Hand::Right => Hand::Right,
    }
}

pub(super) const fn to_wasm_entity_interaction_action(
    action: ActionType,
) -> pumpkin::plugin::event::EntityInteractionAction {
    match action {
        ActionType::Interact => pumpkin::plugin::event::EntityInteractionAction::Interact,
        ActionType::Attack => pumpkin::plugin::event::EntityInteractionAction::Attack,
        ActionType::InteractAt => pumpkin::plugin::event::EntityInteractionAction::InteractAt,
    }
}

pub(super) const fn from_wasm_entity_interaction_action(
    action: pumpkin::plugin::event::EntityInteractionAction,
) -> ActionType {
    match action {
        pumpkin::plugin::event::EntityInteractionAction::Interact => ActionType::Interact,
        pumpkin::plugin::event::EntityInteractionAction::Attack => ActionType::Attack,
        pumpkin::plugin::event::EntityInteractionAction::InteractAt => ActionType::InteractAt,
    }
}

pub(super) const fn to_wasm_game_mode(game_mode: GameMode) -> pumpkin::plugin::common::GameMode {
    match game_mode {
        GameMode::Survival => pumpkin::plugin::common::GameMode::Survival,
        GameMode::Creative => pumpkin::plugin::common::GameMode::Creative,
        GameMode::Adventure => pumpkin::plugin::common::GameMode::Adventure,
        GameMode::Spectator => pumpkin::plugin::common::GameMode::Spectator,
    }
}

pub(super) const fn from_wasm_game_mode(game_mode: pumpkin::plugin::common::GameMode) -> GameMode {
    match game_mode {
        pumpkin::plugin::common::GameMode::Survival => GameMode::Survival,
        pumpkin::plugin::common::GameMode::Creative => GameMode::Creative,
        pumpkin::plugin::common::GameMode::Adventure => GameMode::Adventure,
        pumpkin::plugin::common::GameMode::Spectator => GameMode::Spectator,
    }
}

pub(super) const fn to_wasm_click_type(click_type: ClickType) -> pumpkin::plugin::gui::ClickType {
    match click_type {
        ClickType::Left => pumpkin::plugin::gui::ClickType::Left,
        ClickType::Right => pumpkin::plugin::gui::ClickType::Right,
        ClickType::ShiftLeft => pumpkin::plugin::gui::ClickType::ShiftLeft,
        ClickType::ShiftRight => pumpkin::plugin::gui::ClickType::ShiftRight,
        ClickType::Middle => pumpkin::plugin::gui::ClickType::Middle,
        ClickType::Drop => pumpkin::plugin::gui::ClickType::Drop,
        ClickType::ControlDrop => pumpkin::plugin::gui::ClickType::ControlDrop,
        ClickType::DoubleClick => pumpkin::plugin::gui::ClickType::DoubleClick,
        ClickType::NumberKey(_) => pumpkin::plugin::gui::ClickType::NumberKey,
        ClickType::Unknown => pumpkin::plugin::gui::ClickType::Unknown,
    }
}

pub(super) const fn from_wasm_click_type(click_type: pumpkin::plugin::gui::ClickType) -> ClickType {
    match click_type {
        pumpkin::plugin::gui::ClickType::Left => ClickType::Left,
        pumpkin::plugin::gui::ClickType::Right => ClickType::Right,
        pumpkin::plugin::gui::ClickType::ShiftLeft => ClickType::ShiftLeft,
        pumpkin::plugin::gui::ClickType::ShiftRight => ClickType::ShiftRight,
        pumpkin::plugin::gui::ClickType::Middle => ClickType::Middle,
        pumpkin::plugin::gui::ClickType::Drop => ClickType::Drop,
        pumpkin::plugin::gui::ClickType::ControlDrop => ClickType::ControlDrop,
        pumpkin::plugin::gui::ClickType::DoubleClick => ClickType::DoubleClick,
        pumpkin::plugin::gui::ClickType::NumberKey => ClickType::NumberKey(0), // Default to 0
        pumpkin::plugin::gui::ClickType::Unknown => ClickType::Unknown,
    }
}

pub(super) fn consume_player(
    state: &mut PluginHostState,
    player: &Resource<pumpkin::plugin::player::Player>,
) -> Arc<Player> {
    state
        .resource_table
        .delete::<Arc<Player>>(Resource::new_own(player.rep()))
        .expect("invalid player resource handle")
}

pub(super) fn consume_text_component(
    state: &mut PluginHostState,
    text_component: &Resource<pumpkin::plugin::text::TextComponent>,
) -> pumpkin_util::text::TextComponent {
    state
        .resource_table
        .delete::<pumpkin_util::text::TextComponent>(Resource::new_own(text_component.rep()))
        .expect("invalid text-component resource handle")
}

pub(super) fn consume_world(
    state: &mut PluginHostState,
    world: &Resource<pumpkin::plugin::world::World>,
) -> Arc<World> {
    state
        .resource_table
        .delete::<Arc<World>>(Resource::new_own(world.rep()))
        .expect("invalid world resource handle")
}

impl DynEventHandler for WasmPluginEventHandler {
    fn handle_dyn<'a>(&'a self, server: &'a Arc<Server>, event: QueuedEvent) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let server = Arc::clone(server);
            let handler_id = self.handler_id;
            let plugin = Arc::clone(&self.plugin);
            let packet_writer = pumpkin_core::net::bedrock::current_packet_writer();
            let result = self
                .plugin
                .store
                .call_guest_from_packet_writer(packet_writer, move |mut guest| {
                    Box::pin(async move {
                        let owned =
                            guest.with(|mut store| store.data_mut().add::<WasmEvent>(Some(event)))?;
                        let server_resource = guest.with(|mut store| store.data_mut().add(server));
                        let result = match server_resource {
                            Ok(server) => {
                                let borrow = Resource::new_borrow(owned.rep());
                                plugin
                                    .instance::<crate::Plugin>()
                                    .call_handle_event(&mut guest, handler_id, server, borrow)
                                    .await
                            }
                            Err(error) => Err(error),
                        };
                        let cleanup = guest.with(|mut store| store.data_mut().drop(owned));
                        if let Err(error) = &cleanup {
                            tracing::error!(handler_id, %error, "Failed to remove Wasm event resource");
                        }
                        result.and(cleanup)
                    })
                })
                .await;
            if let Err(error) = result {
                tracing::error!(handler_id, %error, "Wasm event dispatch failed");
            }
        })
    }

    fn get_priority(&self) -> &pumpkin_core::plugin::EventPriority {
        &self.priority
    }

    fn is_blocking(&self) -> bool {
        self.blocking
    }

    fn source(&self) -> Option<&str> {
        Some(&self.source)
    }
}

#[cfg(test)]
mod tests {
    use super::{CleanupEvent, PluginHostState, ToFromWasmEvent};
    use pumpkin_core::plugin::{
        server::server_broadcast::ServerBroadcastEvent, vehicle::vehicle_move::VehicleMoveEvent,
    };
    use pumpkin_util::{math::vector3::Vector3, text::TextComponent};

    #[test]
    fn failed_broadcast_allocation_releases_the_first_handle() {
        let mut state = PluginHostState::new();
        state.resource_table.set_max_capacity(1);
        let event =
            ServerBroadcastEvent::new(TextComponent::text("hello"), TextComponent::text("server"));
        assert!(event.to_wasm_event(&mut state).is_err());
        assert!(state.resource_table.is_empty());
    }

    #[test]
    fn stale_list_entry_does_not_leak_later_handles() -> wasmtime::Result<()> {
        use crate::pumpkin::plugin::text::TextComponent as TextResource;
        let mut state = PluginHostState::new();
        let handles =
            super::map_event_resources(&mut state, ["a", "b", "c"].into_iter(), |state, text| {
                state.add::<TextResource>(TextComponent::text(text))
            })?;
        handles[1].cleanup_event(&mut state);
        assert!(
            super::consume_event_resources(&mut state, handles, super::take_event_resource)
                .is_err()
        );
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn stale_handle_rejects_replacement_and_consumes_remaining_handles() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let mut event =
            ServerBroadcastEvent::new(TextComponent::text("hello"), TextComponent::text("server"));
        let data = event.to_wasm_event(&mut state)?;
        data.message.cleanup_event(&mut state);
        let slot = state.add::<super::WasmEvent>(None)?;
        assert!(event.apply_wasm_event(data, &mut state).is_err());
        state.drop(slot)?;
        assert_eq!(event.message, TextComponent::text("hello"));
        assert_eq!(event.sender, TextComponent::text("server"));
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn replacement_consumes_returned_handles_in_guest_order() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let mut event =
            ServerBroadcastEvent::new(TextComponent::text("hello"), TextComponent::text("server"));
        let mut data = event.to_wasm_event(&mut state)?;
        assert_eq!(state.get(&data.message)?, &event.message);
        assert_eq!(state.get(&data.sender)?, &event.sender);
        std::mem::swap(&mut data.message, &mut data.sender);
        event.apply_wasm_event(data, &mut state)?;
        assert_eq!(event.message, TextComponent::text("server"));
        assert_eq!(event.sender, TextComponent::text("hello"));
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn selective_writeback_maps_positions_and_preserves_vehicle_id() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let mut event =
            VehicleMoveEvent::new(7, Vector3::new(1., 2., 3.), Vector3::new(4., 5., 6.));
        let mut data = event.to_wasm_event(&mut state)?;
        assert_eq!(data.from_position, (1., 2., 3.));
        data.vehicle_id = 8;
        data.to_position = (9., 10., 11.);
        data.cancelled = true;
        event.apply_wasm_event(data, &mut state)?;
        assert_eq!(event.vehicle_id, 7);
        assert_eq!(event.to, Vector3::new(9., 10., 11.));
        assert!(event.cancelled);
        Ok(())
    }
}
