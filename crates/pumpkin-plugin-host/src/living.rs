use crate::{HostResult, entity_queries};
use pumpkin_core::entity::{
    attributes::send_attribute_updates_for_living, living::LivingEntity as Living,
};
use pumpkin_macros::api;
use std::sync::{Arc, atomic::Ordering};

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type LivingEntity = crate::display::Entity;
#[api(resource = "world")]
pub type Mob = crate::display::Entity;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "world", constants = Self)]
pub type EquipmentSlot = pumpkin_data::data_component_impl::EquipmentSlot;
#[api(import = "attributes", name = "attribute")]
pub type Attribute = crate::item_stack::Attribute;
#[api(import = "attributes", name = "attribute-modifier", structural)]
pub type AttributeModifier = pumpkin_core::entity::attributes::Modifier;
#[api(import = "common", name = "hand")]
pub type Hand = crate::inventory::Hand;
#[api(import = "damage-types", name = "damage-type")]
pub type DamageType = pumpkin_data::damage::DamageType;

fn living(entity: &LivingEntity) -> HostResult<&Living> {
    entity.get_living_entity().ok_or("Expected a living entity")
}

/// Opens another handle to the same entity without consuming the living view.
#[api(resource_method)]
#[must_use]
pub fn as_entity(entity: &LivingEntity) -> Entity {
    entity.clone()
}

/// Opens a mob view if the entity has AI.
#[api(resource_method)]
#[must_use]
pub fn as_mob(entity: &LivingEntity) -> Option<Mob> {
    entity_queries::as_mob(entity)
}

/// Returns health in points, excluding absorption.
#[api(resource_method)]
pub fn health(entity: &LivingEntity) -> HostResult<f32> {
    Ok(living(entity)?.health.load())
}

/// Clamps health to the current maximum and updates clients. This does not simulate damage.
#[api(resource_method)]
pub fn set_health(entity: &LivingEntity, health: f32) -> HostResult<()> {
    if let Some(player) = entity.get_player() {
        player.set_health(health);
    } else {
        living(entity)?.set_health(health);
    }
    Ok(())
}

/// Returns the effective maximum health including attribute modifiers.
#[api(resource_method)]
pub fn max_health(entity: &LivingEntity) -> HostResult<f32> {
    Ok(living(entity)?.get_max_health())
}

/// Sets the maximum health attribute and clamps current health if needed.
#[api(resource_method)]
pub fn set_max_health(entity: &LivingEntity, max_health: f32) -> HostResult<()> {
    if let Some(player) = entity.get_player() {
        player.set_max_health(max_health);
    } else {
        living(entity)?.set_max_health(max_health);
    }
    Ok(())
}

/// Applies healing and updates the player's health display when applicable.
#[api(blocking, resource_method)]
pub fn heal(entity: &LivingEntity, amount: f32) -> HostResult<()> {
    if let Some(player) = entity.get_player() {
        player.heal(amount);
    } else {
        living(entity)?.heal(amount);
    }
    Ok(())
}

/// Applies damage through the normal damage pipeline.
#[api(blocking, resource_method)]
pub fn damage(entity: &LivingEntity, amount: f32, damage_type: DamageType) {
    entity.damage(&**entity, amount, damage_type);
}

/// Tests the death flag. An entity can be removed without dying.
#[api(resource_method)]
pub fn is_dead(entity: &LivingEntity) -> HostResult<bool> {
    Ok(living(entity)?.dead.load(Ordering::Relaxed))
}

/// Returns the remaining hurt cooldown in ticks.
#[api(resource_method)]
pub fn hurt_cooldown(entity: &LivingEntity) -> HostResult<i32> {
    Ok(living(entity)?.hurt_cooldown.load(Ordering::Relaxed))
}

/// Sets the hurt cooldown in ticks.
#[api(resource_method)]
pub fn set_hurt_cooldown(entity: &LivingEntity, ticks: i32) -> HostResult<()> {
    living(entity)?
        .hurt_cooldown
        .store(ticks, Ordering::Relaxed);
    Ok(())
}

/// Returns the damage amount used for comparisons during the hurt cooldown.
#[api(resource_method)]
pub fn last_damage(entity: &LivingEntity) -> HostResult<f32> {
    Ok(living(entity)?.last_damage_taken.load())
}

/// Changes the cooldown comparison amount without dealing damage.
#[api(resource_method)]
pub fn set_last_damage(entity: &LivingEntity, damage: f32) -> HostResult<()> {
    living(entity)?.last_damage_taken.store(damage);
    Ok(())
}

/// Returns the remaining absorption points.
#[api(resource_method)]
pub fn absorption(entity: &LivingEntity) -> HostResult<f32> {
    Ok(living(entity)?.absorption.load())
}

/// Clamps absorption to zero or higher and updates the extra hearts shown to players.
#[api(resource_method)]
pub fn set_absorption(entity: &LivingEntity, amount: f32) -> HostResult<()> {
    living(entity)?.set_absorption(amount);
    Ok(())
}

/// Reads the attribute after applying modifiers.
#[api(resource_method)]
pub fn attribute_value(entity: &LivingEntity, attr: Attribute) -> HostResult<f64> {
    Ok(living(entity)?.get_attribute_value(attr))
}

/// Reads the attribute before applying modifiers.
#[api(resource_method)]
pub fn attribute_base(entity: &LivingEntity, attr: Attribute) -> HostResult<f64> {
    Ok(living(entity)?.get_attribute_base(attr))
}

/// Changes the base value and synchronizes the attribute with clients.
#[api(resource_method)]
pub fn set_attribute_base(entity: &LivingEntity, attr: Attribute, value: f64) -> HostResult<()> {
    let target = living(entity)?;
    target.set_attribute_base(attr, value);
    send_attribute_updates_for_living(target, vec![attr.clone()]);
    Ok(())
}

/// Adds a modifier or replaces the modifier with the same ID.
#[api(resource_method)]
pub fn put_attribute_modifier(
    entity: &LivingEntity,
    attr: Attribute,
    modifier: AttributeModifier,
) -> HostResult<()> {
    let target = living(entity)?;
    target.update_attribute(attr, |inst| inst.add_or_replace_modifier(modifier));
    send_attribute_updates_for_living(target, vec![attr.clone()]);
    Ok(())
}

/// Removes a modifier by its ID.
#[api(resource_method)]
pub fn remove_attribute_modifier(
    entity: &LivingEntity,
    attr: Attribute,
    id: &str,
) -> HostResult<()> {
    let target = living(entity)?;
    target.update_attribute(attr, |inst| inst.remove_modifier(id));
    send_attribute_updates_for_living(target, vec![attr.clone()]);
    Ok(())
}

/// Returns a snapshot of all modifiers for the requested attribute.
#[api(resource_method)]
pub fn attribute_modifiers(
    entity: &LivingEntity,
    attr: Attribute,
) -> HostResult<Vec<AttributeModifier>> {
    let map = living(entity)?
        .attributes
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok(map
        .get(&attr.id)
        .map_or_else(Vec::new, |inst| inst.modifiers.clone()))
}

/// Restores one attribute to its default, removing its modifiers.
#[api(resource_method)]
pub fn reset_attribute(entity: &LivingEntity, attr: Attribute) -> HostResult<()> {
    let target = living(entity)?;
    let base = target
        .entity
        .entity_type
        .attributes
        .iter()
        .find(|(kind, _)| kind.id == attr.id)
        .map_or(attr.default_value, |(_, value)| *value);
    target.update_attribute(attr, |instance| {
        *instance = pumpkin_core::entity::attributes::AttributeInstance::new(base);
    });
    send_attribute_updates_for_living(target, vec![attr.clone()]);
    Ok(())
}

/// Reads a nonempty equipment slot into an independent stack.
#[api(resource_method)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "The generated binding passes a converted equipment slot by value"
)]
pub fn equipment(entity: &LivingEntity, slot: EquipmentSlot) -> HostResult<Option<ItemStack>> {
    let stack = living(entity)?
        .entity_equipment
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&slot);
    Ok((!stack.is_empty()).then(|| Arc::new(tokio::sync::Mutex::new(stack))))
}

/// Copies a stack into the requested slot. Omit the stack to clear the slot.
#[api(resource_method)]
pub async fn set_equipment(
    entity: &LivingEntity,
    slot: EquipmentSlot,
    stack: Option<&ItemStack>,
) -> HostResult<()> {
    let stack = if let Some(stack) = stack {
        stack.lock().await.clone()
    } else {
        pumpkin_data::item_stack::ItemStack::EMPTY.clone()
    };
    let target = living(entity)?;
    target
        .entity_equipment
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .put(&slot, stack.clone());
    target.send_equipment_changes(&[(slot, stack)]);
    Ok(())
}

/// Clears all equipment and notifies tracking clients after releasing the inventory lock.
#[api(resource_method)]
pub fn clear_equipment(entity: &LivingEntity) -> HostResult<()> {
    let target = living(entity)?;
    let slots: Vec<_> = target
        .entity_equipment
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .equipment
        .drain()
        .map(|(slot, _)| (slot, pumpkin_data::item_stack::ItemStack::EMPTY.clone()))
        .collect();
    target.send_equipment_changes(&slots);
    Ok(())
}

/// Tests whether the entity is climbing.
#[api(resource_method)]
pub fn is_climbing(entity: &LivingEntity) -> HostResult<bool> {
    Ok(living(entity)?.climbing.load(Ordering::Relaxed))
}

/// Tests whether the entity is performing a Riptide spin attack.
#[api(resource_method)]
pub fn is_riptiding(entity: &LivingEntity) -> HostResult<bool> {
    Ok(living(entity)?.is_auto_spin_attack())
}

/// Tests for the sleeping pose.
#[api(resource_method)]
#[must_use]
pub fn is_sleeping(entity: &LivingEntity) -> bool {
    entity_queries::pose(entity) == pumpkin_data::entity::EntityPose::Sleeping
}

/// Tests whether the entity is actively blocking.
#[api(resource_method)]
pub fn is_blocking(entity: &LivingEntity) -> HostResult<bool> {
    Ok(living(entity)?.is_blocking())
}

/// Sends the arm swing animation to tracking clients.
#[api(blocking, resource_method)]
pub fn swing_hand(entity: &LivingEntity, hand: Hand) -> HostResult<()> {
    if let Some(player) = entity.get_player() {
        player.swing_hand(hand, true);
    } else {
        let target = living(entity)?;
        match hand {
            Hand::Left => target.swing_off_hand(),
            Hand::Right => target.swing_hand(),
        }
    }
    Ok(())
}

/// Returns the entity age counter in ticks.
#[api(resource_method)]
#[must_use]
pub fn age(entity: &LivingEntity) -> i32 {
    entity.get_entity().age.load(Ordering::Relaxed)
}

/// Sets the age counter without changing the ticks-lived counter.
#[api(resource_method)]
pub fn set_age(entity: &LivingEntity, age: i32) {
    entity.get_entity().age.store(age, Ordering::Relaxed);
}

#[api(import = "status-effect")]
pub type StatusEffectType = pumpkin_data::status_effect::EffectType;
#[api(import = "status-effect", name = "status-effect-instance", structural)]
pub type EffectInstance = EffectView;

#[derive(Clone, Copy)]
pub struct EffectView {
    pub effect_type: StatusEffectType,
    pub duration: u32,
    pub amplifier: u8,
    pub ambient: bool,
    pub show_particles: bool,
    pub show_icon: bool,
}

impl EffectView {
    #[must_use]
    pub fn from_effect(effect: &pumpkin_data::potion::Effect) -> Option<Self> {
        let key = effect.effect_type.minecraft_name;
        Some(Self {
            effect_type: StatusEffectType::from_name(
                key.strip_prefix("minecraft:").unwrap_or(key),
            )?,
            duration: effect.duration.cast_unsigned(),
            amplifier: effect.amplifier,
            ambient: effect.ambient,
            show_particles: effect.show_particles,
            show_icon: effect.show_icon,
        })
    }
}

/// Applies an effect and reports whether the active effects changed.
/// Durations are ticks up to `i32::MAX`. Use `u32::MAX` for an infinite duration.
#[api(blocking, resource_method)]
pub fn add_effect(entity: &LivingEntity, effect: EffectInstance) -> HostResult<bool> {
    if effect.duration.cast_signed() < pumpkin_core::entity::living::INFINITE_DURATION {
        return Ok(false);
    }
    apply_effect(entity, effect)
}

/// Applies the engine's signed duration semantics after guest-specific validation.
pub fn apply_effect(entity: &LivingEntity, effect: EffectInstance) -> HostResult<bool> {
    let Some(effect_type) =
        pumpkin_data::effect::StatusEffect::from_name(effect.effect_type.to_name())
    else {
        return Ok(false);
    };
    Ok(living(entity)?.add_effect(pumpkin_data::potion::Effect {
        effect_type,
        duration: effect.duration.cast_signed(),
        amplifier: effect.amplifier,
        ambient: effect.ambient,
        show_particles: effect.show_particles,
        show_icon: effect.show_icon,
        blend: false,
    }))
}

/// Removes the specified effect and its modifiers.
#[api(resource_method)]
pub fn remove_effect(entity: &LivingEntity, effect: StatusEffectType) -> HostResult<bool> {
    let target = living(entity)?;
    Ok(
        pumpkin_data::effect::StatusEffect::from_name(effect.to_name())
            .is_some_and(|kind| target.remove_effect(kind)),
    )
}

/// Tests whether an effect is active without copying its details.
#[api(resource_method)]
pub fn has_effect(entity: &LivingEntity, effect: StatusEffectType) -> HostResult<bool> {
    let target = living(entity)?;
    Ok(
        pumpkin_data::effect::StatusEffect::from_name(effect.to_name())
            .is_some_and(|kind| target.has_effect(kind)),
    )
}

/// Returns a snapshot of an active effect if the type is supported.
#[api(resource_method)]
pub fn effect(
    entity: &LivingEntity,
    effect: StatusEffectType,
) -> HostResult<Option<EffectInstance>> {
    let target = living(entity)?;
    Ok(
        pumpkin_data::effect::StatusEffect::from_name(effect.to_name())
            .and_then(|kind| target.get_effect(kind))
            .as_ref()
            .and_then(EffectView::from_effect),
    )
}

/// Returns all active effects representable by this API.
#[api(resource_method)]
pub fn active_effects(entity: &LivingEntity) -> HostResult<Vec<EffectInstance>> {
    Ok(living(entity)?
        .active_effects
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .values()
        .filter_map(EffectView::from_effect)
        .collect())
}

/// Removes active effects and their modifiers, preserving unrelated attributes.
#[api(blocking, resource_method)]
pub fn clear_effects(entity: &LivingEntity) -> HostResult<()> {
    living(entity)?.reset_effects_and_attributes();
    Ok(())
}
