use pumpkin_plugin_api::{
    Context, GameRule, PersistentDataHolder, Plugin, PluginMetadata, Result, WorldBorder,
    host::{
        biomes::Biome,
        chunks,
        common::{BlockPos, NbtTag, NbtTree},
        datapack, entity_movement, entity_queries, entity_state,
        item_stack::ItemStack,
        logging, server_status,
        sounds::{Sound, SoundCategory},
        terrain,
        text::TextComponent,
        weather,
        world::BlockFlags,
        world::WorldDifficulty,
        world_block_entities, world_blocks, world_effects, world_generation, world_queries,
        world_spawns, worlds,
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
            name: "currentprobe".into(),
            version: "1.0.0".into(),
            authors: vec![],
            description: "Current contract probe".into(),
            dependencies: vec![],
            permissions: vec![],
        }
    }

    async fn on_load(&self, _context: Context) -> Result<()> {
        let limit = server_status::get_max_players();
        let enabled = datapack::is_enabled("vanilla");
        let worlds = worlds::loaded();
        let world = &worlds[0];
        let rule = GameRule::BlockDrops;
        let drops = world
            .get_game_rule_bool(rule)
            .ok_or("missing block drops rule")?;
        if world.set_game_rule_int(rule, 1)
            || !world.set_game_rule_bool(rule, !drops)
            || world.get_game_rule_bool(rule) != Some(!drops)
            || !world.set_game_rule_bool(rule, drops)
        {
            return Err("incorrect game rule validation".into());
        }
        let spawn = worlds::spawn_location(world);
        let mut changed = spawn;
        changed.yaw = 71.0;
        changed.pitch = -25.0;
        worlds::set_spawn_location(world, changed);
        let actual = worlds::spawn_location(world);
        worlds::set_spawn_location(world, spawn);
        let difficulty = worlds::difficulty(world);
        let target = if difficulty == WorldDifficulty::Hard {
            WorldDifficulty::Easy
        } else {
            WorldDifficulty::Hard
        };
        worlds::set_difficulty(world, target);
        let observed = worlds::difficulty(world);
        worlds::set_difficulty(world, difficulty);
        if observed != target || actual.yaw != changed.yaw || actual.pitch != changed.pitch {
            return Err("world settings did not round-trip".into());
        }
        let time = worlds::time_of_day(world);
        worlds::set_time_of_day(world, -1);
        let signed = worlds::time_of_day(world);
        worlds::set_time_of_day(world, time);
        if signed != -1 {
            return Err("signed world clock did not round-trip".into());
        }
        let world_id = worlds::unique_id(world);
        let rain = weather::rain_ticks(world);
        let dimension = worlds::dimension_key(world);
        let ns = "currentprobe";
        let key = "test";
        worlds::set_custom_data(
            world,
            ns,
            key,
            &NbtTree {
                root: 0,
                tags: vec![NbtTag::Int(42)],
            },
        )?;
        let invalid = NbtTree {
            root: 0,
            tags: vec![],
        };
        if worlds::set_custom_data(world, ns, key, &invalid).is_ok()
            || !worlds::has_custom_data(world, ns, key)
            || world.get_int(ns, key).await != Some(42)
        {
            return Err("invalid NBT replaced world data".into());
        }
        worlds::remove_custom_data(world, ns, key);
        if worlds::has_custom_data(world, ns, key) {
            return Err("world data was not removed".into());
        }
        let border = WorldBorder::of(&worlds[0]);
        let chunk = chunks::load(&worlds[0], -3, 1, true)
            .await
            .ok_or("missing chunk")?;
        let pos = BlockPos {
            x: -48,
            y: terrain::min_y(world) + 1,
            z: 16,
        };
        let state = terrain::block_state_at(world, pos).ok_or("missing block state")?;
        let outside = BlockPos {
            y: terrain::max_y_exclusive(world),
            ..pos
        };
        if terrain::block_state_id(world, pos) != Some(state.id)
            || terrain::block_state_at(world, outside).is_some()
            || terrain::block_state_id(world, outside).is_some()
            || terrain::set_biome(world, outside, Biome::Plains)
            || !terrain::set_biome(world, pos, Biome::Desert)
            || terrain::biome_id(world, pos) != Some(Biome::Desert as u8)
            || !terrain::set_biome(world, pos, Biome::Plains)
            || terrain::biome_id(world, pos) != Some(Biome::Plains as u8)
        {
            return Err("invalid terrain lookup or biome write".into());
        }
        let neighbor = BlockPos {
            x: pos.x + 1,
            ..pos
        };
        let before = terrain::block_light(world, neighbor).ok_or("missing light cell")?;
        if terrain::set_block_light(world, pos, 255).is_ok()
            || terrain::block_light(world, neighbor) != Some(before)
            || terrain::set_sky_light(world, pos, 16).is_ok()
            || terrain::sky_light(world, BlockPos { y: i32::MAX, ..pos }) != 15
            || terrain::block_light(world, BlockPos { y: i32::MIN, ..pos }).is_some()
        {
            return Err("invalid light position or level accepted".into());
        }
        let point = (-47.5, 200.0, 16.5);
        let message = TextComponent::text("world probe");
        world_effects::broadcast(world, &message, false);
        world_effects::broadcast(world, &message, true);
        world_effects::play_sound(
            world,
            Sound::AmbientCave,
            SoundCategory::Master,
            point,
            0.5,
            1.,
            Some(17),
        );
        drop(world_queries::shared_scoreboard(world));
        // A valid empty module reaches worker export validation before installation.
        let error = world_generation::add_overlay(
            world,
            0,
            b"\0asm\x01\0\0\0".to_vec(),
            Vec::new(),
            pumpkin_plugin_api::host::world::OverlayPhases::NOISE,
        )
        .await
        .unwrap_err();
        if !error.contains("exports no memory")
            || world_generation::remove_overlay(world, u32::MAX)
                .await
                .is_ok()
        {
            return Err(format!("incorrect overlay validation: {error}").into());
        }
        if world_block_entities::find(world, outside).is_some()
            || world_block_entities::read_nbt(world, outside).is_some()
            || world_blocks::set_state(world, pos, u16::MAX, BlockFlags::empty())
                .await
                .is_ok()
        {
            return Err("invalid block operation succeeded".into());
        }
        let stack = ItemStack::new("minecraft:stone", 2);
        let item = world_spawns::drop_item(world, point, &stack, false)
            .await
            .ok_or("item spawn rejected")?;
        let id = entity_state::id(&item);
        let drops = world_blocks::drops(world, outside, Some(&stack), Some(&item)).await;
        if !drops.is_empty()
            || stack.get_count().await != 2
            || world_queries::by_id(world, id)
                .is_none_or(|found| entity_state::get_uuid(&found) != entity_state::get_uuid(&item))
            || world_queries::by_uuid(world, entity_state::get_uuid(&item))
                .is_none_or(|found| entity_state::id(&found) != id)
            || !world_queries::entities(world)
                .iter()
                .any(|entity| entity_state::id(entity) == id)
        {
            return Err("borrowed stack or entity lost during query".into());
        }
        let hits = world_queries::trace_entities(world, (-47.5, 210., 16.5), (-47.5, 175., 16.5));
        if !hits.iter().any(|hit| entity_state::id(&hit.entity) == id) {
            return Err("missing owned ray hit".into());
        }
        item.set_int(ns, key, 23).await;
        let copied = entity_queries::item_stack_copy(&item).ok_or("missing dropped stack")?;
        if item.get_int(ns, key).await != Some(23)
            || entity_queries::as_mob(&item).is_some()
            || entity_queries::as_living(&item).is_some()
            || entity_queries::remaining_air(&item).is_some()
            || !entity_queries::set_pickup_delay(&item, 31)
            || entity_queries::pickup_delay(&item) != Some(31)
            || !entity_queries::set_item_stack(&item, &copied).await
            || copied.get_count().await != 2
            || entity_movement::mount(&item, &item).await
            || entity_movement::vehicle(&item).is_some()
            || entity_queries::nearby(&item, 1., 1., 1.)
                .iter()
                .any(|other| entity_state::id(other) == id)
        {
            return Err("entity queries or borrowed stack failed".into());
        }
        item.remove_custom_data(ns, key).await;
        entity_state::set_visual_fire(&item, true);
        if !entity_state::has_visual_fire(&item)
            || !entity_state::add_scoreboard_tag(&item, "probe")
            || !entity_state::has_scoreboard_tag(&item, "probe")
            || !entity_state::remove_scoreboard_tag(&item, "probe")
        {
            return Err("entity state did not persist".into());
        }
        entity_state::remove(&item);
        if entity_state::is_alive(&item) {
            return Err("removed entity still alive".into());
        }
        drop(worlds);
        let x = chunk.x();
        let z = chunk.z();
        drop(chunk);
        let size = border.target_diameter();
        logging::log(
            logging::Level::Info,
            &format!(
                "currentprobe limit={limit} vanilla={enabled} diameter={size} chunk={x},{z} world={dimension}/{}/{} rain={rain}",
                world_id.high, world_id.low
            ),
        );
        Ok(())
    }
}
register_plugin!(Probe);
