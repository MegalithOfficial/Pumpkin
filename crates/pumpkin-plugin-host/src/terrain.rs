use pumpkin_macros::api;
use pumpkin_util::math::vector2::Vector2;
use pumpkin_world::chunk::ChunkHeightmapType;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;
#[api(import = "world", name = "heightmap-type", structural)]
pub type HeightmapType = ChunkHeightmapType;

/// Returns the sea level in world coordinates.
#[api(resource_method)]
#[must_use]
pub fn sea_level(world: &World) -> i32 {
    world.sea_level
}

/// Returns the lowest buildable Y coordinate.
#[api(resource_method)]
#[must_use]
pub fn min_y(world: &World) -> i32 {
    world.min_y
}

/// Returns the first Y coordinate above the buildable range.
#[api(resource_method)]
#[must_use]
pub fn max_y_exclusive(world: &World) -> i32 {
    world.min_y + world.dimension.height
}

/// Returns the vertical build span in blocks.
#[api(resource_method)]
#[must_use]
pub fn height(world: &World) -> u32 {
    world.dimension.height.max(0) as u32
}

/// Returns the dimension's logical height for portals and chorus fruit.
#[api(resource_method)]
#[must_use]
pub fn logical_height(world: &World) -> u32 {
    world.dimension.logical_height.max(0) as u32
}

/// Returns the surface Y at block coordinates, scanning the column if the
/// surface map is unavailable. An unloaded column returns the minimum Y.
#[api(resource_method)]
#[must_use]
pub fn surface_y(world: &World, x: i32, z: i32) -> i32 {
    world.get_top_block(Vector2::new(x, z))
}

/// Reads a heightmap at block coordinates without loading the chunk.
/// Unloaded columns return the minimum Y.
#[api(resource_method)]
#[must_use]
pub fn height_at(world: &World, heightmap: HeightmapType, x: i32, z: i32) -> i32 {
    world.get_heightmap_height(heightmap, x, z)
}

/// Returns the raw biome cell ID, including custom biomes, when loaded.
#[api(resource_method)]
#[must_use]
pub fn biome_id(world: &World, pos: BlockPos) -> Option<u8> {
    if !world.is_in_height_limit(pos.0.y) {
        return None;
    }
    world.level.get_rough_biome_id(&pos)
}

/// Returns the sky light at an absolute block position.
#[api(resource_method)]
#[must_use]
pub fn sky_light(world: &World, pos: BlockPos) -> u8 {
    if pos.0.y < world.min_y {
        return 0;
    }
    let pos = BlockPos::new(pos.0.x, pos.0.y.min(max_y_exclusive(world)), pos.0.z);
    world.get_sky_light_level(&pos)
}

/// Returns block light when the cell is available. A dark cell returns zero.
#[api(resource_method)]
#[must_use]
pub fn block_light(world: &World, pos: BlockPos) -> Option<u8> {
    if !world.is_in_height_limit(pos.0.y) {
        return None;
    }
    world.get_block_light_level(&pos)
}

fn validate_light(world: &World, pos: BlockPos, level: u8) -> Result<(), String> {
    // Two light cells share each byte. A fifth bit would overwrite the adjacent cell.
    if level > 0x0f {
        return Err("Light level must be between 0 and 15".into());
    }
    if !world.is_in_height_limit(pos.0.y) {
        return Err("Y outside build height".into());
    }
    Ok(())
}

/// Writes sky light in the range 0 to 15. Fails if the cell is unavailable.
#[api(resource_method)]
pub fn set_sky_light(world: &World, pos: BlockPos, level: u8) -> Result<(), String> {
    validate_light(world, pos, level)?;
    world
        .level
        .light_engine
        .set_sky_light_level(&world.level, &pos, level)
}

/// Writes block light in the range 0 to 15. Fails if the cell is unavailable.
#[api(resource_method)]
pub fn set_block_light(world: &World, pos: BlockPos, level: u8) -> Result<(), String> {
    validate_light(world, pos, level)?;
    world
        .level
        .light_engine
        .set_block_light_level(&world.level, &pos, level)
}

#[api(import = "biomes", name = "biome")]
pub type Biome = crate::world::Biome;

#[api(import = "world", name = "block-state")]
pub type BlockState = StateAt;

/// Collision shapes for some blocks depend on the queried position.
pub struct StateAt(pub &'static pumpkin_data::BlockState, pub BlockPos);

/// Reads a state ID without loading the chunk. Missing cells are distinct from air.
#[api(resource_method)]
#[must_use]
pub fn block_state_id(world: &World, pos: BlockPos) -> Option<u16> {
    world
        .get_block_state_id_if_loaded(&pos)
        .map(pumpkin_data::BlockStateId::as_u16)
}

/// Reads the state and collision shapes at this position, if loaded.
/// Use the state's block ID with the block registry for static block properties.
#[api(resource_method)]
#[must_use]
pub fn block_state_at(world: &World, pos: BlockPos) -> Option<BlockState> {
    world
        .get_block_state_if_loaded(&pos)
        .map(|state| StateAt(state, pos))
}

/// Returns the vanilla biome ID after biome blending. Missing chunks and
/// custom biomes return none. Use biome-id to read the unblended cell.
#[api(resource_method)]
#[must_use]
pub fn blended_biome_id(world: &World, pos: BlockPos) -> Option<u8> {
    world.level.try_get_biome(&pos).map(|biome| biome.id)
}

/// Sets the vanilla biome of the 4 × 4 × 4 cell containing this position.
/// Returns false if the chunk is unloaded or the position is outside its height.
#[api(resource_method)]
#[must_use]
pub fn set_biome(world: &World, pos: BlockPos, biome: Biome) -> bool {
    let (chunk, local) = pos.chunk_and_chunk_relative_position();
    world
        .level
        .read_chunk_sync(&chunk, |data| {
            crate::world::set_biome_cell(data, BlockPos::new(local.x, local.y, local.z), biome)
        })
        .unwrap_or(false)
}
