use pumpkin_data::BlockStateId;
use pumpkin_macros::api;
use std::sync::Arc;
use tokio::sync::Mutex;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;
#[api(import = "world", name = "block-flags")]
pub type BlockFlags = pumpkin_world::world::BlockFlags;

/// Places a registry state. Returns the previous state ID or an error for an unknown state.
/// Outside the build limits no block changes and the returned state is air.
#[api(blocking, resource_method, name = "set-block-state")]
pub fn set_state(
    world: &World,
    pos: BlockPos,
    state: u16,
    update_flags: BlockFlags,
) -> Result<u16, String> {
    let state = BlockStateId::new(state).ok_or("Invalid BlockStateId")?;
    Ok(world.set_block_state(&pos, state, update_flags).as_u16())
}

/// Breaks a block on behalf of a player, or without a player when omitted.
/// Use the skip-drops flag to suppress drops.
#[api(blocking, resource_method)]
#[must_use]
pub fn break_block(
    world: &World,
    pos: BlockPos,
    cause: Option<&Entity>,
    update_flags: BlockFlags,
) -> bool {
    let player = cause.and_then(|entity| world.get_player_by_uuid(entity.get_entity().entity_uuid));
    world
        .break_block(&pos, player.as_ref(), update_flags)
        .is_some()
}

fn snapshot(tool: &ItemStack) -> pumpkin_data::item_stack::ItemStack {
    tool.blocking_lock().clone()
}

/// Uses a snapshot of the tool for loot and optionally plays the break effect.
#[api(blocking, resource_method, name = "break-block-naturally")]
#[must_use]
pub fn break_naturally(
    world: &World,
    pos: BlockPos,
    tool: Option<&ItemStack>,
    trigger_effect: bool,
    update_flags: BlockFlags,
) -> bool {
    world.break_block_naturally(&pos, tool.map(snapshot), trigger_effect, update_flags)
}

/// Computes loot without breaking the block. The caller owns each returned stack.
#[api(blocking, resource_method, name = "block-drops")]
#[must_use]
pub fn drops(
    world: &World,
    pos: BlockPos,
    tool: Option<&ItemStack>,
    entity: Option<&Entity>,
) -> Vec<ItemStack> {
    world
        .get_block_drops(&pos, tool.map(snapshot), entity.map(AsRef::as_ref))
        .into_iter()
        .map(|stack| Arc::new(Mutex::new(stack)))
        .collect()
}

/// Checks whether the block needs a tool and whether this tool qualifies for drops.
#[api(blocking, resource_method)]
#[must_use]
pub fn is_preferred_tool(world: &World, pos: BlockPos, tool: Option<&ItemStack>) -> bool {
    let (block, state) = world.get_block_and_state(&pos);
    !state.tool_required()
        || tool.is_some_and(|stack| stack.blocking_lock().is_correct_for_drops(block))
}
