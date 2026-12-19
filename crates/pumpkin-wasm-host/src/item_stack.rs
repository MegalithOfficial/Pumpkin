use super::common::{WitNbtTree, from_wit_nbt_tree, to_wit_nbt_tree};
use crate::pumpkin::plugin::attributes::Attribute as WitAttribute;
use crate::pumpkin::plugin::enchantments::Enchantment as WitEnchantment;
use pumpkin_data::{Enchantment, attributes::Attributes};
use pumpkin_nbt::tag::NbtTag;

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
