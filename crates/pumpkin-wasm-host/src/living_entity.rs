use crate::pumpkin::plugin::{
    attributes::{
        Attribute, AttributeModifier as WitAttributeModifier,
        ModifierOperation as WitModifierOperation,
    },
    damage_types::DamageType as WitDamageType,
    status_effect::{
        StatusEffectInstance as WitStatusEffectInstance, StatusEffectType as WitStatusEffectType,
    },
    world::{EquipmentSlot as WitEquipmentSlot, HostLivingEntity, LivingEntity as WitLivingEntity},
};
use crate::state::PluginHostState;
use wasmtime::component::Resource;

#[must_use]
pub const fn from_wit_attribute(attr: Attribute) -> &'static pumpkin_data::attributes::Attributes {
    use pumpkin_data::attributes::Attributes;
    match attr {
        Attribute::AirDragModifier => &Attributes::AIR_DRAG_MODIFIER,
        Attribute::Armor => &Attributes::ARMOR,
        Attribute::ArmorToughness => &Attributes::ARMOR_TOUGHNESS,
        Attribute::AttackDamage => &Attributes::ATTACK_DAMAGE,
        Attribute::AttackKnockback => &Attributes::ATTACK_KNOCKBACK,
        Attribute::AttackSpeed => &Attributes::ATTACK_SPEED,
        Attribute::BelowNameDistance => &Attributes::BELOW_NAME_DISTANCE,
        Attribute::BlockBreakSpeed => &Attributes::BLOCK_BREAK_SPEED,
        Attribute::BlockInteractionRange => &Attributes::BLOCK_INTERACTION_RANGE,
        Attribute::Bounciness => &Attributes::BOUNCINESS,
        Attribute::BurningTime => &Attributes::BURNING_TIME,
        Attribute::CameraDistance => &Attributes::CAMERA_DISTANCE,
        Attribute::ExplosionKnockbackResistance => &Attributes::EXPLOSION_KNOCKBACK_RESISTANCE,
        Attribute::EntityInteractionRange => &Attributes::ENTITY_INTERACTION_RANGE,
        Attribute::FallDamageMultiplier => &Attributes::FALL_DAMAGE_MULTIPLIER,
        Attribute::FlyingSpeed => &Attributes::FLYING_SPEED,
        Attribute::FollowRange => &Attributes::FOLLOW_RANGE,
        Attribute::FrictionModifier => &Attributes::FRICTION_MODIFIER,
        Attribute::Gravity => &Attributes::GRAVITY,
        Attribute::JumpStrength => &Attributes::JUMP_STRENGTH,
        Attribute::KnockbackResistance => &Attributes::KNOCKBACK_RESISTANCE,
        Attribute::Luck => &Attributes::LUCK,
        Attribute::MaxAbsorption => &Attributes::MAX_ABSORPTION,
        Attribute::MaxHealth => &Attributes::MAX_HEALTH,
        Attribute::MiningEfficiency => &Attributes::MINING_EFFICIENCY,
        Attribute::MovementEfficiency => &Attributes::MOVEMENT_EFFICIENCY,
        Attribute::MovementSpeed => &Attributes::MOVEMENT_SPEED,
        Attribute::NameTagDistance => &Attributes::NAME_TAG_DISTANCE,
        Attribute::OxygenBonus => &Attributes::OXYGEN_BONUS,
        Attribute::SafeFallDistance => &Attributes::SAFE_FALL_DISTANCE,
        Attribute::Scale => &Attributes::SCALE,
        Attribute::SneakingSpeed => &Attributes::SNEAKING_SPEED,
        Attribute::SpawnReinforcements => &Attributes::SPAWN_REINFORCEMENTS,
        Attribute::StepHeight => &Attributes::STEP_HEIGHT,
        Attribute::SubmergedMiningSpeed => &Attributes::SUBMERGED_MINING_SPEED,
        Attribute::SweepingDamageRatio => &Attributes::SWEEPING_DAMAGE_RATIO,
        Attribute::TemptRange => &Attributes::TEMPT_RANGE,
        Attribute::WaterMovementEfficiency => &Attributes::WATER_MOVEMENT_EFFICIENCY,
        Attribute::WaypointTransmitRange => &Attributes::WAYPOINT_TRANSMIT_RANGE,
        Attribute::WaypointReceiveRange => &Attributes::WAYPOINT_RECEIVE_RANGE,
    }
}

#[must_use]
pub const fn from_wit_modifier_op(
    op: WitModifierOperation,
) -> pumpkin_core::entity::attributes::ModifierOperation {
    match op {
        WitModifierOperation::Add => pumpkin_core::entity::attributes::ModifierOperation::Add,
        WitModifierOperation::MultiplyBase => {
            pumpkin_core::entity::attributes::ModifierOperation::MultiplyBase
        }
        WitModifierOperation::MultiplyTotal => {
            pumpkin_core::entity::attributes::ModifierOperation::MultiplyTotal
        }
    }
}

#[must_use]
pub const fn to_wit_modifier_op(
    op: pumpkin_core::entity::attributes::ModifierOperation,
) -> WitModifierOperation {
    match op {
        pumpkin_core::entity::attributes::ModifierOperation::Add => WitModifierOperation::Add,
        pumpkin_core::entity::attributes::ModifierOperation::MultiplyBase => {
            WitModifierOperation::MultiplyBase
        }
        pumpkin_core::entity::attributes::ModifierOperation::MultiplyTotal => {
            WitModifierOperation::MultiplyTotal
        }
    }
}

#[must_use]
pub const fn from_wit_equipment_slot(
    slot: WitEquipmentSlot,
) -> pumpkin_data::data_component_impl::EquipmentSlot {
    use pumpkin_data::data_component_impl::EquipmentSlot;
    match slot {
        WitEquipmentSlot::MainHand => EquipmentSlot::MAIN_HAND,
        WitEquipmentSlot::OffHand => EquipmentSlot::OFF_HAND,
        WitEquipmentSlot::Feet => EquipmentSlot::FEET,
        WitEquipmentSlot::Legs => EquipmentSlot::LEGS,
        WitEquipmentSlot::Chest => EquipmentSlot::CHEST,
        WitEquipmentSlot::Head => EquipmentSlot::HEAD,
        WitEquipmentSlot::Body => EquipmentSlot::BODY,
        WitEquipmentSlot::Saddle => EquipmentSlot::SADDLE,
    }
}

#[must_use]
pub const fn to_wit_damage_type(damage_type: &pumpkin_data::damage::DamageType) -> WitDamageType {
    // SAFETY: WIT enum is generated in the same order as the internal enum / id
    unsafe { std::mem::transmute(damage_type.id) }
}

#[must_use]
pub fn from_wit_damage_type(wit: WitDamageType) -> pumpkin_data::damage::DamageType {
    pumpkin_data::damage::DamageType::from_id(wit as u8)
        .unwrap_or(pumpkin_data::damage::DamageType::GENERIC)
}

impl HostLivingEntity for PluginHostState {
    fn drop(&mut self, rep: Resource<WitLivingEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}
impl From<WitEquipmentSlot> for pumpkin_data::data_component_impl::EquipmentSlot {
    fn from(slot: WitEquipmentSlot) -> Self {
        from_wit_equipment_slot(slot)
    }
}
impl From<WitDamageType> for pumpkin_data::damage::DamageType {
    fn from(value: WitDamageType) -> Self {
        from_wit_damage_type(value)
    }
}
impl From<WitAttributeModifier> for pumpkin_core::entity::attributes::Modifier {
    fn from(modifier: WitAttributeModifier) -> Self {
        Self {
            id: modifier.id,
            amount: modifier.amount,
            operation: from_wit_modifier_op(modifier.operation),
        }
    }
}
impl From<pumpkin_core::entity::attributes::Modifier> for WitAttributeModifier {
    fn from(modifier: pumpkin_core::entity::attributes::Modifier) -> Self {
        Self {
            id: modifier.id,
            amount: modifier.amount,
            operation: to_wit_modifier_op(modifier.operation),
        }
    }
}
impl From<WitStatusEffectType> for pumpkin_data::status_effect::EffectType {
    fn from(kind: WitStatusEffectType) -> Self {
        crate::status_effect::from_wasm_status_effect_type(kind)
    }
}
impl From<WitStatusEffectInstance> for pumpkin_plugin_host::living::EffectView {
    fn from(value: WitStatusEffectInstance) -> Self {
        Self {
            kind: value.effect_type.into(),
            duration: value.duration,
            amplifier: value.amplifier,
            ambient: value.ambient,
            show_particles: value.show_particles,
            show_icon: value.show_icon,
        }
    }
}
impl From<pumpkin_plugin_host::living::EffectView> for WitStatusEffectInstance {
    fn from(value: pumpkin_plugin_host::living::EffectView) -> Self {
        Self {
            effect_type: crate::status_effect::to_wasm_status_effect_type(value.kind),
            duration: value.duration,
            amplifier: value.amplifier,
            ambient: value.ambient,
            show_particles: value.show_particles,
            show_icon: value.show_icon,
        }
    }
}
