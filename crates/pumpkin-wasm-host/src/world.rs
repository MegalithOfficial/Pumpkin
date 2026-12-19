use crate::LockIgnorePoison;

use pumpkin_data::BlockDirection as InternalBlockDirection;
use pumpkin_data::block_properties::NoteblockInstrument as InternalNoteblockInstrument;
use pumpkin_data::block_state::PistonBehavior;
use pumpkin_util::math::position::BlockPos;
use pumpkin_world::chunk::ChunkHeightmapType;
use pumpkin_world::world::BlockFlags;
use std::sync::{Arc, Mutex as StdMutex};
use wasmtime::component::Resource;

use crate::pumpkin::plugin::game_rules::{
    GameRule as WitGameRule, GameRuleValue as WitGameRuleValue,
};
use crate::pumpkin::plugin::world::{
    Block as WitBlock, BlockDirection as WitBlockDirection, BlockFlags as WitBlockFlags,
    BlockPos as WitBlockPos, BlockState as WitBlockState, BlockStateInfo as WitBlockStateInfo,
    BoundingBox as WitBoundingBox, Flammable as WitFlammable,
    NoteblockInstrument as WitNoteblockInstrument, PistonBehavior as WitPistonBehavior,
    RayTraceBlockResult as WitRayTraceBlockResult, RayTraceEntityResult as WitRayTraceEntityResult,
    WorldDifficulty, WorldSpawnLocation as WitWorldSpawnLocation,
};
use crate::pumpkin::{self, plugin::world::World};
use crate::state::PluginHostState;
use pumpkin_core::world::explosion::ExplosionInteraction;
use pumpkin_data::game_rules::{GameRule, GameRuleValue};
use pumpkin_plugin_host::world::{BiomeId, ChunkBuffer, ChunkPhase};

impl From<WitGameRule> for &'static GameRule {
    fn from(rule: WitGameRule) -> Self {
        // Both lists are emitted in registry order by pumpkin-codegen.
        &GameRule::all()[rule as usize]
    }
}

impl From<GameRuleValue<i64, bool>> for WitGameRuleValue {
    fn from(value: GameRuleValue<i64, bool>) -> Self {
        match value {
            GameRuleValue::Int(v) => {
                Self::Int(v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
            }
            GameRuleValue::Bool(v) => Self::Bool(v),
        }
    }
}

impl From<WitGameRuleValue> for GameRuleValue<i64, bool> {
    fn from(value: WitGameRuleValue) -> Self {
        match value {
            WitGameRuleValue::Int(v) => Self::Int(i64::from(v)),
            WitGameRuleValue::Bool(v) => Self::Bool(v),
        }
    }
}

impl From<WitWorldSpawnLocation> for pumpkin_plugin_host::worlds::SpawnLocation {
    fn from(location: WitWorldSpawnLocation) -> Self {
        (location.pos.into(), location.yaw, location.pitch)
    }
}

impl From<pumpkin_plugin_host::worlds::SpawnLocation> for WitWorldSpawnLocation {
    fn from((pos, yaw, pitch): pumpkin_plugin_host::worlds::SpawnLocation) -> Self {
        Self {
            pos: pos.into(),
            yaw,
            pitch,
        }
    }
}

impl From<WorldDifficulty> for pumpkin_util::Difficulty {
    fn from(value: WorldDifficulty) -> Self {
        match value {
            WorldDifficulty::Peaceful => Self::Peaceful,
            WorldDifficulty::Easy => Self::Easy,
            WorldDifficulty::Normal => Self::Normal,
            WorldDifficulty::Hard => Self::Hard,
        }
    }
}

impl From<pumpkin_util::Difficulty> for WorldDifficulty {
    fn from(value: pumpkin_util::Difficulty) -> Self {
        match value {
            pumpkin_util::Difficulty::Peaceful => Self::Peaceful,
            pumpkin_util::Difficulty::Easy => Self::Easy,
            pumpkin_util::Difficulty::Normal => Self::Normal,
            pumpkin_util::Difficulty::Hard => Self::Hard,
        }
    }
}

impl From<WitBlockFlags> for BlockFlags {
    fn from(flags: WitBlockFlags) -> Self {
        let mut internal = Self::empty();
        if flags.contains(WitBlockFlags::NOTIFY_NEIGHBORS) {
            internal |= Self::NOTIFY_NEIGHBORS;
        }
        if flags.contains(WitBlockFlags::NOTIFY_LISTENERS) {
            internal |= Self::NOTIFY_LISTENERS;
        }
        if flags.contains(WitBlockFlags::FORCE_STATE) {
            internal |= Self::FORCE_STATE;
        }
        if flags.contains(WitBlockFlags::SKIP_DROPS) {
            internal |= Self::SKIP_DROPS;
        }
        if flags.contains(WitBlockFlags::MOVED) {
            internal |= Self::MOVED;
        }
        if flags.contains(WitBlockFlags::SKIP_REDSTONE_WIRE_STATE_REPLACEMENT) {
            internal |= Self::SKIP_REDSTONE_WIRE_STATE_REPLACEMENT;
        }
        if flags.contains(WitBlockFlags::SKIP_BLOCK_ENTITY_REPLACED_CALLBACK) {
            internal |= Self::SKIP_BLOCK_ENTITY_REPLACED_CALLBACK;
        }
        if flags.contains(WitBlockFlags::SKIP_BLOCK_ADDED_CALLBACK) {
            internal |= Self::SKIP_BLOCK_ADDED_CALLBACK;
        }
        internal
    }
}

pub(crate) const fn to_wasm_block_direction(dir: InternalBlockDirection) -> WitBlockDirection {
    match dir {
        InternalBlockDirection::Down => WitBlockDirection::Down,
        InternalBlockDirection::Up => WitBlockDirection::Up,
        InternalBlockDirection::North => WitBlockDirection::North,
        InternalBlockDirection::South => WitBlockDirection::South,
        InternalBlockDirection::West => WitBlockDirection::West,
        InternalBlockDirection::East => WitBlockDirection::East,
    }
}

pub(crate) const fn to_wit_noteblock_instrument(
    instr: InternalNoteblockInstrument,
) -> WitNoteblockInstrument {
    match instr {
        InternalNoteblockInstrument::Harp => WitNoteblockInstrument::Harp,
        InternalNoteblockInstrument::Basedrum => WitNoteblockInstrument::Basedrum,
        InternalNoteblockInstrument::Snare => WitNoteblockInstrument::Snare,
        InternalNoteblockInstrument::Hat => WitNoteblockInstrument::Hat,
        InternalNoteblockInstrument::Bass => WitNoteblockInstrument::Bass,
        InternalNoteblockInstrument::Flute => WitNoteblockInstrument::Flute,
        InternalNoteblockInstrument::Bell => WitNoteblockInstrument::Bell,
        InternalNoteblockInstrument::Guitar => WitNoteblockInstrument::Guitar,
        InternalNoteblockInstrument::Chime => WitNoteblockInstrument::Chime,
        InternalNoteblockInstrument::Xylophone => WitNoteblockInstrument::Xylophone,
        InternalNoteblockInstrument::IronXylophone => WitNoteblockInstrument::IronXylophone,
        InternalNoteblockInstrument::CowBell => WitNoteblockInstrument::CowBell,
        InternalNoteblockInstrument::Didgeridoo => WitNoteblockInstrument::Didgeridoo,
        InternalNoteblockInstrument::Bit => WitNoteblockInstrument::Bit,
        InternalNoteblockInstrument::Banjo => WitNoteblockInstrument::Banjo,
        InternalNoteblockInstrument::Pling => WitNoteblockInstrument::Pling,
        InternalNoteblockInstrument::Trumpet => WitNoteblockInstrument::Trumpet,
        InternalNoteblockInstrument::TrumpetExposed => WitNoteblockInstrument::TrumpetExposed,
        InternalNoteblockInstrument::TrumpetOxidized => WitNoteblockInstrument::TrumpetOxidized,
        InternalNoteblockInstrument::TrumpetWeathered => WitNoteblockInstrument::TrumpetWeathered,
        InternalNoteblockInstrument::Zombie => WitNoteblockInstrument::Zombie,
        InternalNoteblockInstrument::Skeleton => WitNoteblockInstrument::Skeleton,
        InternalNoteblockInstrument::Creeper => WitNoteblockInstrument::Creeper,
        InternalNoteblockInstrument::Dragon => WitNoteblockInstrument::Dragon,
        InternalNoteblockInstrument::WitherSkeleton => WitNoteblockInstrument::WitherSkeleton,
        InternalNoteblockInstrument::Piglin => WitNoteblockInstrument::Piglin,
        InternalNoteblockInstrument::CustomHead => WitNoteblockInstrument::CustomHead,
    }
}

pub(crate) const fn to_wit_bounding_box(
    bb: pumpkin_util::math::boundingbox::BoundingBox,
) -> WitBoundingBox {
    WitBoundingBox {
        min: (bb.min.x, bb.min.y, bb.min.z),
        max: (bb.max.x, bb.max.y, bb.max.z),
    }
}

pub(crate) fn to_wit_block(block: &pumpkin_data::Block) -> WitBlock {
    WitBlock {
        id: block.id.as_u16(),
        name: block.name.to_string(),
        hardness: block.hardness,
        blast_resistance: block.blast_resistance,
        map_color: block.map_color,
        slipperiness: block.slipperiness,
        velocity_multiplier: block.velocity_multiplier,
        jump_velocity_multiplier: block.jump_velocity_multiplier,
        item_id: block.item_id,
        default_state_id: block.default_state.id.as_u16(),
        state_ids: block.states.iter().map(|s| s.id.as_u16()).collect(),
        is_solid: block.is_solid(),
        is_air: block.is_air(),
        is_flammable: block.flammable.is_some(),
        flammable: block.flammable.as_ref().map(|f| WitFlammable {
            spread_chance: f.spread_chance,
            burn_chance: f.burn_chance,
        }),
    }
}

pub(crate) fn to_wit_block_state(
    state: &pumpkin_data::BlockState,
    pos: Option<&BlockPos>,
) -> WitBlockState {
    let dummy_pos = BlockPos::new(0, 0, 0);
    let internal_pos = pos.unwrap_or(&dummy_pos);
    let block = pumpkin_data::Block::from_state_id(state.id);
    WitBlockState {
        id: state.id.as_u16(),
        block_id: block.id.as_u16(),
        block_name: block.name.to_string(),
        luminance: state.luminance,
        opacity: state.opacity,
        hardness: block.hardness,
        is_air: state.is_air(),
        is_liquid: state.is_liquid(),
        is_solid: state.is_solid(),
        is_full_cube: state.is_full_cube(),
        has_random_ticks: state.has_random_ticks(),
        piston_behavior: match block.piston_behavior {
            PistonBehavior::Normal => WitPistonBehavior::Normal,
            PistonBehavior::Destroy => WitPistonBehavior::Destroy,
            PistonBehavior::Block => WitPistonBehavior::Block,
            PistonBehavior::Ignore => WitPistonBehavior::Ignore,
            PistonBehavior::PushOnly => WitPistonBehavior::PushOnly,
        },
        burnable: state.burnable(),
        tool_required: state.tool_required(),
        sided_transparency: state.sided_transparency(),
        replaceable: state.replaceable(),
        is_solid_block: state.is_solid_block(),
        block_entity_type: block.block_entity_type,
        instrument: to_wit_noteblock_instrument(block.instrument),
        collision_shapes: state
            .get_block_collision_shapes_at(internal_pos)
            .map(to_wit_bounding_box)
            .collect(),
        outline_shapes: state
            .get_block_outline_shapes_at(internal_pos)
            .map(to_wit_bounding_box)
            .collect(),
        down_side_solid: state.is_side_solid(InternalBlockDirection::Down),
        up_side_solid: state.is_side_solid(InternalBlockDirection::Up),
        north_side_solid: state.is_side_solid(InternalBlockDirection::North),
        south_side_solid: state.is_side_solid(InternalBlockDirection::South),
        west_side_solid: state.is_side_solid(InternalBlockDirection::West),
        east_side_solid: state.is_side_solid(InternalBlockDirection::East),
        down_center_solid: state.is_center_solid(InternalBlockDirection::Down),
        up_center_solid: state.is_center_solid(InternalBlockDirection::Up),
        map_color: block.map_color,
        properties: pumpkin_plugin_host::blocks::properties(state.id.as_u16()),
    }
}

impl From<pumpkin_plugin_host::blocks::Block> for WitBlock {
    fn from(block: pumpkin_plugin_host::blocks::Block) -> Self {
        to_wit_block(block)
    }
}

impl From<pumpkin_plugin_host::blocks::BlockState> for WitBlockState {
    fn from(state: pumpkin_plugin_host::blocks::BlockState) -> Self {
        to_wit_block_state(state, None)
    }
}

impl From<pumpkin_plugin_host::blocks::BlockStateInfo> for WitBlockStateInfo {
    fn from(info: pumpkin_plugin_host::blocks::BlockStateInfo) -> Self {
        Self {
            name: info.name,
            properties: info.properties,
        }
    }
}

impl pumpkin::plugin::particles::Host for PluginHostState {}
impl pumpkin::plugin::sounds::Host for PluginHostState {}

impl pumpkin::plugin::world::HostWorld for PluginHostState {
    fn drop(&mut self, rep: Resource<World>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin_plugin_host::world_generation::GeneratorBackend for crate::plugin::WasmPlugin {
    fn callback(
        self: Arc<Self>,
        context: &Arc<pumpkin_core::plugin::Context>,
        world: &pumpkin_plugin_host::worlds::World,
        generator_id: u32,
    ) -> Arc<dyn pumpkin_world::generation::generator::CustomChunkGenerator> {
        Arc::new(WasmChunkGenerator {
            generator_id,
            plugin: Arc::downgrade(&self),
            dimension: world.dimension.clone(),
            seed: world.level.seed.0,
            context: Arc::downgrade(context),
            runtime: context.server.runtime.clone(),
        })
    }

    fn compile(
        &self,
        bytes: &[u8],
        dimension: pumpkin_data::dimension::Dimension,
        seed: u64,
        config: Vec<u8>,
    ) -> Result<Arc<dyn pumpkin_world::generation::generator::CustomChunkGenerator>, String> {
        let worker = crate::worldgen_worker::SyncWasmWorldgen::new(
            bytes,
            dimension,
            seed,
            config,
            self.cache_dir.as_deref(),
        )
        .map_err(|err| err.to_string())?;
        Ok(Arc::new(worker))
    }
}

impl From<pumpkin::plugin::entity_types::EntityType>
    for pumpkin_plugin_host::world_spawns::EntityType
{
    fn from(value: pumpkin::plugin::entity_types::EntityType) -> Self {
        crate::entity::from_wit_entity_type(value).map_err(|error| error.to_string())
    }
}

impl From<pumpkin::plugin::world::HeightmapType> for ChunkHeightmapType {
    fn from(value: pumpkin::plugin::world::HeightmapType) -> Self {
        use pumpkin::plugin::world::HeightmapType;
        match value {
            HeightmapType::WorldSurface => Self::WorldSurface,
            HeightmapType::MotionBlocking => Self::MotionBlocking,
            HeightmapType::MotionBlockingNoLeaves => Self::MotionBlockingNoLeaves,
        }
    }
}

impl From<pumpkin_plugin_host::terrain::StateAt> for WitBlockState {
    fn from(value: pumpkin_plugin_host::terrain::StateAt) -> Self {
        to_wit_block_state(value.0, Some(&value.1))
    }
}

impl From<pumpkin::plugin::sounds::Sound> for pumpkin_plugin_host::world_effects::Sound {
    fn from(sound: pumpkin::plugin::sounds::Sound) -> Self {
        from_wit_sound(sound).map_err(|error| error.to_string())
    }
}

impl From<pumpkin::plugin::sounds::SoundCategory> for pumpkin_data::sound::SoundCategory {
    fn from(value: pumpkin::plugin::sounds::SoundCategory) -> Self {
        from_wit_sound_category(value)
    }
}

impl From<pumpkin::plugin::particles::Particle> for pumpkin_plugin_host::world_effects::Particle {
    fn from(value: pumpkin::plugin::particles::Particle) -> Self {
        pumpkin_data::particle::Particle::from_id(value as u16).ok_or("Invalid particle ID")
    }
}

impl From<pumpkin::plugin::world::ExplosionInteraction> for ExplosionInteraction {
    fn from(value: pumpkin::plugin::world::ExplosionInteraction) -> Self {
        use pumpkin::plugin::world::ExplosionInteraction as Interaction;
        match value {
            Interaction::None => Self::None,
            Interaction::Block => Self::Block,
            Interaction::Mob => Self::Mob,
            Interaction::Tnt => Self::Tnt,
            Interaction::Trigger => Self::Trigger,
        }
    }
}

impl From<pumpkin_plugin_host::world_queries::BlockHit> for WitRayTraceBlockResult {
    fn from((pos, face, hit): pumpkin_plugin_host::world_queries::BlockHit) -> Self {
        Self {
            pos: pos.into(),
            face: to_wasm_block_direction(face),
            hit_pos: hit.into(),
        }
    }
}

impl WitRayTraceEntityResult {
    pub(crate) fn from_host(
        state: &mut PluginHostState,
        (entity, hit, distance): pumpkin_plugin_host::world_queries::RayTraceEntityResult,
    ) -> wasmtime::Result<Self> {
        Ok(Self {
            entity: state.add(entity)?,
            hit_pos: hit.into(),
            distance,
        })
    }

    pub(crate) fn from_host_many(
        state: &mut PluginHostState,
        hits: Vec<pumpkin_plugin_host::world_queries::RayTraceEntityResult>,
    ) -> wasmtime::Result<Vec<Self>> {
        let mut results = Vec::with_capacity(hits.len());
        for hit in hits {
            match Self::from_host(state, hit) {
                Ok(hit) => results.push(hit),
                Err(error) => {
                    for hit in results {
                        state.discard(hit.entity);
                    }
                    return Err(error);
                }
            }
        }
        Ok(results)
    }
}

impl From<WitBlockPos> for BlockPos {
    fn from(pos: WitBlockPos) -> Self {
        Self::new(pos.x, pos.y, pos.z)
    }
}

impl From<pumpkin::plugin::biomes::Biome> for BiomeId {
    fn from(biome: pumpkin::plugin::biomes::Biome) -> Self {
        Self(biome as u8)
    }
}

struct ProtoChunkRestore<'a> {
    target: &'a mut pumpkin_world::ProtoChunk,
    source: Arc<StdMutex<pumpkin_world::ProtoChunk>>,
}

impl Drop for ProtoChunkRestore<'_> {
    fn drop(&mut self) {
        let mut source = self.source.lock_ignore_poison();
        std::mem::swap(self.target, &mut source);
    }
}

#[derive(Clone)]
pub struct WasmChunkGenerator {
    pub generator_id: u32,
    plugin: std::sync::Weak<crate::plugin::WasmPlugin>,
    context: std::sync::Weak<pumpkin_core::plugin::Context>,
    pub dimension: pumpkin_data::dimension::Dimension,
    pub seed: u64,
    pub runtime: tokio::runtime::Handle,
}

impl WasmChunkGenerator {
    fn invoke_phase(
        &self,
        phase: pumpkin::plugin::world::GenerationPhase,
        proto_chunk: &mut pumpkin_world::ProtoChunk,
    ) {
        let x = proto_chunk.x;
        let z = proto_chunk.z;
        let placeholder_generator =
            pumpkin_world::generation::generator::WorldGenerator::Custom(Arc::new(self.clone()));
        let placeholder = pumpkin_world::ProtoChunk::new(x, z, &placeholder_generator);
        let owned_proto_chunk = std::mem::replace(proto_chunk, placeholder);
        let shared_proto_chunk = Arc::new(StdMutex::new(owned_proto_chunk));
        let _restore = ProtoChunkRestore {
            target: proto_chunk,
            source: Arc::clone(&shared_proto_chunk),
        };

        let generator_id = self.generator_id;
        let run = async {
            // Fail the phase like any other callback error. Publishing a partially generated
            // chunk on unload would persist missing terrain.
            let result = async {
                let plugin = self
                    .plugin
                    .upgrade()
                    .ok_or_else(|| wasmtime::Error::msg("generator plugin unloaded"))?;
                let owner = plugin.clone();
                let context = self.context.clone();
                plugin
                    .store
                    .call_guest(move |mut guest| {
                        Box::pin(async move {
                            let _context = context
                                .upgrade()
                                .filter(|context| !context.is_sealed())
                                .ok_or_else(|| wasmtime::Error::msg("generator plugin unloaded"))?;
                            let instance = owner.instance::<crate::Plugin>();
                            let active = Arc::new(ChunkPhase(shared_proto_chunk));
                            let chunk_buffer = ChunkBuffer(Arc::downgrade(&active));
                            // This is an owned WIT argument. The guest may drop it and reuse
                            // the table slot before returning, so never delete it by index here.
                            let buffer =
                                guest.with(|mut store| store.data_mut().add(chunk_buffer))?;
                            instance
                                .call_handle_generate_phase(&mut guest, generator_id, phase, buffer)
                                .await
                        })
                    })
                    .await
            }
            .await;
            if let Err(error) = result {
                panic!("Wasm chunk generation phase failed for generator {generator_id}: {error}");
            }
        };

        // Tokio runtime probably won't be available since chunk gen happens on rayon
        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| {
                self.runtime.block_on(run);
            });
        } else {
            self.runtime.block_on(run);
        }
    }
}

impl pumpkin_world::generation::generator::CustomChunkGenerator for WasmChunkGenerator {
    fn dimension(&self) -> &pumpkin_data::dimension::Dimension {
        &self.dimension
    }

    fn seed(&self) -> u64 {
        self.seed
    }

    fn step_to_biomes(&self, chunk: &mut pumpkin_world::ProtoChunk) {
        self.invoke_phase(pumpkin::plugin::world::GenerationPhase::Biomes, chunk);
        chunk.stage = pumpkin_world::chunk_system::StagedChunkEnum::Biomes;
    }

    fn step_to_noise(&self, chunk: &mut pumpkin_world::ProtoChunk) {
        self.invoke_phase(pumpkin::plugin::world::GenerationPhase::Noise, chunk);
        chunk.stage = pumpkin_world::chunk_system::StagedChunkEnum::Noise;
    }

    fn step_to_surface(&self, chunk: &mut pumpkin_world::ProtoChunk) {
        self.invoke_phase(pumpkin::plugin::world::GenerationPhase::Surface, chunk);
        chunk.stage = pumpkin_world::chunk_system::StagedChunkEnum::Surface;
    }

    fn step_to_carvers(&self, chunk: &mut pumpkin_world::ProtoChunk) {
        chunk.stage = pumpkin_world::chunk_system::StagedChunkEnum::Carvers;
    }

    fn step_to_features(
        &self,
        cache: &mut pumpkin_world::chunk_system::generation_cache::Cache,
        _block_registry: &dyn pumpkin_world::world::WorldPortalExt,
    ) {
        let mid = ((cache.size * cache.size) >> 1) as usize;
        let chunk = cache.chunks[mid].get_proto_chunk_mut();
        self.invoke_phase(pumpkin::plugin::world::GenerationPhase::Features, chunk);
        chunk.stage = pumpkin_world::chunk_system::StagedChunkEnum::Features;
    }
}

pub(crate) fn from_wit_sound(
    sound: pumpkin::plugin::sounds::Sound,
) -> wasmtime::Result<pumpkin_data::sound::Sound> {
    // The WIT enum is generated from the same sound list as `Sound`, in the same order.
    let index = sound as usize;
    pumpkin_data::sound::Sound::slice()
        .get(index)
        .copied()
        .ok_or_else(|| wasmtime::Error::msg(format!("Invalid sound index: {index}")))
}

#[must_use]
pub const fn from_wit_sound_category(
    category: pumpkin::plugin::sounds::SoundCategory,
) -> pumpkin_data::sound::SoundCategory {
    match category {
        pumpkin::plugin::sounds::SoundCategory::Master => {
            pumpkin_data::sound::SoundCategory::Master
        }
        pumpkin::plugin::sounds::SoundCategory::Music => pumpkin_data::sound::SoundCategory::Music,
        pumpkin::plugin::sounds::SoundCategory::Records => {
            pumpkin_data::sound::SoundCategory::Records
        }
        pumpkin::plugin::sounds::SoundCategory::Weather => {
            pumpkin_data::sound::SoundCategory::Weather
        }
        pumpkin::plugin::sounds::SoundCategory::Blocks => {
            pumpkin_data::sound::SoundCategory::Blocks
        }
        pumpkin::plugin::sounds::SoundCategory::Hostile => {
            pumpkin_data::sound::SoundCategory::Hostile
        }
        pumpkin::plugin::sounds::SoundCategory::Neutral => {
            pumpkin_data::sound::SoundCategory::Neutral
        }
        pumpkin::plugin::sounds::SoundCategory::Players => {
            pumpkin_data::sound::SoundCategory::Players
        }
        pumpkin::plugin::sounds::SoundCategory::Ambient => {
            pumpkin_data::sound::SoundCategory::Ambient
        }
        pumpkin::plugin::sounds::SoundCategory::Voice => pumpkin_data::sound::SoundCategory::Voice,
        pumpkin::plugin::sounds::SoundCategory::Ui => pumpkin_data::sound::SoundCategory::Ui,
    }
}

impl From<pumpkin::plugin::world::GeneratorPhases>
    for pumpkin_world::generation::generator::GeneratorPhases
{
    fn from(phases: pumpkin::plugin::world::GeneratorPhases) -> Self {
        use pumpkin::plugin::world::PhaseMode as WitPhaseMode;
        use pumpkin_world::generation::generator::PhaseMode;

        let convert_mode = |mode: WitPhaseMode| match mode {
            WitPhaseMode::Vanilla => PhaseMode::Vanilla,
            WitPhaseMode::Custom => PhaseMode::Custom,
            WitPhaseMode::Skip => PhaseMode::Skip,
        };
        Self {
            biomes: convert_mode(phases.biomes),
            noise: convert_mode(phases.noise),
            surface: convert_mode(phases.surface),
            carvers: convert_mode(phases.carvers),
            features: convert_mode(phases.features),
            vanilla_structures: phases.vanilla_structures,
        }
    }
}

impl From<pumpkin::plugin::world::OverlayPhases>
    for pumpkin_world::generation::generator::OverlayPhases
{
    fn from(phases: pumpkin::plugin::world::OverlayPhases) -> Self {
        use pumpkin::plugin::world::OverlayPhases;
        Self {
            biomes: phases.contains(OverlayPhases::BIOMES),
            noise: phases.contains(OverlayPhases::NOISE),
            surface: phases.contains(OverlayPhases::SURFACE),
            carvers: phases.contains(OverlayPhases::CARVERS),
            features: phases.contains(OverlayPhases::FEATURES),
        }
    }
}

pub(crate) fn to_wit_biome(
    biome: &pumpkin_data::biome::Biome,
) -> wasmtime::Result<pumpkin::plugin::biomes::Biome> {
    let name = biome
        .registry_id
        .strip_prefix("minecraft:")
        .unwrap_or(biome.registry_id);
    let index = pumpkin_data::biome::Biome::ALL
        .binary_search_by_key(&name, |b| b.registry_id)
        .map_err(|_| wasmtime::Error::msg(format!("Unknown biome: {}", biome.registry_id)))?;

    // SAFETY: The WIT enum is generated with variants matching Biome::ALL in alphabetical order.
    Ok(unsafe { std::mem::transmute::<u8, pumpkin::plugin::biomes::Biome>(index as u8) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wit_particle_ids_match_internal_particle_ids() {
        let cases = [
            (
                pumpkin::plugin::particles::Particle::AngryVillager,
                pumpkin_data::particle::Particle::AngryVillager,
            ),
            (
                pumpkin::plugin::particles::Particle::HappyVillager,
                pumpkin_data::particle::Particle::HappyVillager,
            ),
            (
                pumpkin::plugin::particles::Particle::SulfurCubeGoo,
                pumpkin_data::particle::Particle::SulfurCubeGoo,
            ),
        ];

        for (wit, internal) in cases {
            assert_eq!(
                pumpkin_data::particle::Particle::from_id(wit as u16),
                Some(internal)
            );
        }
    }

    #[test]
    fn wit_sounds_match_internal_sounds() {
        let cases = [
            (
                pumpkin::plugin::sounds::Sound::EntityAllayAmbientWithItem,
                pumpkin_data::sound::Sound::EntityAllayAmbientWithItem,
            ),
            (
                pumpkin::plugin::sounds::Sound::EntityExperienceOrbPickup,
                pumpkin_data::sound::Sound::EntityExperienceOrbPickup,
            ),
            (
                pumpkin::plugin::sounds::Sound::MusicDisc11,
                pumpkin_data::sound::Sound::MusicDisc11,
            ),
            (
                pumpkin::plugin::sounds::Sound::BlockRedShrubPlace,
                pumpkin_data::sound::Sound::BlockRedShrubPlace,
            ),
        ];

        for (wit, internal) in cases {
            assert_eq!(from_wit_sound(wit).ok(), Some(internal));
        }
    }
}
