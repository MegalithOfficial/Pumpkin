use pumpkin_macros::api;
use pumpkin_util::math::vector2::Vector2;
use pumpkin_world::chunk::ChunkHeightmapType;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;
#[api(import = "world", name = "heightmap-type")]
pub type HeightmapType = ChunkHeightmapType;

/// Returns the sea level in world coordinates.
#[api]
#[must_use]
pub fn sea_level(world: &World) -> i32 {
    world.sea_level
}

/// Returns the lowest buildable Y coordinate.
#[api]
#[must_use]
pub fn min_y(world: &World) -> i32 {
    world.min_y
}

/// Returns the first Y coordinate above the buildable range.
#[api]
#[must_use]
pub fn max_y_exclusive(world: &World) -> i32 {
    world.min_y + world.dimension.height
}

/// Returns the vertical build span in blocks.
#[api]
#[must_use]
pub fn height(world: &World) -> u32 {
    world.dimension.height.max(0) as u32
}

/// Returns the dimension's logical height for portals and chorus fruit.
#[api]
#[must_use]
pub fn logical_height(world: &World) -> u32 {
    world.dimension.logical_height.max(0) as u32
}

/// Returns the surface Y at block coordinates, scanning the column if the
/// surface map is unavailable. An unloaded column returns the minimum Y.
#[api]
#[must_use]
pub fn surface_y(world: &World, x: i32, z: i32) -> i32 {
    world.get_top_block(Vector2::new(x, z))
}

/// Reads a heightmap at block coordinates without loading the chunk.
/// Unloaded columns return the minimum Y.
#[api]
#[must_use]
pub fn height_at(world: &World, heightmap: HeightmapType, x: i32, z: i32) -> i32 {
    world.get_heightmap_height(heightmap, x, z)
}

/// Returns the raw biome cell ID, including custom biomes, when loaded.
#[api]
#[must_use]
pub fn biome_id(world: &World, pos: BlockPos) -> Option<u8> {
    if !world.is_in_height_limit(pos.0.y) {
        return None;
    }
    world.level.get_rough_biome_id(&pos)
}

/// Returns the sky light at an absolute block position.
#[api]
#[must_use]
pub fn sky_light(world: &World, pos: BlockPos) -> u8 {
    if pos.0.y < world.min_y {
        return 0;
    }
    let pos = BlockPos::new(pos.0.x, pos.0.y.min(max_y_exclusive(world)), pos.0.z);
    world.get_sky_light_level(&pos)
}

/// Returns block light when the cell is available. A dark cell returns zero.
#[api]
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
#[api]
pub fn set_sky_light(world: &World, pos: BlockPos, level: u8) -> Result<(), String> {
    validate_light(world, pos, level)?;
    world
        .level
        .light_engine
        .set_sky_light_level(&world.level, &pos, level)
}

/// Writes block light in the range 0 to 15. Fails if the cell is unavailable.
#[api]
pub fn set_block_light(world: &World, pos: BlockPos, level: u8) -> Result<(), String> {
    validate_light(world, pos, level)?;
    world
        .level
        .light_engine
        .set_block_light_level(&world.level, &pos, level)
}
