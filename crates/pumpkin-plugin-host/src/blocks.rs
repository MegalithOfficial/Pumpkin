use pumpkin_data::{Block as NativeBlock, BlockId, BlockState as NativeState, BlockStateId};
use pumpkin_macros::api;

pub const API_SINCE: &str = "0.3.0";

#[api(import = "world")]
pub type PistonBehavior = pumpkin_data::block_state::PistonBehavior;
#[api(import = "world")]
pub type NoteblockInstrument = pumpkin_data::block_properties::NoteblockInstrument;

#[api(import = "world", name = "block")]
pub type Block = &'static NativeBlock;
#[api(import = "world", name = "block-state")]
pub type BlockState = &'static NativeState;

#[api(import = "world", name = "block-state-info", structural)]
pub type BlockStateInfo = StateInfo;

/// A block's registry name and its property key-value pairs for a state ID.
pub struct StateInfo {
    pub name: String,
    pub properties: Vec<(String, String)>,
}

/// Applies property overrides to the default state in order. The last value
/// wins for repeated keys. Unknown blocks, keys and invalid values return none.
#[api]
#[must_use]
pub fn resolve_state(name: &str, properties: Vec<(String, String)>) -> Option<u16> {
    let block = by_name(name)?;
    let mut id = block.default_state.id;
    for (key, value) in properties {
        id = block.with_property(id, block.parse_property(&key, &value).ok()?)?;
    }
    Some(id.as_u16())
}

/// Returns a portable description for a valid state ID.
#[api]
#[must_use]
pub fn state_info(state_id: u16) -> Option<BlockStateInfo> {
    let block = from_state_id(state_id)?;
    Some(BlockStateInfo {
        name: format!("minecraft:{}", block.name),
        properties: properties(state_id),
    })
}

/// Looks up a block by numeric block ID, not its state ID.
#[api]
#[must_use]
pub fn by_id(id: u16) -> Option<Block> {
    BlockId::new(id).map(NativeBlock::from_id)
}

/// Looks up a block by name. The vanilla namespace is optional.
#[api]
#[must_use]
pub fn by_name(name: &str) -> Option<Block> {
    NativeBlock::from_name(name)
}

fn registry() -> impl Iterator<Item = Block> {
    (0..BlockId::COUNT).filter_map(by_id)
}

/// Returns every block definition in numeric ID order.
#[api]
#[must_use]
pub fn all() -> Vec<Block> {
    registry().collect()
}

/// Lists block names without the vanilla namespace in numeric ID order.
#[api]
#[must_use]
pub fn names() -> Vec<String> {
    registry().map(|block| block.name.to_owned()).collect()
}

/// Counts registered blocks without constructing their definitions.
#[api]
#[must_use]
pub fn count() -> u32 {
    u32::from(BlockId::COUNT)
}

/// Counts all registered states across all blocks.
#[api]
#[must_use]
pub fn state_count() -> u32 {
    u32::from(BlockStateId::COUNT)
}

/// Lists the states of a block in registry order. Unknown IDs return an empty list.
#[api]
#[must_use]
pub fn states(block_id: u16) -> Vec<BlockState> {
    by_id(block_id)
        .map(|block| block.states.iter().collect())
        .unwrap_or_default()
}

/// Lists state IDs without building detailed states or collision shapes.
#[api]
#[must_use]
pub fn state_ids(block_id: u16) -> Vec<u16> {
    by_id(block_id)
        .map(|block| block.states.iter().map(|state| state.id.as_u16()).collect())
        .unwrap_or_default()
}

/// Lists the properties of a state. Unknown or propertyless states return an empty list.
#[api]
#[must_use]
pub fn properties(state_id: u16) -> Vec<(String, String)> {
    let Some(id) = BlockStateId::new(state_id) else {
        return Vec::new();
    };
    NativeBlock::from_state_id(id)
        .property_values(id)
        .map(|prop| (prop.key_str().to_owned(), prop.value_str().to_owned()))
        .collect()
}

/// Looks up the block owning a state ID.
#[api]
#[must_use]
pub fn from_state_id(state_id: u16) -> Option<Block> {
    BlockStateId::new(state_id).map(NativeBlock::from_state_id)
}

/// Returns the default state of a registered block.
#[api]
#[must_use]
pub fn default_state(block_id: u16) -> Option<BlockState> {
    by_id(block_id).map(|block| block.default_state)
}

/// Looks up a detailed state by its numeric state ID.
#[api]
#[must_use]
pub fn state_by_id(state_id: u16) -> Option<BlockState> {
    BlockStateId::new(state_id).map(NativeState::from_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_registry_checks_properties_and_round_trips_states() -> Result<(), &'static str> {
        let id = resolve_state("oak_log", vec![("axis".into(), "x".into())]);
        assert!(id.is_some());
        let Some(info) = id.and_then(state_info) else {
            return Err("missing state info");
        };
        assert_eq!(info.name, "minecraft:oak_log");
        assert_eq!(info.properties, [("axis".to_owned(), "x".to_owned())]);
        assert_eq!(resolve_state(&info.name, info.properties), id);
        assert_eq!(
            resolve_state("stone", vec![("axis".into(), "x".into())]),
            None
        );
        assert_eq!(
            resolve_state("oak_log", vec![("axis".into(), "bad".into())]),
            None
        );
        assert!(state_info(u16::MAX).is_none());
        Ok(())
    }
}
