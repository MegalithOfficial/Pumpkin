use pumpkin_macros::api;
use pumpkin_util::math::vector2::Vector2;
use std::sync::Arc;

#[api(resource = "world")]
pub type World = crate::world::World;
#[api(resource = "world")]
pub type Chunk = crate::world::Chunk;

/// Returns a view of a loaded chunk without reading from disk or generating terrain.
/// All coordinates in this interface are chunk coordinates, not block coordinates.
#[api(resource_method, name = "find-chunk")]
#[must_use]
pub fn find(world: &World, x: i32, z: i32) -> Option<Chunk> {
    world
        .level
        .loaded_chunks
        .get(&Vector2::new(x, z))
        .map(|entry| crate::world::Chunk(world.clone(), Arc::downgrade(entry.value())))
}

/// Returns a snapshot of loaded chunks. The handles do not prevent unloading.
#[api(resource_method, name = "loaded-chunks")]
#[must_use]
pub fn loaded(world: &World) -> Vec<Chunk> {
    world
        .level
        .loaded_chunks
        .iter()
        .map(|entry| crate::world::Chunk(world.clone(), Arc::downgrade(entry.value())))
        .collect()
}

/// Counts loaded chunks without allocating handles.
#[api(resource_method, name = "loaded-chunk-count")]
#[must_use]
pub fn loaded_count(world: &World) -> u32 {
    world.level.loaded_chunk_count() as u32
}

/// Checks memory without loading the chunk or allocating a handle.
#[api(resource_method, name = "is-chunk-loaded")]
#[must_use]
pub fn is_loaded(world: &World, x: i32, z: i32) -> bool {
    world.level.is_chunk_loaded(&Vector2::new(x, z))
}

/// Checks whether the chunk exists in memory or on disk.
#[api(resource_method, name = "is-chunk-generated")]
pub async fn is_generated(world: &World, x: i32, z: i32) -> bool {
    world.level.is_chunk_generated(Vector2::new(x, z)).await
}

/// Loads a chunk, generating missing terrain only when requested.
/// Returns none when the chunk is unavailable.
#[api(resource_method, name = "load-chunk")]
pub async fn load(world: &World, x: i32, z: i32, generate: bool) -> Option<Chunk> {
    let pos = Vector2::new(x, z);
    if !generate && !world.level.is_chunk_generated(pos).await {
        return None;
    }
    world
        .level
        .try_get_or_fetch_chunk(pos, Arc::downgrade)
        .await
        .map(|chunk| crate::world::Chunk(world.clone(), chunk))
}

/// Deletes an unloaded chunk from storage. Returns false for loaded or missing chunks.
#[api(resource_method, name = "delete-chunk")]
pub async fn delete(world: &World, x: i32, z: i32) -> bool {
    world.level.delete_chunk(Vector2::new(x, z)).await
}

/// Checks whether the world has a force ticket at these coordinates.
#[api(resource_method, name = "is-chunk-force-loaded")]
#[must_use]
pub fn is_force_loaded(world: &World, x: i32, z: i32) -> bool {
    world
        .forced_chunks
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .contains(&Vector2::new(x, z))
}

/// Adds or removes a force ticket without first acquiring a chunk handle.
#[api(resource_method, name = "set-chunk-force-loaded")]
pub fn set_force_loaded(world: &World, x: i32, z: i32, forced: bool) {
    crate::world::set_chunk_force_loaded(world, Vector2::new(x, z), forced);
}

/// Returns the (x, z) coordinates of force-loaded chunks.
#[api(resource_method, name = "force-loaded-chunks")]
#[must_use]
pub fn force_loaded(world: &World) -> Vec<(i32, i32)> {
    world
        .forced_chunks
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .map(|pos| (pos.x, pos.y))
        .collect()
}
