use pumpkin_data::{
    Block, BlockId,
    entity::EntityType,
    tag::{self, RegistryKey, Taggable},
};
use pumpkin_macros::api;

pub const API_SINCE: &str = "0.3.0";

fn names<T: Taggable>(tag: &str) -> Vec<String> {
    T::get_tag_values(tag)
        .unwrap_or_default()
        .iter()
        .map(|name| (*name).to_owned())
        .collect()
}

fn memberships<T: Taggable>(entry: &T) -> Vec<String> {
    tag::get_latest_map(T::tag_key())
        .entries()
        .filter(|(_, tag)| entry.has_tag(tag))
        .map(|(name, _)| (*name).to_owned())
        .collect()
}

/// Tests a block name against a tag such as `#minecraft:logs`.
/// Unknown blocks and tags return false.
#[api]
#[must_use]
pub fn contains_block(block_name: &str, tag: &str) -> bool {
    Block::from_name(block_name).is_some_and(|block| block.is_tagged_with(tag).unwrap_or(false))
}

/// Tests a numeric block ID without converting it to a registry name.
#[api]
#[must_use]
pub fn contains_block_id(block_id: u16, tag: &str) -> bool {
    BlockId::new(block_id).is_some_and(|id| Block::from_id(id).is_tagged_with(tag).unwrap_or(false))
}

/// Lists block registry keys in a tag. Unknown tags return an empty list.
#[api]
#[must_use]
pub fn blocks(tag: &str) -> Vec<String> {
    names::<Block>(tag)
}

/// Lists numeric block IDs in a tag. Both the leading `#` and the
/// `minecraft:` namespace are optional for vanilla tags.
#[api]
#[must_use]
pub fn block_ids(tag: &str) -> Vec<u16> {
    let tag = tag.strip_prefix('#').unwrap_or(tag);
    let lookup = |name: &str| tag::get_tag_ids(RegistryKey::Block, name);
    lookup(tag)
        .or_else(|| {
            if tag.contains(':') {
                tag.strip_prefix("minecraft:").and_then(lookup)
            } else {
                lookup(&format!("minecraft:{tag}"))
            }
        })
        .unwrap_or_default()
        .to_vec()
}

/// Lists all tags containing a block. Unknown names return an empty list.
#[api]
#[must_use]
pub fn for_block(block_name: &str) -> Vec<String> {
    Block::from_name(block_name)
        .map(memberships)
        .unwrap_or_default()
}

fn entity_type(name: &str) -> Option<&'static EntityType> {
    EntityType::from_name(name.strip_prefix("minecraft:").unwrap_or(name))
}

/// Tests an entity type against a registry tag. This does not inspect
/// scoreboard tags attached to individual entities.
#[api]
#[must_use]
pub fn contains_entity_type(entity_type_name: &str, tag: &str) -> bool {
    entity_type(entity_type_name).is_some_and(|entity| entity.is_tagged_with(tag).unwrap_or(false))
}

/// Lists entity type registry keys in a tag. Unknown tags return an empty list.
#[api]
#[must_use]
pub fn entity_types(tag: &str) -> Vec<String> {
    names::<EntityType>(tag)
}

/// Lists all tags containing an entity type, with or without the vanilla namespace.
#[api]
#[must_use]
pub fn for_entity_type(entity_type_name: &str) -> Vec<String> {
    entity_type(entity_type_name)
        .map(memberships)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_tags_resolve_names_ids_and_reverse_membership() {
        let oak = Block::OAK_LOG.id.as_u16();
        assert!(contains_block("minecraft:oak_log", "#logs"));
        assert!(contains_block_id(oak, "minecraft:logs"));
        assert!(block_ids("#minecraft:logs").contains(&oak));
        assert!(
            for_block("oak_log")
                .iter()
                .any(|tag| block_ids(tag).contains(&oak))
        );
        assert!(contains_entity_type("minecraft:skeleton", "#skeletons"));
        assert!(
            for_entity_type("skeleton")
                .iter()
                .any(|tag| contains_entity_type("skeleton", tag))
        );
        assert!(blocks("unknown:logs").is_empty());
        assert!(!contains_block_id(u16::MAX, "logs"));
    }
}
