use crate::pumpkin::plugin::enchantments::{
    AttributeModifierSlot as WitAttributeModifierSlot, CustomEnchantment as WitCustomEnchantment,
};
use crate::state::PluginHostState;
use pumpkin_data::enchantment::AttributeModifierSlot;
use pumpkin_plugin_host::enchantments::CustomEnchantment;
pub use pumpkin_plugin_host::enchantments::find_vanilla_enchantment;

impl WitCustomEnchantment {
    pub(crate) fn into_host(
        self,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<CustomEnchantment> {
        Ok(CustomEnchantment {
            id: self.id,
            description: state.take(self.description)?,
            max_level: self.max_level,
            anvil_cost: self.anvil_cost,
            supported_items: self.supported_items,
            weight: self.weight,
            slots: self.slots.into_iter().map(to_data_slot).collect(),
            exclusive_set: self.exclusive_set,
        })
    }

    pub(crate) fn from_host(
        state: &mut PluginHostState,
        entry: CustomEnchantment,
    ) -> wasmtime::Result<Self> {
        Ok(Self {
            id: entry.id,
            description: state.add(entry.description)?,
            max_level: entry.max_level,
            anvil_cost: entry.anvil_cost,
            supported_items: entry.supported_items,
            weight: entry.weight,
            slots: entry.slots.iter().map(to_wit_slot).collect(),
            exclusive_set: entry.exclusive_set,
        })
    }
}

#[must_use]
pub const fn to_data_slot(slot: WitAttributeModifierSlot) -> AttributeModifierSlot {
    match slot {
        WitAttributeModifierSlot::Any => AttributeModifierSlot::Any,
        WitAttributeModifierSlot::MainHand => AttributeModifierSlot::MainHand,
        WitAttributeModifierSlot::OffHand => AttributeModifierSlot::OffHand,
        WitAttributeModifierSlot::Hand => AttributeModifierSlot::Hand,
        WitAttributeModifierSlot::Feet => AttributeModifierSlot::Feet,
        WitAttributeModifierSlot::Legs => AttributeModifierSlot::Legs,
        WitAttributeModifierSlot::Chest => AttributeModifierSlot::Chest,
        WitAttributeModifierSlot::Head => AttributeModifierSlot::Head,
        WitAttributeModifierSlot::Armor => AttributeModifierSlot::Armor,
        WitAttributeModifierSlot::Body => AttributeModifierSlot::Body,
        WitAttributeModifierSlot::Saddle => AttributeModifierSlot::Saddle,
    }
}

#[must_use]
pub const fn to_wit_slot(slot: &AttributeModifierSlot) -> WitAttributeModifierSlot {
    match slot {
        AttributeModifierSlot::Any => WitAttributeModifierSlot::Any,
        AttributeModifierSlot::MainHand => WitAttributeModifierSlot::MainHand,
        AttributeModifierSlot::OffHand => WitAttributeModifierSlot::OffHand,
        AttributeModifierSlot::Hand => WitAttributeModifierSlot::Hand,
        AttributeModifierSlot::Feet => WitAttributeModifierSlot::Feet,
        AttributeModifierSlot::Legs => WitAttributeModifierSlot::Legs,
        AttributeModifierSlot::Chest => WitAttributeModifierSlot::Chest,
        AttributeModifierSlot::Head => WitAttributeModifierSlot::Head,
        AttributeModifierSlot::Armor => WitAttributeModifierSlot::Armor,
        AttributeModifierSlot::Body => WitAttributeModifierSlot::Body,
        AttributeModifierSlot::Saddle => WitAttributeModifierSlot::Saddle,
    }
}
