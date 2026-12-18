use crate::wit::pumpkin::plugin::{
    blocks,
    world::{Block, BlockState},
};

impl Block {
    /// Returns all registered blocks in the registry.
    #[must_use]
    pub fn all() -> Vec<Self> {
        blocks::all()
    }

    /// Returns the names of all registered blocks.
    #[must_use]
    pub fn all_names() -> Vec<String> {
        blocks::names()
    }

    /// Returns the total number of registered block types.
    #[must_use]
    pub fn count() -> u32 {
        blocks::count()
    }

    /// Returns the total number of registered block states.
    #[must_use]
    pub fn total_state_count() -> u32 {
        blocks::state_count()
    }

    /// Gets a block definition by its numerical block ID.
    #[must_use]
    pub fn from_id(id: u16) -> Option<Self> {
        blocks::by_id(id)
    }

    /// Gets a block definition by its namespaced name (e.g., "minecraft:stone" or "stone").
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        blocks::by_name(name)
    }

    /// Gets the block definition for a given block state ID.
    #[must_use]
    pub fn from_state_id(state_id: u16) -> Option<Self> {
        blocks::from_state_id(state_id)
    }

    /// Gets the block definition for a given block state.
    /// Returns `None` if the snapshot ID is no longer registered.
    #[must_use]
    pub fn from_state(state: &BlockState) -> Option<Self> {
        Self::from_state_id(state.id)
    }

    /// Gets all valid block states for this block type.
    #[must_use]
    pub fn get_states(&self) -> Vec<BlockState> {
        Self::get_states_for_id(self.id)
    }

    /// Gets all valid block states for a given numerical block ID.
    #[must_use]
    pub fn get_states_for_id(block_id: u16) -> Vec<BlockState> {
        blocks::states(block_id)
    }

    /// Gets all valid block state IDs for a given numerical block ID.
    #[must_use]
    pub fn get_state_ids_for_id(block_id: u16) -> Vec<u16> {
        blocks::state_ids(block_id)
    }

    /// Gets the default block state for this block.
    /// Returns `None` if the snapshot ID is no longer registered.
    #[must_use]
    pub fn get_default_state(&self) -> Option<BlockState> {
        Self::get_default_state_for_id(self.id)
    }

    /// Gets the default block state for a given numerical block ID.
    #[must_use]
    pub fn get_default_state_for_id(block_id: u16) -> Option<BlockState> {
        blocks::default_state(block_id)
    }
}

impl BlockState {
    /// Gets the parent block definition for this block state.
    /// Returns `None` if the snapshot ID is no longer registered.
    #[must_use]
    pub fn get_block(&self) -> Option<Block> {
        Block::from_state(self)
    }

    /// Gets a detailed block state by its numerical block state ID.
    #[must_use]
    pub fn from_id(state_id: u16) -> Option<Self> {
        blocks::state_by_id(state_id)
    }

    /// Borrows the properties stored in this snapshot without calling the host.
    #[must_use]
    pub fn get_properties(&self) -> &[(String, String)] {
        &self.properties
    }
}
