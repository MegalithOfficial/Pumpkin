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
    scheduler::schedule_delayed_task,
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
        pumpkin_plugin_api::gametest::register_function("probe", |test| async move {
            let origin = BlockPos { x: 0, y: 0, z: 0 };
            let state = test.state_at(origin).await;
            if test.tick() >= test.tick_limit() || test.set_state(origin, state).await.is_err() {
                test.fail_at(origin, "test structure unavailable");
            }
            logging::log(logging::Level::Info, "plugin test invoked");
        })?;
        let limit = server_status::get_max_players();
        let enabled = datapack::is_enabled("vanilla");
        let worlds = worlds::loaded();
        for player in worlds::players(&worlds[0]) {
            player.send_system_message(&TextComponent::text("current"), false);
        }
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
        // Ticks can run between two guest imports, including during plugin startup.
        let clock = GameRule::AdvanceTime;
        let advancing = world
            .get_game_rule_bool(clock)
            .ok_or("missing clock rule")?;
        world.set_game_rule_bool(clock, false);
        let time = worlds::time_of_day(world);
        worlds::set_time_of_day(world, -1);
        let signed = worlds::time_of_day(world);
        worlds::set_time_of_day(world, time);
        world.set_game_rule_bool(clock, advancing);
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
        // A chunk handle does not keep the chunk loaded across later awaits.
        let x = chunk.x();
        let z = chunk.z();
        drop(chunk);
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
        use pumpkin_plugin_api::host::{entity_types::EntityType, living, world::EquipmentSlot};
        let pig = world_spawns::spawn(world, EntityType::Pig, (-46.5, 200., 16.5))
            .await
            .ok_or("missing pig")?;
        let animal = entity_queries::as_living(&pig).ok_or("missing living view")?;
        let max = living::max_health(&animal);
        living::set_health(&animal, max + 1.);
        living::set_equipment(&animal, EquipmentSlot::MainHand, Some(&stack)).await;
        if living::health(&animal) != max
            || living::as_mob(&animal).is_none()
            || stack.get_count().await != 2
            || living::equipment(&animal, EquipmentSlot::MainHand)
                .ok_or("missing equipment")?
                .get_count()
                .await
                != 2
        {
            return Err("living health or equipment failed".into());
        }
        living::set_equipment(&animal, EquipmentSlot::MainHand, None).await;
        if living::equipment(&animal, EquipmentSlot::MainHand).is_some() {
            return Err("slot not cleared".into());
        }
        use pumpkin_plugin_api::host::status_effect::{StatusEffectInstance, StatusEffectType};
        let speed = StatusEffectInstance {
            effect_type: StatusEffectType::Speed,
            duration: u32::MAX,
            amplifier: 0,
            ambient: false,
            show_particles: false,
            show_icon: false,
        };
        use pumpkin_plugin_api::host::attributes::Attribute;
        if !living::add_effect(&animal, speed).await
            || living::effect(&animal, StatusEffectType::Speed)
                .ok_or("missing effect")?
                .duration
                != u32::MAX
        {
            return Err("infinite effect did not round-trip".into());
        }
        living::clear_effects(&animal).await;
        living::set_attribute_base(&animal, Attribute::MaxHealth, 40.);
        living::reset_attribute(&animal, Attribute::MaxHealth);
        if living::max_health(&animal) != max
            || living::has_effect(&animal, StatusEffectType::Speed)
        {
            return Err("attribute or effect reset failed".into());
        }
        use pumpkin_plugin_api::host::mob_control;
        let mob = living::as_mob(&animal).ok_or("missing mob view")?;
        mob_control::set_ai_disabled(&mob, true);
        struct InactiveGoal;
        impl pumpkin_plugin_api::ai::AiGoal for InactiveGoal {}
        let goal = pumpkin_plugin_api::ai::register_ai_goal(InactiveGoal);
        mob_control::add_custom_ai_goal(&mob, 1, goal);
        mob_control::clear_ai_goals(&mob).await;
        let other = world_spawns::spawn(world, EntityType::Pig, (-43.5, 200., 16.5))
            .await
            .ok_or("missing target")?;
        mob_control::set_target(&mob, Some(&other));
        let target = mob_control::target(&mob).ok_or("target was not set")?;
        mob_control::set_target(&mob, None);
        if mob_control::target(&mob).is_some()
            || entity_state::id(&target) != entity_state::id(&other)
        {
            return Err("borrowed target lost or not cleared".into());
        }
        entity_state::remove(&other);
        mob_control::navigate_to(&mob, (-41.5, 200., 16.5), 1.);
        if !mob_control::is_navigating(&mob) {
            return Err("navigation did not start".into());
        }
        mob_control::stop_navigation(&mob);
        let base = mob_control::as_entity(&mob);
        if mob_control::is_navigating(&mob)
            || !mob_control::is_ai_disabled(&mob)
            || entity_state::id(&base) != entity_state::id(&pig)
        {
            return Err("mob state not shared".into());
        }
        entity_state::remove(&pig);
        drop(worlds);
        let size = border.target_diameter();
        logging::log(
            logging::Level::Info,
            &format!(
                "currentprobe limit={limit} vanilla={enabled} diameter={size} chunk={x},{z} world={dimension}/{}/{} rain={rain}",
                world_id.high, world_id.low
            ),
        );
        schedule_delayed_task(1, || async move {
            let limit = server_status::get_max_players();
            logging::log(
                logging::Level::Info,
                &format!("currentprobe task limit={limit}"),
            );
        });
        Ok(())
    }
}
register_plugin!(Probe);
