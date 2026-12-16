use crate::pumpkin::plugin::event::TargetReason as WitTargetReason;
use pumpkin_core::plugin::entity::entity_target::TargetReason;

pub(super) const fn to_wit_target_reason(reason: TargetReason) -> WitTargetReason {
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

pub(super) const fn from_wit_target_reason(reason: WitTargetReason) -> TargetReason {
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

#[cfg(test)]
mod tests {
    use crate::events::{PluginHostState, ToFromWasmEvent};
    use pumpkin_core::plugin::entity::entity_dye::{DyeColor, EntityDyeEvent};

    #[test]
    fn dye_getter_exposes_color_but_v02_reconstructs_white() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let mut event = EntityDyeEvent::new(4, DyeColor::LightBlue, None);
        let mut returned = event.to_wasm_event(&mut state)?;
        assert_eq!(returned.color, "LightBlue");
        returned.color = "Red".into();
        returned.cancelled = true;
        event.apply_wasm_event(returned, &mut state)?;
        assert_eq!(event.color, DyeColor::White);
        assert!(event.cancelled);
        Ok(())
    }
}
