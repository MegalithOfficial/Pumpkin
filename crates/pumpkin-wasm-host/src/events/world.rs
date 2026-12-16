use std::sync::Arc;

use crate::state::PluginHostState;
use crate::{
    events::{
        CleanupEvent, ToFromWasmEvent, consume_world, from_wasm_block_position,
        to_wasm_block_position,
    },
    pumpkin::plugin::event::{
        ChunkLoadEvent as ChunkLoadEventData, ChunkSaveEvent as ChunkSaveEventData,
        ChunkSendEvent as ChunkSendEventData,
    },
};
use pumpkin_core::plugin::world::{
    chunk_load::ChunkLoad, chunk_save::ChunkSave, chunk_send::ChunkSend,
};

impl ToFromWasmEvent for ChunkLoad {
    type Wit = ChunkLoadEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");

        let (chunk_x, chunk_z) = self
            .chunk
            .try_read()
            .map_or((0, 0), |guard| (guard.x, guard.z));

        Ok(Self::Wit {
            target_world,
            chunk_x,
            chunk_z,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        let world = consume_world(state, &data.target_world);
        let chunk_data = pumpkin_world::chunk::ChunkData {
            section: pumpkin_world::chunk::ChunkSections::new(24, -64),
            heightmap: std::sync::Mutex::new(pumpkin_world::chunk::ChunkHeightmaps::default()),
            x: data.chunk_x,
            z: data.chunk_z,
            block_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            fluid_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            block_entity_snapshot_revision: std::sync::atomic::AtomicU64::new(0),
            pending_block_entities: std::sync::Mutex::new(std::collections::HashMap::default()),
            light_engine: std::sync::Mutex::new(pumpkin_world::chunk::ChunkLight::default()),
            light_populated: std::sync::atomic::AtomicBool::new(false),
            status: pumpkin_data::chunk::ChunkStatus::Empty,
            blending_data: None,
            dirty: std::sync::atomic::AtomicBool::new(false),
            inhabited_time: std::sync::atomic::AtomicU64::new(0),
            custom_data: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            sky_light_height_cache: std::sync::atomic::AtomicU32::new(0),
            preserved_tags: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            structure_spawn_bounds: pumpkin_world::chunk::StructureSpawnCache::empty(),
        };
        Ok(Self {
            world,
            chunk: Arc::new(tokio::sync::RwLock::new(chunk_data)),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for ChunkSave {
    type Wit = ChunkSaveEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");

        let (chunk_x, chunk_z) = self
            .chunk
            .try_read()
            .map_or((0, 0), |guard| (guard.x, guard.z));

        Ok(Self::Wit {
            target_world,
            chunk_x,
            chunk_z,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        let world = consume_world(state, &data.target_world);
        let chunk_data = pumpkin_world::chunk::ChunkData {
            section: pumpkin_world::chunk::ChunkSections::new(24, -64),
            heightmap: std::sync::Mutex::new(pumpkin_world::chunk::ChunkHeightmaps::default()),
            x: data.chunk_x,
            z: data.chunk_z,
            block_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            fluid_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            block_entity_snapshot_revision: std::sync::atomic::AtomicU64::new(0),
            pending_block_entities: std::sync::Mutex::new(std::collections::HashMap::default()),
            light_engine: std::sync::Mutex::new(pumpkin_world::chunk::ChunkLight::default()),
            light_populated: std::sync::atomic::AtomicBool::new(false),
            status: pumpkin_data::chunk::ChunkStatus::Empty,
            blending_data: None,
            dirty: std::sync::atomic::AtomicBool::new(false),
            inhabited_time: std::sync::atomic::AtomicU64::new(0),
            custom_data: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            sky_light_height_cache: std::sync::atomic::AtomicU32::new(0),
            preserved_tags: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            structure_spawn_bounds: pumpkin_world::chunk::StructureSpawnCache::empty(),
        };
        Ok(Self {
            world,
            chunk: Arc::new(tokio::sync::RwLock::new(chunk_data)),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent for ChunkSend {
    type Wit = ChunkSendEventData;

    fn to_wasm_event(&self, state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        let target_world = state
            .add(self.world.clone())
            .expect("failed to add world resource");

        Ok(Self::Wit {
            target_world,
            chunk_x: self.chunk.x,
            chunk_z: self.chunk.z,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, state: &mut PluginHostState) -> wasmtime::Result<Self> {
        let world = consume_world(state, &data.target_world);
        let chunk_data = pumpkin_world::chunk::ChunkData {
            section: pumpkin_world::chunk::ChunkSections::new(24, -64),
            heightmap: std::sync::Mutex::new(pumpkin_world::chunk::ChunkHeightmaps::default()),
            x: data.chunk_x,
            z: data.chunk_z,
            block_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            fluid_ticks: pumpkin_world::tick::scheduler::ChunkTickScheduler::default(),
            block_entity_snapshot_revision: std::sync::atomic::AtomicU64::new(0),
            pending_block_entities: std::sync::Mutex::new(std::collections::HashMap::default()),
            light_engine: std::sync::Mutex::new(pumpkin_world::chunk::ChunkLight::default()),
            light_populated: std::sync::atomic::AtomicBool::new(false),
            status: pumpkin_data::chunk::ChunkStatus::Empty,
            blending_data: None,
            dirty: std::sync::atomic::AtomicBool::new(false),
            inhabited_time: std::sync::atomic::AtomicU64::new(0),
            custom_data: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            sky_light_height_cache: std::sync::atomic::AtomicU32::new(0),
            preserved_tags: std::sync::Mutex::new(pumpkin_nbt::compound::NbtCompound::new()),
            structure_spawn_bounds: pumpkin_world::chunk::StructureSpawnCache::empty(),
        };
        Ok(Self {
            world,
            chunk: Arc::new(chunk_data),
            cancelled: data.cancelled,
        })
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::world::chunk_populate::ChunkPopulateEvent
{
    type Wit = crate::pumpkin::plugin::event::ChunkPopulateEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            chunk_x: self.chunk_pos.x,
            chunk_z: self.chunk_pos.y,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            chunk_pos: pumpkin_util::math::vector2::Vector2::new(data.chunk_x, data.chunk_z),
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent for pumpkin_core::plugin::api::events::world::chunk_unload::ChunkUnloadEvent {
    type Wit = crate::pumpkin::plugin::event::ChunkUnloadEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            chunk_x: self.chunk_pos.x,
            chunk_z: self.chunk_pos.y,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            chunk_pos: pumpkin_util::math::vector2::Vector2::new(data.chunk_x, data.chunk_z),
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::world::entities_load::EntitiesLoadEvent
{
    type Wit = crate::pumpkin::plugin::event::EntitiesLoadEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            chunk_x: self.chunk_pos.x,
            chunk_z: self.chunk_pos.y,
            entity_count: self.entity_count as u32,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            chunk_pos: pumpkin_util::math::vector2::Vector2::new(data.chunk_x, data.chunk_z),
            entity_count: data.entity_count as usize,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::world::entities_unload::EntitiesUnloadEvent
{
    type Wit = crate::pumpkin::plugin::event::EntitiesUnloadEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            chunk_x: self.chunk_pos.x,
            chunk_z: self.chunk_pos.y,
            entity_count: self.entity_count as u32,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            chunk_pos: pumpkin_util::math::vector2::Vector2::new(data.chunk_x, data.chunk_z),
            entity_count: data.entity_count as usize,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::world::portal_create::PortalCreateEvent
{
    type Wit = crate::pumpkin::plugin::event::PortalCreateEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            pos: to_wasm_block_position(self.block_pos),
            portal_type: format!("{:?}", self.portal_type),
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            block_pos: from_wasm_block_position(data.pos),
            portal_type: match data.portal_type.as_str() {
                "Nether" => {
                    pumpkin_core::plugin::api::events::world::portal_create::PortalType::Nether
                }
                "End" => pumpkin_core::plugin::api::events::world::portal_create::PortalType::End,
                _ => pumpkin_core::plugin::api::events::world::portal_create::PortalType::Custom,
            },
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}

impl ToFromWasmEvent
    for pumpkin_core::plugin::api::events::world::structure_grow::StructureGrowEvent
{
    type Wit = crate::pumpkin::plugin::event::StructureGrowEvent;

    fn to_wasm_event(&self, _state: &mut PluginHostState) -> wasmtime::Result<Self::Wit> {
        Ok(Self::Wit {
            pos: to_wasm_block_position(self.block_pos),
            species: format!("{:?}", self.species),
            bone_meal: self.bone_meal,
            cancelled: self.cancelled,
        })
    }

    fn from_wasm_event(data: Self::Wit, _state: &mut PluginHostState) -> wasmtime::Result<Self> {
        Ok(Self {
            block_pos: from_wasm_block_position(data.pos),
            species: match data.species.as_str() {
                "Oak" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Oak,
                "Spruce" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Spruce,
                "Birch" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Birch,
                "Jungle" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Jungle,
                "Acacia" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Acacia,
                "DarkOak" => {
                    pumpkin_core::plugin::api::events::world::structure_grow::TreeType::DarkOak
                }
                "Mangrove" => {
                    pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Mangrove
                }
                "Cherry" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Cherry,
                "Poplar" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Poplar,
                "Azalea" => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Azalea,
                "BrownMushroom" => {
                    pumpkin_core::plugin::api::events::world::structure_grow::TreeType::BrownMushroom
                }
                "RedMushroom" => {
                    pumpkin_core::plugin::api::events::world::structure_grow::TreeType::RedMushroom
                }
                _ => pumpkin_core::plugin::api::events::world::structure_grow::TreeType::Custom,
            },
            bone_meal: data.bone_meal,
            cancelled: data.cancelled,
        })
    }

    fn apply_wasm_event(
        &mut self,
        data: Self::Wit,
        state: &mut PluginHostState,
    ) -> wasmtime::Result<()> {
        data.cleanup_event(state);
        self.cancelled = data.cancelled;
        Ok(())
    }
}
