use std::sync::Arc;
use tokio::sync::Mutex;

use crate::state::PluginHostState;
use crate::{
    events::{
        CleanupEvent, ToFromWasmEvent, consume_player, consume_world, from_wasm_block_position,
        from_wasm_position, to_wasm_block_position, to_wasm_position,
    },
    living_entity::{from_wit_damage_type, to_wit_damage_type},
    pumpkin::plugin::event::{
        CreatureSpawnEvent as CreatureSpawnEventData,
        EntityDamageByBlockEvent as EntityDamageByBlockEventData,
        EntityDamageByEntityEvent as EntityDamageByEntityEventData,
        EntityDamageEvent as EntityDamageEventData, EntityDyeEvent as EntityDyeEventData,
        EntityExplodeEvent as EntityExplodeEventData,
        EntityPortalExitEvent as EntityPortalExitEventData,
        EntityTargetEvent as EntityTargetEventData, PiglinBarterEvent as PiglinBarterEventData,
        TargetReason as WitTargetReason,
    },
};
use pumpkin_core::plugin::entity::{
    creature_spawn::CreatureSpawnEvent, entity_damage::EntityDamageEvent,
    entity_damage_by_block::EntityDamageByBlockEvent,
    entity_damage_by_entity::EntityDamageByEntityEvent, entity_portal_exit::EntityPortalExitEvent,
    entity_target::TargetReason, piglin_barter::PiglinBarterEvent,
};

impl ToFromWasmEvent for EntityDamageEvent {
    type Wit = EntityDamageEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            entity_id: self.entity_id,
            damage: self.damage,
            damage_type: to_wit_damage_type(&self.damage_type),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            entity_id: data.entity_id,
            damage: data.damage,
            damage_type: from_wit_damage_type(data.damage_type),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for pumpkin_core::plugin::api::events::entity::entity_dye::EntityDyeEvent {
    type Wit = EntityDyeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let player = self.player.as_ref().and_then(|p| state.add(p.clone()).ok());
        Ok(Self::Wit {
            entity_id: self.entity_id,
            color: format!("{:?}", self.color),
            player,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            entity_id: data.entity_id,
            color: pumpkin_core::plugin::api::events::entity::entity_dye::DyeColor::White,
            player: data.player.map(|p| consume_player(state, &p)),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::entity::entity_explode::EntityExplodeEvent
{
    type Wit = EntityExplodeEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            entity_id: self.entity_id,
            position: to_wasm_position(self.position),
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
            entity_id: data.entity_id,
            position: pumpkin_util::math::vector3::Vector3::new(
                data.position.0,
                data.position.1,
                data.position.2,
            ),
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

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::entity::entity_target::EntityTargetEvent
{
    type Wit = EntityTargetEventData;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            entity_id: self.entity_id,
            target_id: self.target_id,
            reason: to_wit_target_reason(self.reason),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            entity_id: data.entity_id,
            target_id: data.target_id,
            reason: from_wit_target_reason(data.reason),
            cancelled: data.cancelled,
        })
    }
}

const fn to_wit_target_reason(reason: TargetReason) -> WitTargetReason {
    match reason {
        TargetReason::ClosestPlayer => WitTargetReason::ClosestPlayer,
        TargetReason::ClosestEntity => WitTargetReason::ClosestEntity,
        TargetReason::RandomTarget => WitTargetReason::RandomTarget,
        TargetReason::TargetAttackedEntity => WitTargetReason::TargetAttackedEntity,
        TargetReason::TargetAttackedNearbyEntity => WitTargetReason::TargetAttackedNearbyEntity,
        TargetReason::TargetAttackedOwner => WitTargetReason::TargetAttackedOwner,
        TargetReason::OwnerAttackedTarget => WitTargetReason::OwnerAttackedTarget,
        TargetReason::PigZombieTarget => WitTargetReason::PigZombieTarget,
        TargetReason::Angry => WitTargetReason::Angry,
        TargetReason::ForgotTarget => WitTargetReason::ForgotTarget,
        TargetReason::Fleeing => WitTargetReason::Fleeing,
        TargetReason::Unknown => WitTargetReason::Unknown,
    }
}

const fn from_wit_target_reason(reason: WitTargetReason) -> TargetReason {
    match reason {
        WitTargetReason::ClosestPlayer => TargetReason::ClosestPlayer,
        WitTargetReason::ClosestEntity => TargetReason::ClosestEntity,
        WitTargetReason::RandomTarget => TargetReason::RandomTarget,
        WitTargetReason::TargetAttackedEntity => TargetReason::TargetAttackedEntity,
        WitTargetReason::TargetAttackedNearbyEntity => TargetReason::TargetAttackedNearbyEntity,
        WitTargetReason::TargetAttackedOwner => TargetReason::TargetAttackedOwner,
        WitTargetReason::OwnerAttackedTarget => TargetReason::OwnerAttackedTarget,
        WitTargetReason::PigZombieTarget => TargetReason::PigZombieTarget,
        WitTargetReason::Angry => TargetReason::Angry,
        WitTargetReason::ForgotTarget => TargetReason::ForgotTarget,
        WitTargetReason::Fleeing => TargetReason::Fleeing,
        WitTargetReason::Unknown => TargetReason::Unknown,
    }
}

impl ToFromWasmEvent for CreatureSpawnEvent {
    type Wit = CreatureSpawnEventData;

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
            entity_id: self.entity_id,
            entity_type: self.entity_type.clone(),
            position: to_wasm_position(self.position),
            target_world,
            spawn_reason: self.spawn_reason.clone(),
            player,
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
            entity_id: data.entity_id,
            entity_type: data.entity_type,
            position: from_wasm_position(data.position),
            world: consume_world(state, &data.target_world),
            spawn_reason: data.spawn_reason,
            player: data.player.map(|player| consume_player(state, &player)),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for EntityDamageByBlockEvent {
    type Wit = EntityDamageByBlockEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            entity_id: self.entity_id,
            damager_pos: self.damager_pos.map(to_wasm_block_position),
            damage: self.damage,
            cause: self.cause.clone(),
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
        self.damage = data.damage;
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            entity_id: data.entity_id,
            damager_pos: data.damager_pos.map(from_wasm_block_position),
            damage: data.damage,
            cause: data.cause,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for EntityDamageByEntityEvent {
    type Wit = EntityDamageByEntityEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");
        Ok(Self::Wit {
            target_world,
            entity_id: self.entity_id,
            damager_id: self.damager_id,
            shooter_uuid: self.shooter_uuid.as_ref().map(
                <crate::bindings::pumpkin::plugin::uuid::Uuid as crate::uuid::UuidExt>::to_wit,
            ),
            damage: self.damage,
            cause: self.cause.clone(),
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
        self.damage = data.damage;
        Ok(())
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            world: consume_world(state, &data.target_world),
            entity_id: data.entity_id,
            damager_id: data.damager_id,
            shooter_uuid: data.shooter_uuid.as_ref().map(
                <crate::bindings::pumpkin::plugin::uuid::Uuid as crate::uuid::UuidExt>::from_wit,
            ),
            damage: data.damage,
            cause: data.cause,
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for PiglinBarterEvent {
    type Wit = PiglinBarterEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let input_item = state
            .add(Arc::new(Mutex::new(self.input_item.clone())))
            .expect("failed to add item stack resource");
        let outcome = self
            .outcome
            .iter()
            .map(|i| {
                state
                    .add(Arc::new(Mutex::new(i.clone())))
                    .expect("failed to add item stack resource")
            })
            .collect();
        Ok(Self::Wit {
            entity_id: self.entity_id,
            input_item,
            outcome,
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

impl ToFromWasmEvent for EntityPortalExitEvent {
    type Wit = EntityPortalExitEventData;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            entity_id: self.entity_id,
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

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            entity_id: data.entity_id,
            from_pos: from_wasm_block_position(data.from_pos),
            to_pos: data.to_pos.map(from_wasm_block_position),
            cancelled: data.cancelled,
        })
    }
}
