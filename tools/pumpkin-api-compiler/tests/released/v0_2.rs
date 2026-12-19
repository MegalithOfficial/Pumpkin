use pumpkin_plugin_api::{
    Context, GameRule, Plugin, PluginMetadata, Result,
    host::{
        common::{BlockPos, NbtTag, NbtTree},
        item_stack::ItemStack,
        logging,
        sounds::{Sound, SoundCategory},
        world::BlockFlags,
        world::HeightmapType,
    },
    register_plugin,
};

struct Probe;
impl Plugin for Probe {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: "releasedprobe".into(),
            version: "1.0.0".into(),
            authors: vec![],
            description: "Released contract probe".into(),
            dependencies: vec![],
            permissions: vec![],
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        let server = context.get_server();
        let limit = server.get_max_players();
        let enabled = server.get_datapack_manager().is_enabled("vanilla");
        let worlds = server.get_all_worlds();
        let world = &worlds[0];
        if world.get_id() != world.get_name() {
            return Err("world ID no longer aliases the storage name".into());
        }
        let ns = "releasedprobe";
        let key = "test";
        world.set_custom_data(
            ns,
            key,
            &NbtTree {
                root: 0,
                tags: vec![NbtTag::Int(42)],
            },
        );
        if !world.has_custom_data(ns, key)
            || !world.get_custom_data(ns, key).is_some_and(|data| {
                matches!(data.tags.get(data.root as usize), Some(NbtTag::Int(42)))
            })
        {
            return Err("legacy NBT did not round-trip".into());
        }
        world.remove_custom_data(ns, key);
        let rule = GameRule::BlockDrops;
        let drops = world
            .get_game_rule_bool(rule)
            .ok_or("missing block drops rule")?;
        world.set_game_rule_bool(rule, !drops);
        if world.get_game_rule_bool(rule) != Some(!drops) {
            return Err("legacy rule setter failed".into());
        }
        world.set_game_rule_bool(rule, drops);
        let time = world.get_time_of_day();
        world.set_time_of_day(u64::MAX);
        let restored_bits = world.get_time_of_day();
        world.set_time_of_day(time);
        if restored_bits != u64::MAX {
            return Err("legacy clock lost its high bit".into());
        }
        let world_id = world.get_uuid();
        let rain = world.get_weather_duration();
        let dimension = world.get_dimension();
        let border = worlds[0].get_world_border();
        let chunk = worlds[0].get_chunk_at_async(-3, 1).await;
        if !worlds[0].is_chunk_loaded(-3, 1) {
            return Err("legacy lookup missed the loaded chunk".into());
        }
        let loaded = worlds[0]
            .load_chunk(-3, 1, false)
            .await
            .ok_or("legacy load failed")?;
        if loaded.get_x() != chunk.get_x() || loaded.get_z() != chunk.get_z() {
            return Err("legacy chunk handles disagree".into());
        }
        let pos = BlockPos {
            x: -48,
            y: world.get_max_y(),
            z: 16,
        };
        let state = world.get_block_state(pos);
        if !state.is_air
            || state.id != world.get_block_state_id(pos)
            || state.block_id != world.get_block_id(pos)
            || world.get_block(pos).id != state.block_id
        {
            return Err("legacy missing cell was not air".into());
        }
        if world.get_motion_blocking_height(-48, 16)
            != world.get_heightmap_height(HeightmapType::MotionBlocking, -48, 16)
            || world.get_block_light(pos) != 0
        {
            return Err("legacy terrain adapters disagree".into());
        }
        let point = (-47.5, 200., 16.5);
        world.play_sound_with_seed(
            Sound::AmbientCave,
            SoundCategory::Master,
            point,
            0.5,
            1.,
            17,
        );
        let item = world
            .drop_item(point, ItemStack::new("minecraft:stone", 2))
            .await;
        let id = item.get_id();
        let found = world
            .get_entity_by_id(id as i32)
            .ok_or("missing legacy drop")?;
        let drops = world
            .get_block_drops(pos, Some(ItemStack::new("minecraft:stone", 1)), Some(found))
            .await;
        if !drops.is_empty()
            || item.get_id() != id
            || world
                .set_block_by_name(pos, "pumpkin:missing".into(), BlockFlags::empty())
                .await
        {
            return Err("legacy block or item transfer failed".into());
        }
        if item.is_living()
            || item.is_mob()
            || item.get_remaining_air() != 0
            || item.get_item_stack().is_none()
            || !item.set_pickup_delay(42)
            || item.get_pickup_delay() != Some(42)
        {
            return Err("legacy dropped item query failed".into());
        }
        item.set_on_fire(true);
        if !item.has_visual_fire() || item.is_dead() {
            return Err("legacy entity state failed".into());
        }
        item.set_visual_fire(false);
        item.remove();
        if item.has_visual_fire() || !item.is_dead() {
            return Err("legacy entity removal failed".into());
        }
        drop(loaded);
        drop(worlds);
        let x = chunk.get_x();
        let z = chunk.get_z();
        drop(chunk);
        let size = border.get_size();
        logging::log(
            logging::Level::Info,
            &format!(
                "releasedprobe limit={limit} vanilla={enabled} diameter={size} chunk={x},{z} world={dimension}/{}/{} rain={rain}",
                world_id.high, world_id.low
            ),
        );
        Ok(())
    }
}
register_plugin!(Probe);
