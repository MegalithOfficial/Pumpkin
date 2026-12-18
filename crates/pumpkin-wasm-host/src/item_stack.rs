use super::common::{WitNbtTree, from_wit_nbt_tree, to_wit_nbt_tree};
use crate::pumpkin::plugin::attributes::{
    Attribute as WitAttribute, AttributeModifier as WitAttributeModifier,
    ModifierOperation as WitModifierOperation,
};
use crate::pumpkin::plugin::data_components::DataComponent as WitDataComponent;
use crate::pumpkin::plugin::enchantments::AttributeModifierSlot as WitSlot;
use crate::pumpkin::plugin::enchantments::Enchantment as WitEnchantment;
use pumpkin_data::{
    Enchantment, attributes::Attributes, data_component::DataComponent,
    data_component_impl::combat::Operation, enchantment::AttributeModifierSlot,
};
use pumpkin_nbt::tag::NbtTag;
use pumpkin_plugin_host::item_stack::StackModifier;

pub(crate) fn to_wit_data_component(id: DataComponent) -> WitDataComponent {
    // SAFETY: WIT enum is generated in the same order as the internal enum
    unsafe { std::mem::transmute(id as u8) }
}

pub(crate) fn from_wit_data_component(id: WitDataComponent) -> DataComponent {
    // SAFETY: WIT enum is generated in the same order as the internal enum
    unsafe { std::mem::transmute(id as u8) }
}

pub(crate) fn to_wit_enchantment(id: &Enchantment) -> WitEnchantment {
    // SAFETY: WIT enum is generated in the same order as the internal enum
    unsafe { std::mem::transmute(id.id) }
}

pub(crate) fn from_wit_enchantment(id: WitEnchantment) -> &'static Enchantment {
    // Safety: WIT enum is generated in the same order as the internal enum
    Enchantment::from_id(id as u8).expect("valid enchantment ID")
}

#[must_use]
pub fn to_wit_attribute(attr: &Attributes) -> WitAttribute {
    // SAFETY: WIT enum is generated in the same order as the internal ID
    unsafe { std::mem::transmute(attr.id) }
}

#[must_use]
pub const fn from_wit_item_operation(op: WitModifierOperation) -> Operation {
    match op {
        WitModifierOperation::Add => Operation::AddValue,
        WitModifierOperation::MultiplyBase => Operation::AddMultipliedBase,
        WitModifierOperation::MultiplyTotal => Operation::AddMultipliedTotal,
    }
}

#[must_use]
pub const fn to_wit_item_operation(op: Operation) -> WitModifierOperation {
    match op {
        Operation::AddValue => WitModifierOperation::Add,
        Operation::AddMultipliedBase => WitModifierOperation::MultiplyBase,
        Operation::AddMultipliedTotal => WitModifierOperation::MultiplyTotal,
    }
}

impl From<WitNbtTree> for Result<NbtTag, String> {
    fn from(tree: WitNbtTree) -> Self {
        from_wit_nbt_tree(&tree)
    }
}

impl From<NbtTag> for WitNbtTree {
    fn from(tag: NbtTag) -> Self {
        to_wit_nbt_tree(tag)
    }
}

impl From<WitAttributeModifier> for StackModifier {
    fn from(value: WitAttributeModifier) -> Self {
        Self {
            id: value.id,
            amount: value.amount,
            operation: from_wit_item_operation(value.operation),
        }
    }
}
impl From<StackModifier> for WitAttributeModifier {
    fn from(value: StackModifier) -> Self {
        Self {
            id: value.id,
            amount: value.amount,
            operation: to_wit_item_operation(value.operation),
        }
    }
}

impl From<WitDataComponent> for DataComponent {
    fn from(value: WitDataComponent) -> Self {
        from_wit_data_component(value)
    }
}
impl From<DataComponent> for WitDataComponent {
    fn from(value: DataComponent) -> Self {
        to_wit_data_component(value)
    }
}

impl From<WitEnchantment> for &'static Enchantment {
    fn from(value: WitEnchantment) -> Self {
        from_wit_enchantment(value)
    }
}
impl From<&'static Enchantment> for WitEnchantment {
    fn from(value: &'static Enchantment) -> Self {
        to_wit_enchantment(value)
    }
}

impl From<WitAttribute> for &'static Attributes {
    fn from(value: WitAttribute) -> Self {
        super::living_entity::from_wit_attribute(value)
    }
}
impl From<&'static Attributes> for WitAttribute {
    fn from(value: &'static Attributes) -> Self {
        to_wit_attribute(value)
    }
}

impl From<WitSlot> for AttributeModifierSlot {
    fn from(value: WitSlot) -> Self {
        super::enchantment::to_data_slot(value)
    }
}
impl From<AttributeModifierSlot> for WitSlot {
    fn from(value: AttributeModifierSlot) -> Self {
        super::enchantment::to_wit_slot(&value)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        pumpkin::plugin::{
            item_stack::{HostItemStack, ItemStack},
            text::TextComponent,
        },
        state::PluginHostState,
    };
    use wasmtime::component::Resource;

    #[test]
    fn partial_lore_transfers_release_only_owned_text() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let stack = HostItemStack::new(&mut state, "minecraft:stone".into(), 1)?;
        let lines = state.add_many::<TextComponent>(vec![
            pumpkin_util::text::TextComponent::text("first"),
            pumpkin_util::text::TextComponent::text("last"),
        ])?;
        let [first, last]: [_; 2] = lines.try_into().unwrap();
        let invalid = Resource::new_own(stack.rep());
        assert!(state.take_many(vec![first, invalid, last]).is_err());
        assert_eq!(state.resource_table.len(), 1);
        assert!(
            state
                .take(Resource::<ItemStack>::new_borrow(stack.rep()))
                .is_err()
        );
        HostItemStack::drop(&mut state, stack)?;
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn lore_allocation_failure_rolls_back_the_prefix() {
        let mut state = PluginHostState::new();
        state.resource_table.set_max_capacity(1);
        let lines = vec![
            pumpkin_util::text::TextComponent::text("first"),
            pumpkin_util::text::TextComponent::text("last"),
        ];
        assert!(state.add_many::<TextComponent>(lines).is_err());
        assert!(state.resource_table.is_empty());
    }

    #[test]
    fn invalid_sparse_slot_consumes_owned_siblings() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let first = HostItemStack::new(&mut state, "minecraft:stone".into(), 1)?;
        let last = HostItemStack::new(&mut state, "minecraft:stone".into(), 1)?;
        let invalid = Resource::new_own(u32::MAX);
        assert!(
            state
                .take_optional_many(vec![Some(first), None, Some(invalid), Some(last)])
                .is_err()
        );
        assert!(state.resource_table.is_empty());
        Ok(())
    }
}
