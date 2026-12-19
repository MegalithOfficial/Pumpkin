use crate::pumpkin::plugin::common::BlockPos as WitBlockPos;
use crate::{pumpkin::plugin::block_entity::BlockEntityType, state::PluginHostState};
use pumpkin_core::block::entities;
use std::sync::Arc;

impl From<pumpkin_util::math::position::BlockPos> for WitBlockPos {
    fn from(pos: pumpkin_util::math::position::BlockPos) -> Self {
        Self {
            x: pos.0.x,
            y: pos.0.y,
            z: pos.0.z,
        }
    }
}

macro_rules! block_entities {
    ($($module:ident::$kind:ident),+ $(,)?) => {
        impl BlockEntityType {
            pub fn from_host(
                state: &mut PluginHostState,
                entity: Arc<dyn entities::BlockEntity>,
            ) -> wasmtime::Result<Option<Self>> {
                let entity: Arc<dyn std::any::Any + Send + Sync> = entity;
                $(let entity = match entity.downcast::<entities::$module::$kind>() {
                    Ok(typed) => return Ok(Some(Self::$kind(state.add(typed)?))),
                    Err(entity) => entity,
                };)+
                drop(entity);
                Ok(None)
            }
        }
    };
}

block_entities! {
    command_block::CommandBlockEntity,
    sign::SignBlockEntity,
    hanging_sign::HangingSignBlockEntity,
    jukebox::JukeboxBlockEntity,
    chest::ChestBlockEntity,
    trapped_chest::TrappedChestBlockEntity,
    mob_spawner::MobSpawnerBlockEntity,
    map::MapBlockEntity,
    banner::BannerBlockEntity,
    barrel::BarrelBlockEntity,
    beacon::BeaconBlockEntity,
    bed::BedBlockEntity,
    beehive::BeehiveBlockEntity,
    bell::BellBlockEntity,
    blasting_furnace::BlastingFurnaceBlockEntity,
    brewing_stand::BrewingStandBlockEntity,
    brushable_block::BrushableBlockBlockEntity,
    calibrated_sculk_sensor::CalibratedSculkSensorBlockEntity,
    campfire::CampfireBlockEntity,
    chiseled_bookshelf::ChiseledBookshelfBlockEntity,
    comparator::ComparatorBlockEntity,
    conduit::ConduitBlockEntity,
    copper_golem_statue::CopperGolemStatueBlockEntity,
    crafter::CrafterBlockEntity,
    creaking_heart::CreakingHeartBlockEntity,
    daylight_detector::DaylightDetectorBlockEntity,
    decorated_pot::DecoratedPotBlockEntity,
    dispenser::DispenserBlockEntity,
    dropper::DropperBlockEntity,
    enchanting_table::EnchantingTableBlockEntity,
    end_gateway::EndGatewayBlockEntity,
    end_portal::EndPortalBlockEntity,
    ender_chest::EnderChestBlockEntity,
    furnace::FurnaceBlockEntity,
    hopper::HopperBlockEntity,
    jigsaw_block::JigsawBlockEntity,
    lectern::LecternBlockEntity,
    piston::PistonBlockEntity,
    potent_sulfur::PotentSulfurBlockEntity,
    sculk_catalyst::SculkCatalystBlockEntity,
    sculk_sensor::SculkSensorBlockEntity,
    sculk_shrieker::SculkShriekerBlockEntity,
    shelf::ShelfBlockEntity,
    shulker_box::ShulkerBoxBlockEntity,
    skull::SkullBlockEntity,
    smoker::SmokerBlockEntity,
    structure_block::StructureBlockBlockEntity,
    test_block::TestBlockBlockEntity,
    test_instance_block::TestInstanceBlockBlockEntity,
    trial_spawner::TrialSpawnerBlockEntity,
    vault::VaultBlockEntity,
}
