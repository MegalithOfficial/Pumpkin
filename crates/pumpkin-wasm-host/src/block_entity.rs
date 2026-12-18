use std::sync::Arc;
use std::sync::atomic::Ordering;
use wasmtime::component::Resource;

use crate::pumpkin::plugin::{
    block_entity::{
        BannerBlockEntity, BarrelBlockEntity, BeaconBlockEntity, BedBlockEntity,
        BeehiveBlockEntity, BellBlockEntity, BlastingFurnaceBlockEntity, BlockEntity,
        BrewingStandBlockEntity, BrushableBlockBlockEntity, CalibratedSculkSensorBlockEntity,
        CampfireBlockEntity, ChestBlockEntity, ChiseledBookshelfBlockEntity, ComparatorBlockEntity,
        ConduitBlockEntity, ContainerBlockEntity, CopperGolemStatueBlockEntity, CrafterBlockEntity,
        CreakingHeartBlockEntity, DaylightDetectorBlockEntity, DecoratedPotBlockEntity,
        DispenserBlockEntity, DropperBlockEntity, EnchantingTableBlockEntity,
        EndGatewayBlockEntity, EndPortalBlockEntity, EnderChestBlockEntity, FurnaceBlockEntity,
        HopperBlockEntity, HostBannerBlockEntity, HostBarrelBlockEntity, HostBeaconBlockEntity,
        HostBedBlockEntity, HostBeehiveBlockEntity, HostBellBlockEntity,
        HostBlastingFurnaceBlockEntity, HostBrewingStandBlockEntity, HostBrushableBlockBlockEntity,
        HostCalibratedSculkSensorBlockEntity, HostCampfireBlockEntity, HostChestBlockEntity,
        HostChiseledBookshelfBlockEntity, HostComparatorBlockEntity, HostConduitBlockEntity,
        HostCopperGolemStatueBlockEntity, HostCrafterBlockEntity, HostCreakingHeartBlockEntity,
        HostDaylightDetectorBlockEntity, HostDecoratedPotBlockEntity, HostDispenserBlockEntity,
        HostDropperBlockEntity, HostEnchantingTableBlockEntity, HostEndGatewayBlockEntity,
        HostEndPortalBlockEntity, HostEnderChestBlockEntity, HostFurnaceBlockEntity,
        HostHopperBlockEntity, HostJigsawBlockEntity, HostJukeboxBlockEntity,
        HostLecternBlockEntity, HostMapBlockEntity, HostMobSpawnerBlockEntity,
        HostPistonBlockEntity, HostPotentSulfurBlockEntity, HostSculkCatalystBlockEntity,
        HostSculkSensorBlockEntity, HostSculkShriekerBlockEntity, HostShelfBlockEntity,
        HostShulkerBoxBlockEntity, HostSkullBlockEntity, HostSmokerBlockEntity,
        HostStructureBlockBlockEntity, HostTestBlockBlockEntity, HostTestInstanceBlockBlockEntity,
        HostTrappedChestBlockEntity, HostTrialSpawnerBlockEntity, HostVaultBlockEntity,
        JigsawBlockEntity, JukeboxBlockEntity, LecternBlockEntity, MapBlockEntity,
        MobSpawnerBlockEntity, PistonBlockEntity, PotentSulfurBlockEntity,
        SculkCatalystBlockEntity, SculkSensorBlockEntity, SculkShriekerBlockEntity,
        ShelfBlockEntity, ShulkerBoxBlockEntity, SkullBlockEntity, SmokerBlockEntity,
        StructureBlockBlockEntity, TestBlockBlockEntity, TestInstanceBlockBlockEntity,
        TrappedChestBlockEntity, TrialSpawnerBlockEntity, VaultBlockEntity,
    },
    common::BlockPos as WitBlockPos,
};
use crate::state::PluginHostState;
use crate::state::{self, FromResource};
use pumpkin_core::block::entities::BlockEntity as InternalBlockEntity;
use pumpkin_core::block::entities::furnace_like_block_entity::CookingBlockEntityBase;

impl From<pumpkin_util::math::position::BlockPos> for WitBlockPos {
    fn from(pos: pumpkin_util::math::position::BlockPos) -> Self {
        Self {
            x: pos.0.x,
            y: pos.0.y,
            z: pos.0.z,
        }
    }
}

fn get_container_from_be(
    state: &mut PluginHostState,
    res: &Resource<impl FromResource<Internal = Arc<impl InternalBlockEntity>>>,
) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
    let entity = state.get(res)?.clone();
    let provider = entity.clone();
    entity.get_inventory().map_or_else(
        || Err(wasmtime::Error::msg("Block entity inventory not available")),
        |inventory| {
            state.add(state::ContainerBlockEntity {
                provider,
                inventory,
            })
        },
    )
}

impl HostJukeboxBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<JukeboxBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<JukeboxBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn is_playing(&mut self, res: Resource<JukeboxBlockEntity>) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.is_playing())
    }

    fn stop_playing(&mut self, res: Resource<JukeboxBlockEntity>) -> wasmtime::Result<()> {
        self.get(&res)?.stop_playing();
        Ok(())
    }

    fn start_playing(
        &mut self,
        res: Resource<JukeboxBlockEntity>,
        length_in_ticks: u64,
    ) -> wasmtime::Result<()> {
        self.get(&res)?.start_playing(length_in_ticks);
        Ok(())
    }

    fn drop(&mut self, rep: Resource<JukeboxBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostChestBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<ChestBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<ChestBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn viewer_count(&mut self, res: Resource<ChestBlockEntity>) -> wasmtime::Result<u32> {
        Ok(self.get(&res)?.get_viewer_count() as u32)
    }

    fn drop(&mut self, rep: Resource<ChestBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostMobSpawnerBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<MobSpawnerBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_spawn_count(&mut self, res: Resource<MobSpawnerBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.spawn_count)
    }

    fn get_spawn_range(&mut self, res: Resource<MobSpawnerBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.spawn_range)
    }

    fn get_delay(&mut self, res: Resource<MobSpawnerBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.delay.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<MobSpawnerBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostMapBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<MapBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_map_id(&mut self, res: Resource<MapBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.get_map_id())
    }

    fn set_map_id(&mut self, res: Resource<MapBlockEntity>, map_id: i32) -> wasmtime::Result<()> {
        self.get(&res)?.set_map_id(map_id);
        Ok(())
    }

    fn get_colors(&mut self, res: Resource<MapBlockEntity>) -> wasmtime::Result<Vec<u8>> {
        Ok(self.get(&res)?.get_colors())
    }

    fn set_colors(
        &mut self,
        res: Resource<MapBlockEntity>,
        colors: Vec<u8>,
    ) -> wasmtime::Result<()> {
        self.get(&res)?.set_colors(&colors);
        Ok(())
    }

    fn set_pixel(
        &mut self,
        res: Resource<MapBlockEntity>,
        x: u32,
        y: u32,
        color: u8,
    ) -> wasmtime::Result<()> {
        self.get(&res)?.set_pixel(x as usize, y as usize, color);
        Ok(())
    }

    fn get_pixel(&mut self, res: Resource<MapBlockEntity>, x: u32, y: u32) -> wasmtime::Result<u8> {
        Ok(self.get(&res)?.get_pixel(x as usize, y as usize))
    }

    fn update(&mut self, res: Resource<MapBlockEntity>) -> wasmtime::Result<()> {
        let server = self
            .server
            .as_ref()
            .ok_or_else(|| wasmtime::Error::msg("Server context not set"))?;
        self.get(&res)?.broadcast_map_data(server);
        Ok(())
    }

    fn stream_frame(
        &mut self,
        res: Resource<MapBlockEntity>,
        frame_data: Vec<u8>,
    ) -> wasmtime::Result<()> {
        let server_opt = self.server.as_deref();
        self.get(&res)?.stream_frame(&frame_data, server_opt);
        Ok(())
    }

    fn drop(&mut self, rep: Resource<MapBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostTrappedChestBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<TrappedChestBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<TrappedChestBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn viewer_count(&mut self, res: Resource<TrappedChestBlockEntity>) -> wasmtime::Result<u32> {
        Ok(self.get(&res)?.get_viewer_count() as u32)
    }

    fn drop(&mut self, rep: Resource<TrappedChestBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

macro_rules! impl_basic_block_entity {
    ($trait_name:ident, $resource_name:ident, $name_str:expr) => {
        impl $trait_name for PluginHostState {
            fn get_block_entity(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<Resource<BlockEntity>> {
                self.add(self.get(&res)?.clone() as _)
            }

            fn drop(&mut self, rep: Resource<$resource_name>) -> wasmtime::Result<()> {
                self.drop(rep)
            }
        }
    };
}

macro_rules! impl_container_basic_block_entity {
    ($trait_name:ident, $resource_name:ident, $name_str:expr) => {
        impl $trait_name for PluginHostState {
            fn get_block_entity(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<Resource<BlockEntity>> {
                self.add(self.get(&res)?.clone() as _)
            }

            fn get_container(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
                get_container_from_be(self, &res)
            }

            fn drop(&mut self, rep: Resource<$resource_name>) -> wasmtime::Result<()> {
                self.drop(rep)
            }
        }
    };
}

macro_rules! impl_cooking_host_block_entity {
    ($trait_name:ident, $resource_name:ident, $internal_type:ty, $name_str:expr) => {
        impl $trait_name for PluginHostState {
            fn get_block_entity(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<Resource<BlockEntity>> {
                self.add(self.get(&res)?.clone() as _)
            }

            fn get_container(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
                get_container_from_be(self, &res)
            }

            fn get_cooking_time_spent(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<u16> {
                Ok(self.get(&res)?.get_cooking_time_spent())
            }

            fn get_cooking_total_time(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<u16> {
                Ok(self.get(&res)?.get_cooking_total_time())
            }

            fn get_lit_time_remaining(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<u16> {
                Ok(self.get(&res)?.get_lit_time_remaining())
            }

            fn get_lit_total_time(
                &mut self,
                res: Resource<$resource_name>,
            ) -> wasmtime::Result<u16> {
                Ok(self.get(&res)?.get_lit_total_time())
            }

            fn is_burning(&mut self, res: Resource<$resource_name>) -> wasmtime::Result<bool> {
                Ok(self.get(&res)?.is_burning())
            }

            fn drop(&mut self, rep: Resource<$resource_name>) -> wasmtime::Result<()> {
                self.drop(rep)
            }
        }
    };
}

impl_cooking_host_block_entity!(
    HostBlastingFurnaceBlockEntity,
    BlastingFurnaceBlockEntity,
    InternalBlastingFurnaceBlockEntity,
    "blasting furnace block entity"
);
impl_cooking_host_block_entity!(
    HostFurnaceBlockEntity,
    FurnaceBlockEntity,
    InternalFurnaceBlockEntity,
    "furnace block entity"
);
impl_cooking_host_block_entity!(
    HostSmokerBlockEntity,
    SmokerBlockEntity,
    InternalSmokerBlockEntity,
    "smoker block entity"
);

impl HostBannerBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BannerBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_custom_name(
        &mut self,
        res: Resource<BannerBlockEntity>,
    ) -> wasmtime::Result<Option<String>> {
        Ok(self
            .get(&res)?
            .custom_name
            .try_lock()
            .ok()
            .and_then(|g| g.clone()))
    }

    fn drop(&mut self, rep: Resource<BannerBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostBarrelBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BarrelBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<BarrelBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn viewer_count(&mut self, _res: Resource<BarrelBlockEntity>) -> wasmtime::Result<u32> {
        Ok(0)
    }

    fn drop(&mut self, rep: Resource<BarrelBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostBeaconBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BeaconBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<BeaconBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_primary_effect(&mut self, res: Resource<BeaconBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.primary_effect.load(Ordering::Relaxed))
    }

    fn get_secondary_effect(&mut self, res: Resource<BeaconBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.secondary_effect.load(Ordering::Relaxed))
    }

    fn get_levels(&mut self, res: Resource<BeaconBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.levels.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<BeaconBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostBeehiveBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BeehiveBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_bee_count(&mut self, res: Resource<BeehiveBlockEntity>) -> wasmtime::Result<u32> {
        Ok(self
            .get(&res)?
            .bees
            .try_lock()
            .ok()
            .and_then(|g| g.as_ref().map(|v| v.len() as u32))
            .unwrap_or(0))
    }

    fn drop(&mut self, rep: Resource<BeehiveBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostBellBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BellBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn is_ringing(&mut self, res: Resource<BellBlockEntity>) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.ringing.load())
    }

    fn get_ring_ticks(&mut self, res: Resource<BellBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.ring_ticks.load())
    }

    fn drop(&mut self, rep: Resource<BellBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostBrewingStandBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<BrewingStandBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<BrewingStandBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_brew_time(&mut self, res: Resource<BrewingStandBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.brew_time.load(Ordering::Relaxed))
    }

    fn get_fuel(&mut self, res: Resource<BrewingStandBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.fuel.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<BrewingStandBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostChiseledBookshelfBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<ChiseledBookshelfBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<ChiseledBookshelfBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_last_interacted_slot(
        &mut self,
        res: Resource<ChiseledBookshelfBlockEntity>,
    ) -> wasmtime::Result<i8> {
        Ok(self.get(&res)?.last_interacted_slot.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<ChiseledBookshelfBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostComparatorBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<ComparatorBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_output_signal(&mut self, res: Resource<ComparatorBlockEntity>) -> wasmtime::Result<u8> {
        Ok(self.get(&res)?.output_signal.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<ComparatorBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostCrafterBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<CrafterBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<CrafterBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_crafting_ticks_remaining(
        &mut self,
        res: Resource<CrafterBlockEntity>,
    ) -> wasmtime::Result<i32> {
        Ok(self
            .get(&res)?
            .crafting_ticks_remaining
            .load(Ordering::Relaxed))
    }

    fn is_triggered(&mut self, res: Resource<CrafterBlockEntity>) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.triggered.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<CrafterBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostCreakingHeartBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<CreakingHeartBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_creaking_uuid(
        &mut self,
        res: Resource<CreakingHeartBlockEntity>,
    ) -> wasmtime::Result<Option<String>> {
        Ok(self.get(&res)?.creaking_uuid().map(|u| u.to_string()))
    }

    fn drop(&mut self, rep: Resource<CreakingHeartBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostEndGatewayBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<EndGatewayBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_age(&mut self, res: Resource<EndGatewayBlockEntity>) -> wasmtime::Result<i64> {
        Ok(self.get(&res)?.age.try_lock().ok().map_or(0, |g| *g))
    }

    fn is_exact_teleport(
        &mut self,
        res: Resource<EndGatewayBlockEntity>,
    ) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.exact_teleport.try_lock().is_ok_and(|g| *g))
    }

    fn drop(&mut self, rep: Resource<EndGatewayBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostEnderChestBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<EnderChestBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn viewer_count(&mut self, _res: Resource<EnderChestBlockEntity>) -> wasmtime::Result<u32> {
        Ok(0)
    }

    fn drop(&mut self, rep: Resource<EnderChestBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostShulkerBoxBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<ShulkerBoxBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<ShulkerBoxBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn viewer_count(&mut self, _res: Resource<ShulkerBoxBlockEntity>) -> wasmtime::Result<u32> {
        Ok(0)
    }

    fn drop(&mut self, rep: Resource<ShulkerBoxBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostHopperBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<HopperBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<HopperBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_cooldown(&mut self, res: Resource<HopperBlockEntity>) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.cooldown_time.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<HopperBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostJigsawBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<JigsawBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_name(&mut self, res: Resource<JigsawBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .name
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_target(&mut self, res: Resource<JigsawBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .target
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_pool(&mut self, res: Resource<JigsawBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .pool
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_final_state(&mut self, res: Resource<JigsawBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .final_state
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_selection_priority(
        &mut self,
        res: Resource<JigsawBlockEntity>,
    ) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.selection_priority.load(Ordering::Relaxed))
    }

    fn get_placement_priority(
        &mut self,
        res: Resource<JigsawBlockEntity>,
    ) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.placement_priority.load(Ordering::Relaxed))
    }

    fn drop(&mut self, rep: Resource<JigsawBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostLecternBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<LecternBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_container(
        &mut self,
        res: Resource<LecternBlockEntity>,
    ) -> wasmtime::Result<Resource<ContainerBlockEntity>> {
        get_container_from_be(self, &res)
    }

    fn get_page(&mut self, res: Resource<LecternBlockEntity>) -> wasmtime::Result<u32> {
        Ok(self.get(&res)?.page.load(Ordering::Relaxed) as u32)
    }

    fn drop(&mut self, rep: Resource<LecternBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostPistonBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<PistonBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_progress(&mut self, res: Resource<PistonBlockEntity>) -> wasmtime::Result<f32> {
        Ok(self.get(&res)?.current_progress.load())
    }

    fn is_extending(&mut self, res: Resource<PistonBlockEntity>) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.extending)
    }

    fn is_source(&mut self, res: Resource<PistonBlockEntity>) -> wasmtime::Result<bool> {
        Ok(self.get(&res)?.source)
    }

    fn drop(&mut self, rep: Resource<PistonBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostSculkShriekerBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<SculkShriekerBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_warning_level(
        &mut self,
        res: Resource<SculkShriekerBlockEntity>,
    ) -> wasmtime::Result<i32> {
        Ok(self.get(&res)?.warning_level.try_lock().map_or(0, |g| *g))
    }

    fn drop(&mut self, rep: Resource<SculkShriekerBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostSkullBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<SkullBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_note_block_sound(
        &mut self,
        res: Resource<SkullBlockEntity>,
    ) -> wasmtime::Result<Option<String>> {
        Ok(self
            .get(&res)?
            .note_block_sound
            .try_lock()
            .ok()
            .and_then(|g| g.clone()))
    }

    fn drop(&mut self, rep: Resource<SkullBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl HostStructureBlockBlockEntity for PluginHostState {
    fn get_block_entity(
        &mut self,
        res: Resource<StructureBlockBlockEntity>,
    ) -> wasmtime::Result<Resource<BlockEntity>> {
        self.add(self.get(&res)?.clone() as _)
    }

    fn get_name(&mut self, res: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .name
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_author(&mut self, res: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .author
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_mode(&mut self, res: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<String> {
        Ok(self
            .get(&res)?
            .mode
            .try_lock()
            .ok()
            .map_or_else(String::new, |g| g.clone()))
    }

    fn get_integrity(&mut self, res: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<f32> {
        Ok(self.get(&res)?.integrity.try_lock().map_or(1.0, |g| *g))
    }

    fn get_seed(&mut self, res: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<i64> {
        Ok(self.get(&res)?.seed.try_lock().map_or(0, |g| *g))
    }

    fn drop(&mut self, rep: Resource<StructureBlockBlockEntity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl_basic_block_entity!(HostBedBlockEntity, BedBlockEntity, "bed block entity");
impl_basic_block_entity!(
    HostBrushableBlockBlockEntity,
    BrushableBlockBlockEntity,
    "brushable block block entity"
);
impl_basic_block_entity!(
    HostCalibratedSculkSensorBlockEntity,
    CalibratedSculkSensorBlockEntity,
    "calibrated sculk sensor block entity"
);
impl_container_basic_block_entity!(
    HostCampfireBlockEntity,
    CampfireBlockEntity,
    "campfire block entity"
);
impl_basic_block_entity!(
    HostConduitBlockEntity,
    ConduitBlockEntity,
    "conduit block entity"
);
impl_basic_block_entity!(
    HostCopperGolemStatueBlockEntity,
    CopperGolemStatueBlockEntity,
    "copper golem statue block entity"
);
impl_basic_block_entity!(
    HostDaylightDetectorBlockEntity,
    DaylightDetectorBlockEntity,
    "daylight detector block entity"
);
impl_basic_block_entity!(
    HostDecoratedPotBlockEntity,
    DecoratedPotBlockEntity,
    "decorated pot block entity"
);
impl_container_basic_block_entity!(
    HostDispenserBlockEntity,
    DispenserBlockEntity,
    "dispenser block entity"
);
impl_container_basic_block_entity!(
    HostDropperBlockEntity,
    DropperBlockEntity,
    "dropper block entity"
);
impl_basic_block_entity!(
    HostEnchantingTableBlockEntity,
    EnchantingTableBlockEntity,
    "enchanting table block entity"
);
impl_basic_block_entity!(
    HostEndPortalBlockEntity,
    EndPortalBlockEntity,
    "end portal block entity"
);
impl_basic_block_entity!(
    HostPotentSulfurBlockEntity,
    PotentSulfurBlockEntity,
    "potent sulfur block entity"
);
impl_basic_block_entity!(
    HostSculkCatalystBlockEntity,
    SculkCatalystBlockEntity,
    "sculk catalyst block entity"
);
impl_basic_block_entity!(
    HostSculkSensorBlockEntity,
    SculkSensorBlockEntity,
    "sculk sensor block entity"
);
impl_container_basic_block_entity!(HostShelfBlockEntity, ShelfBlockEntity, "shelf block entity");
impl_basic_block_entity!(
    HostTestBlockBlockEntity,
    TestBlockBlockEntity,
    "test block block entity"
);
impl_basic_block_entity!(
    HostTestInstanceBlockBlockEntity,
    TestInstanceBlockBlockEntity,
    "test instance block block entity"
);
impl_basic_block_entity!(
    HostTrialSpawnerBlockEntity,
    TrialSpawnerBlockEntity,
    "trial spawner block entity"
);
impl_basic_block_entity!(HostVaultBlockEntity, VaultBlockEntity, "vault block entity");
