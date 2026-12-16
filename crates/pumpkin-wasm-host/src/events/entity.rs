use crate::state::PluginHostState;
use crate::{
    events::{CleanupEvent, ToFromWasmEvent, consume_player, consume_world},
    living_entity::{from_wit_damage_type, to_wit_damage_type},
    pumpkin::plugin::event::{
        EntityDamageByEntityEvent as EntityDamageByEntityEventData,
        EntityDamageEvent as EntityDamageEventData, EntityDyeEvent as EntityDyeEventData,
        EntityTargetEvent as EntityTargetEventData, TargetReason as WitTargetReason,
    },
};
use pumpkin_core::plugin::entity::{
    entity_damage::EntityDamageEvent, entity_damage_by_entity::EntityDamageByEntityEvent,
    entity_target::TargetReason,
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
