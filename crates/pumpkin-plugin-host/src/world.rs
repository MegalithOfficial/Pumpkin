use crate::HostResult;
use pumpkin_core::world::border::{MAX_CENTER_COORDINATE, MAX_SIZE, Worldborder};
use pumpkin_data::{BlockState, BlockStateId};
use pumpkin_macros::api;
use pumpkin_util::math::vector2::Vector2;
use pumpkin_world::chunk::{ChunkData, ChunkHeightmapType, io::Dirtiable};
use pumpkin_world::{
    ProtoChunk,
    generation::{biome_coords, noise::CHUNK_DIM, positions::chunk_pos},
};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard, Weak};

#[api(resource = "world")]
pub type World = crate::worlds::World;

/// A live view that keeps its world alive independently of the original handle.
pub struct WorldBorder(pub World);

impl WorldBorder {
    fn border(&self) -> MutexGuard<'_, Worldborder> {
        self.0
            .worldborder
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[api(resource = "world-border")]
impl WorldBorder {
    /// Borrows a world to open a live view of its border. All views of the same
    /// world share changes. Dropping a view leaves the border intact.
    #[must_use]
    pub fn of(world: &World) -> Self {
        Self(world.clone())
    }

    /// Returns the horizontal center as (x, z) in blocks.
    #[must_use]
    pub fn center(&self) -> (f64, f64) {
        let border = self.border();
        (border.center_x, border.center_z)
    }

    /// Moves the center and notifies players in this world.
    /// Rejects non-finite coordinates and centers outside the command limits.
    pub fn move_center(&self, x: f64, z: f64) -> Result<(), String> {
        if ![x, z].into_iter().all(|v| v.abs() <= MAX_CENTER_COORDINATE) {
            return Err(format!(
                "Center coordinates must be within ±{MAX_CENTER_COORDINATE} blocks"
            ));
        }
        self.border().set_center(&self.0, x, z);
        Ok(())
    }

    /// Returns the target diameter in blocks, even during a client transition.
    #[must_use]
    pub fn target_diameter(&self) -> f64 {
        self.border().new_diameter
    }

    /// Sets the diameter in blocks. Omit the duration for an instant change.
    /// The server applies the target immediately while clients animate the transition.
    pub fn resize(&self, diameter: f64, duration_ms: Option<u64>) -> Result<(), String> {
        if !(1.0..=MAX_SIZE).contains(&diameter) {
            return Err(format!("Diameter must be between 1 and {MAX_SIZE} blocks"));
        }
        let duration = duration_ms
            .map(i64::try_from)
            .transpose()
            .map_err(|_| "Transition duration exceeds i64::MAX milliseconds")?;
        self.border().set_diameter(&self.0, diameter, duration);
        Ok(())
    }

    /// Returns the distance in blocks at which clients warn players.
    #[must_use]
    pub fn warning_distance(&self) -> i32 {
        self.border().warning_blocks
    }

    /// Changes the warning distance in blocks for all players in the world.
    pub fn set_warning_distance(&self, distance: i32) {
        self.border().set_warning_distance(&self.0, distance);
    }

    /// Returns the client warning time in seconds.
    #[must_use]
    pub fn warning_time(&self) -> i32 {
        self.border().warning_time
    }

    /// Sets how many seconds before a border crossing clients warn players.
    pub fn set_warning_time(&self, time: i32) {
        self.border().set_warning_delay(&self.0, time);
    }

    /// Returns the safe distance in blocks beyond the border.
    #[must_use]
    pub fn damage_buffer(&self) -> f64 {
        f64::from(self.border().buffer)
    }

    /// Sets the safe distance in blocks beyond the border.
    pub fn set_damage_buffer(&self, buffer: f64) {
        self.border().set_damage_buffer(buffer as f32);
    }

    /// Returns the damage per second for each block beyond the safe distance.
    #[must_use]
    pub fn damage_per_block(&self) -> f64 {
        f64::from(self.border().damage_per_block)
    }

    /// Sets the damage per second for each block beyond the safe distance.
    pub fn set_damage_per_block(&self, damage: f64) {
        self.border().set_damage_per_block(damage as f32);
    }

    /// Tests horizontal coordinates against the server bounds. Minimum edges
    /// are inclusive and maximum edges are exclusive.
    #[must_use]
    pub fn contains(&self, x: f64, z: f64) -> bool {
        self.border().contains(x, z)
    }

    /// Returns the portal teleport boundary in blocks.
    #[must_use]
    pub fn portal_teleport_boundary(&self) -> i32 {
        self.border().portal_teleport_boundary
    }

    /// Sets the portal teleport boundary without moving the border center.
    pub fn set_portal_teleport_boundary(&self, max: i32) {
        self.border().portal_teleport_boundary = max;
    }

    /// Restores the server defaults and notifies players in this world.
    pub fn reset(&self) {
        self.border().reset(&self.0);
    }
}

/// Offset of block `y` from the bottom of `proto`, or `None` when `y` is outside its height.
#[must_use]
pub fn local_y(proto: &ProtoChunk, y: i32) -> Option<i32> {
    let local = i64::from(y) - i64::from(proto.bottom_y());
    if (0..i64::from(proto.height())).contains(&local) {
        i32::try_from(local).ok()
    } else {
        None
    }
}

/// `min_y..=max_y` clipped to the height of `proto`.
#[must_use]
pub fn clip_y(proto: &ProtoChunk, min_y: i32, max_y: i32) -> std::ops::RangeInclusive<i32> {
    let bottom = i32::from(proto.bottom_y());
    let top = bottom + i32::from(proto.height()) - 1;
    min_y.max(bottom)..=max_y.min(top)
}

#[api(import = "biomes", name = "biome")]
pub type Biome = BiomeId;

#[derive(Clone, Copy)]
pub struct BiomeId(pub u8);

/// Separates callback access from the host's longer-lived chunk restoration guard.
pub struct ChunkPhase(pub Arc<Mutex<ProtoChunk>>);

/// A guest that retains this handle cannot keep the chunk alive or use it in another phase.
pub struct ChunkBuffer(pub Weak<ChunkPhase>);

impl ChunkBuffer {
    fn with_chunk<T>(&self, f: impl FnOnce(&mut ProtoChunk) -> T) -> HostResult<T> {
        let phase = self.0.upgrade().ok_or("Chunk generation phase has ended")?;
        let mut chunk = phase
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(f(&mut chunk))
    }
}

#[api(resource = "chunk-buffer")]
impl ChunkBuffer {
    /// Returns the chunk X coordinate, in chunks.
    pub fn x(&self) -> HostResult<i32> {
        self.with_chunk(|chunk| chunk.x)
    }

    /// Returns the chunk Z coordinate, in chunks.
    pub fn z(&self) -> HostResult<i32> {
        self.with_chunk(|chunk| chunk.z)
    }

    /// Returns the lowest writable world Y coordinate.
    pub fn min_y(&self) -> HostResult<i32> {
        self.with_chunk(|chunk| i32::from(chunk.bottom_y()))
    }

    /// Returns the number of writable block layers.
    pub fn height(&self) -> HostResult<u32> {
        self.with_chunk(|chunk| u32::from(chunk.height()))
    }

    /// Writes at local X/Z and absolute Y. Out-of-bounds writes are ignored.
    pub fn set_block_state_id(&self, x: u8, y: i32, z: u8, state_id: u16) -> HostResult<()> {
        self.fill_cuboid(x, y, z, x, y, z, state_id)
    }

    /// Reads at local X/Z and absolute Y. Out-of-bounds reads return air.
    pub fn get_block_state_id(&self, x: u8, y: i32, z: u8) -> HostResult<u16> {
        self.with_chunk(|chunk| {
            let Some(y) = local_y(chunk, y).filter(|_| x < CHUNK_DIM && z < CHUNK_DIM) else {
                return BlockStateId::AIR.as_u16();
            };
            chunk
                .get_block_state_raw(i32::from(x), y, i32::from(z))
                .as_u16()
        })
    }

    /// Fills one horizontal layer at the given world Y coordinate.
    pub fn fill_layer(&self, y: i32, state_id: u16) -> HostResult<()> {
        self.fill_cuboid(0, y, 0, CHUNK_DIM - 1, y, CHUNK_DIM - 1, state_id)
    }

    /// Fills an inclusive range of world Y coordinates in one local column.
    pub fn fill_range(
        &self,
        x: u8,
        min_y: i32,
        max_y: i32,
        z: u8,
        state_id: u16,
    ) -> HostResult<()> {
        self.fill_cuboid(x, min_y, z, x, max_y, z, state_id)
    }

    /// Fills an inclusive box clipped to this chunk. X and Z are local, Y is absolute.
    /// As with single-block writes, an unknown state ID selects air.
    #[expect(
        clippy::too_many_arguments,
        reason = "The WIT signature passes both corners as individual coordinates"
    )]
    pub fn fill_cuboid(
        &self,
        min_x: u8,
        min_y: i32,
        min_z: u8,
        max_x: u8,
        max_y: i32,
        max_z: u8,
        state_id: u16,
    ) -> HostResult<()> {
        self.with_chunk(|chunk| {
            let start_x = chunk_pos::start_block_x(chunk.x);
            let start_z = chunk_pos::start_block_z(chunk.z);
            let state = BlockState::from_id(BlockStateId::new_or_air(state_id));
            let ys = clip_y(chunk, min_y, max_y);
            for x in min_x..=max_x.min(CHUNK_DIM - 1) {
                for y in ys.clone() {
                    for z in min_z..=max_z.min(CHUNK_DIM - 1) {
                        chunk.set_block_state(
                            start_x + i32::from(x),
                            y,
                            start_z + i32::from(z),
                            state,
                        );
                    }
                }
            }
        })
    }

    /// Sets the biome cell containing a block at local X/Z and absolute Y.
    pub fn set_biome(&self, x: u8, y: i32, z: u8, biome: Biome) -> HostResult<()> {
        self.with_chunk(|chunk| {
            let Some(y) = local_y(chunk, y).filter(|_| x < CHUNK_DIM && z < CHUNK_DIM) else {
                return;
            };
            let index = chunk.local_biome_pos_to_biome_index(
                biome_coords::from_block(i32::from(x)),
                biome_coords::from_block(y),
                biome_coords::from_block(i32::from(z)),
            );
            chunk.flat_biome_map[index] = biome.0;
        })
    }

    /// Replaces every biome cell in this chunk.
    pub fn fill_biome(&self, biome: Biome) -> HostResult<()> {
        self.with_chunk(|chunk| chunk.flat_biome_map.fill(biome.0))
    }
}

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = pumpkin_util::math::position::BlockPos;
#[api(import = "common", name = "nbt-tree")]
pub type NbtInput = crate::item_stack::NbtInput;
#[api(import = "common", name = "nbt-tree")]
pub type NbtOutput = crate::item_stack::NbtOutput;

/// A view of one loaded chunk. Reloading the same coordinates does not revive an expired view.
pub struct Chunk(pub World, pub Weak<ChunkData>);

pub fn set_chunk_force_loaded(world: &World, pos: Vector2<i32>, forced: bool) {
    let changed = {
        let mut chunks = world
            .forced_chunks
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if forced {
            chunks.insert(pos)
        } else {
            chunks.remove(&pos)
        }
    };
    if changed {
        let mut loading = world
            .level
            .chunk_loading
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if forced {
            loading.add_force_ticket(pos);
        } else {
            loading.remove_force_ticket(pos);
        }
        loading.send_change();
        drop(loading);
        world.update_active_chunks();
    }
}

fn check_column(x: i32, z: i32) -> HostResult<()> {
    let range = 0..i32::from(CHUNK_DIM);
    if range.contains(&x) && range.contains(&z) {
        Ok(())
    } else {
        Err("Chunk X and Z must be in 0..16")
    }
}

fn relative_y(data: &ChunkData, pos: BlockPos) -> Option<usize> {
    check_column(pos.0.x, pos.0.z).ok()?;
    pos.0
        .y
        .checked_sub(data.section.min_y)
        .and_then(|y| usize::try_from(y).ok())
        .filter(|y| y / usize::from(CHUNK_DIM) < data.section.count)
}

pub(crate) fn set_biome_cell(data: &ChunkData, pos: BlockPos, biome: Biome) -> bool {
    let Some(y) = relative_y(data, pos) else {
        return false;
    };
    data.section.set_relative_biome(
        biome_coords::from_block(pos.0.x) as usize,
        biome_coords::from_block(y as i32) as usize,
        biome_coords::from_block(pos.0.z) as usize,
        biome.0,
    );
    data.mark_dirty(true);
    true
}

impl Chunk {
    fn data(&self) -> HostResult<Arc<ChunkData>> {
        self.1.upgrade().ok_or("Chunk unloaded")
    }

    fn absolute(data: &ChunkData, pos: BlockPos) -> HostResult<BlockPos> {
        check_column(pos.0.x, pos.0.z)?;
        Ok(BlockPos::new(
            chunk_pos::start_block_x(data.x) + pos.0.x,
            pos.0.y,
            chunk_pos::start_block_z(data.z) + pos.0.z,
        ))
    }

    /// Distinguishes an expired handle from a position outside the chunk for legacy callers.
    pub fn loaded_biome_id(&self, pos: BlockPos) -> HostResult<Option<u8>> {
        let data = self.data()?;
        Ok(relative_y(&data, pos).and_then(|_| {
            data.section
                .get_rough_biome_absolute_y(pos.0.x as usize, pos.0.y, pos.0.z as usize)
        }))
    }

    fn light(&self, pos: BlockPos, sky: bool) -> HostResult<u8> {
        let data = self.data()?;
        let Some(y) = relative_y(&data, pos) else {
            return Ok(0);
        };
        let engine = data
            .light_engine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let layers = if sky {
            &engine.sky_light
        } else {
            &engine.block_light
        };
        let size = usize::from(CHUNK_DIM);
        Ok(layers.get(y / size).map_or(0, |layer| {
            layer.get(pos.0.x as usize, y % size, pos.0.z as usize)
        }))
    }
}

#[api(resource = "chunk")]
impl Chunk {
    /// Converts local X and Z to world coordinates for world queries such as block entities.
    pub fn absolute_pos(&self, pos: BlockPos) -> HostResult<BlockPos> {
        Self::absolute(self.data()?.as_ref(), pos)
    }

    /// Returns the X coordinate in chunks.
    pub fn x(&self) -> HostResult<i32> {
        Ok(self.data()?.x)
    }
    /// Returns the Z coordinate in chunks.
    pub fn z(&self) -> HostResult<i32> {
        Ok(self.data()?.z)
    }
    /// Opens a separate handle to the owning world, even after the chunk unloads.
    #[must_use]
    pub fn world(&self) -> World {
        self.0.clone()
    }
    /// Returns whether this view still refers to a live chunk.
    #[must_use]
    pub fn is_loaded(&self) -> bool {
        self.1.strong_count() != 0
    }
    /// Returns false after the chunk unloads.
    #[must_use]
    pub fn is_force_loaded(&self) -> bool {
        self.1.upgrade().is_some_and(|data| {
            self.0
                .forced_chunks
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .contains(&Vector2::new(data.x, data.z))
        })
    }

    /// Adds or removes the world's force ticket. Dropping the handle leaves the ticket unchanged.
    pub fn set_force_loaded(&self, forced: bool) -> HostResult<()> {
        let data = self.data()?;
        let pos = Vector2::new(data.x, data.z);
        set_chunk_force_loaded(&self.0, pos, forced);
        Ok(())
    }

    /// Returns owned handles to players and other entities. An expired view returns an empty list.
    #[must_use]
    pub fn entities(&self) -> Vec<Entity> {
        let Some(data) = self.1.upgrade() else {
            return Vec::new();
        };
        let pos = Vector2::new(data.x, data.z);
        self.0
            .players
            .load()
            .iter()
            .filter(|p| p.living_entity.entity.chunk_pos.load() == pos)
            .map(|p| p.clone() as Entity)
            .chain(
                self.0
                    .entities
                    .load()
                    .iter()
                    .filter(|e| e.get_entity().chunk_pos.load() == pos)
                    .cloned(),
            )
            .collect()
    }

    /// Returns the cumulative inhabited time in ticks.
    pub fn inhabited_time(&self) -> HostResult<i64> {
        Ok(self.data()?.inhabited_time.load(Ordering::Relaxed) as i64)
    }

    /// Sets the inhabited time in ticks, clamping negative values to zero.
    pub fn set_inhabited_time(&self, time: i64) -> HostResult<()> {
        let data = self.data()?;
        data.inhabited_time
            .store(time.max(0) as u64, Ordering::Relaxed);
        data.mark_dirty(true);
        Ok(())
    }

    /// Reads the state ID at local X and Z (0 through 15) and absolute world Y.
    /// Outside the chunk this returns air. Use the blocks interface to inspect its block and properties.
    pub fn block_state_id(&self, pos: BlockPos) -> HostResult<u16> {
        let data = self.data()?;
        let Some(y) = relative_y(&data, pos) else {
            return Ok(BlockStateId::AIR.as_u16());
        };
        Ok(data
            .get_relative_block(pos.0.x as usize, y, pos.0.z as usize)
            .unwrap_or(BlockStateId::AIR)
            .as_u16())
    }

    /// Writes a state directly and queues the block change without running placement behavior.
    /// Positions outside the chunk are ignored.
    pub fn set_block_state(&self, pos: BlockPos, state: u16) -> HostResult<()> {
        let data = self.data()?;
        if relative_y(&data, pos).is_none() {
            return Ok(());
        }
        let absolute = Self::absolute(&data, pos)?;
        let state = BlockStateId::new(state).ok_or("Invalid BlockStateId")?;
        let replaced =
            data.set_block_absolute_y(pos.0.x as usize, pos.0.y, pos.0.z as usize, state);
        if replaced != state {
            data.mark_dirty(true);
            self.0.register_block_change(absolute, state);
        }
        Ok(())
    }

    /// Returns the biome network ID, including custom biomes, or none outside the loaded chunk.
    #[must_use]
    pub fn biome_id(&self, pos: BlockPos) -> Option<u8> {
        self.loaded_biome_id(pos).ok().flatten()
    }

    /// Sets the vanilla biome of the 4 × 4 × 4 cell containing the block.
    pub fn set_biome(&self, pos: BlockPos, biome: Biome) -> HostResult<()> {
        let data = self.data()?;
        set_biome_cell(&data, pos, biome);
        Ok(())
    }

    /// Reads the world surface heightmap at local X and Z.
    pub fn top_block_y(&self, x: i32, z: i32) -> HostResult<i32> {
        check_column(x, z)?;
        let data = self.data()?;
        Ok(data
            .heightmap
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(ChunkHeightmapType::WorldSurface, x, z, data.section.min_y))
    }

    /// Returns sky light at local X and Z and absolute Y.
    pub fn sky_light(&self, pos: BlockPos) -> HostResult<u8> {
        self.light(pos, true)
    }
    /// Returns block light at local X and Z and absolute Y.
    pub fn block_light(&self, pos: BlockPos) -> HostResult<u8> {
        self.light(pos, false)
    }
    /// Stores a namespaced NBT value on this chunk.
    pub fn set_custom_data(
        &self,
        namespace: &str,
        key: &str,
        value: NbtInput,
    ) -> HostResult<(), String> {
        self.data()?.set_custom_data(namespace, key, value?);
        Ok(())
    }

    /// Reads a namespaced NBT value, if present.
    pub fn get_custom_data(&self, namespace: &str, key: &str) -> HostResult<Option<NbtOutput>> {
        Ok(self.data()?.get_custom_data(namespace, key))
    }

    /// Removes the value for this namespace and key.
    pub fn remove_custom_data(&self, namespace: &str, key: &str) -> HostResult<()> {
        self.data()?.remove_custom_data(namespace, key);
        Ok(())
    }

    /// Checks whether the key exists without copying its value.
    pub fn has_custom_data(&self, namespace: &str, key: &str) -> HostResult<bool> {
        Ok(self.data()?.has_custom_data(namespace, key))
    }
}
