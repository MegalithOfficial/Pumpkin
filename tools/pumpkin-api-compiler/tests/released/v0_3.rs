use pumpkin_plugin_api::{
    Context, GameRule, PersistentDataHolder, Plugin, PluginMetadata, Result, WorldBorder,
    host::{
        attributes::Attribute,
        biomes::Biome,
        common::{BlockPos, NbtTag, NbtTree},
        datapack,
        entity_types::EntityType,
        item_stack::ItemStack,
        logging, server_status,
        sounds::{Sound, SoundCategory},
        status_effect::{StatusEffectInstance, StatusEffectType},
        text::TextComponent,
        world::{BlockFlags, EquipmentSlot, OverlayPhases, WorldDifficulty},
        worlds,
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
        for player in worlds[0].players() {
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
        let spawn = world.spawn_location();
        let mut changed = spawn;
        changed.yaw = 71.0;
        changed.pitch = -25.0;
        world.set_spawn_location(changed);
        let actual = world.spawn_location();
        world.set_spawn_location(spawn);
        let difficulty = world.difficulty();
        let target = if difficulty == WorldDifficulty::Hard {
            WorldDifficulty::Easy
        } else {
            WorldDifficulty::Hard
        };
        world.set_difficulty(target);
        let observed = world.difficulty();
        world.set_difficulty(difficulty);
        if observed != target || actual.yaw != changed.yaw || actual.pitch != changed.pitch {
            return Err("world settings did not round-trip".into());
        }
        // Ticks can run between two guest imports, including during plugin startup.
        let clock = GameRule::AdvanceTime;
        let advancing = world
            .get_game_rule_bool(clock)
            .ok_or("missing clock rule")?;
        world.set_game_rule_bool(clock, false);
        let time = world.time_of_day();
        world.set_time_of_day(-1);
        let signed = world.time_of_day();
        world.set_time_of_day(time);
        world.set_game_rule_bool(clock, advancing);
        if signed != -1 {
            return Err("signed world clock did not round-trip".into());
        }
        let world_id = world.unique_id();
        let rain = world.rain_ticks();
        let dimension = world.dimension_key();
        let ns = "currentprobe";
        let key = "test";
        world.set_custom_data(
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
        if world.set_custom_data(ns, key, &invalid).is_ok()
            || !world.has_custom_data(ns, key)
            || world.get_int(ns, key).await != Some(42)
        {
            return Err("invalid NBT replaced world data".into());
        }
        world.remove_custom_data(ns, key);
        if world.has_custom_data(ns, key) {
            return Err("world data was not removed".into());
        }
        let border = WorldBorder::of(&worlds[0]);
        let chunk = worlds[0]
            .load_chunk(-3, 1, true)
            .await
            .ok_or("missing chunk")?;
        // A chunk handle does not keep the chunk loaded across later awaits.
        let x = chunk.x();
        let z = chunk.z();
        drop(chunk);
        let pos = BlockPos {
            x: -48,
            y: world.min_y() + 1,
            z: 16,
        };
        let state = world.block_state_at(pos).ok_or("missing block state")?;
        let outside = BlockPos {
            y: world.max_y_exclusive(),
            ..pos
        };
        if world.block_state_id(pos) != Some(state.id)
            || world.block_state_at(outside).is_some()
            || world.block_state_id(outside).is_some()
            || world.set_biome(outside, Biome::Plains)
            || !world.set_biome(pos, Biome::Desert)
            || world.biome_id(pos) != Some(Biome::Desert as u8)
            || !world.set_biome(pos, Biome::Plains)
            || world.biome_id(pos) != Some(Biome::Plains as u8)
        {
            return Err("invalid terrain lookup or biome write".into());
        }
        let neighbor = BlockPos {
            x: pos.x + 1,
            ..pos
        };
        let before = world.block_light(neighbor).ok_or("missing light cell")?;
        if world.set_block_light(pos, 255).is_ok()
            || world.block_light(neighbor) != Some(before)
            || world.set_sky_light(pos, 16).is_ok()
            || world.sky_light(BlockPos { y: i32::MAX, ..pos }) != 15
            || world.block_light(BlockPos { y: i32::MIN, ..pos }).is_some()
        {
            return Err("invalid light position or level accepted".into());
        }
        let point = (-47.5, 200.0, 16.5);
        let message = TextComponent::text("world probe");
        world.broadcast(&message, false);
        world.broadcast(&message, true);
        world.play_sound(
            Sound::AmbientCave,
            SoundCategory::Master,
            point,
            0.5,
            1.,
            Some(17),
        );
        drop(world.shared_scoreboard());
        // A valid empty module reaches worker export validation before installation.
        let error = world
            .add_generation_overlay(
                0,
                b"\0asm\x01\0\0\0".to_vec(),
                Vec::new(),
                OverlayPhases::NOISE,
            )
            .await
            .unwrap_err();
        if !error.contains("exports no memory")
            || world.remove_generation_overlay(u32::MAX).await.is_ok()
        {
            return Err(format!("incorrect overlay validation: {error}").into());
        }
        if world.find_block_entity(outside).is_some()
            || world.read_block_entity_nbt(outside).is_some()
            || world
                .set_block_state(pos, u16::MAX, BlockFlags::empty())
                .await
                .is_ok()
        {
            return Err("invalid block operation succeeded".into());
        }
        let stack = ItemStack::new("minecraft:stone", 2);
        let item = world
            .drop_item(point, &stack, false)
            .await
            .ok_or("item spawn rejected")?;
        let id = item.id();
        let drops = world.block_drops(outside, Some(&stack), Some(&item)).await;
        if !drops.is_empty()
            || stack.get_count().await != 2
            || world
                .entity_by_id(id)
                .is_none_or(|found| found.get_uuid() != item.get_uuid())
            || world
                .entity_by_uuid(item.get_uuid())
                .is_none_or(|found| found.id() != id)
            || !world.entities().iter().any(|entity| entity.id() == id)
        {
            return Err("borrowed stack or entity lost during query".into());
        }
        let hits = world.trace_entities((-47.5, 210., 16.5), (-47.5, 175., 16.5));
        if !hits.iter().any(|hit| hit.entity.id() == id) {
            return Err("missing owned ray hit".into());
        }
        item.set_int(ns, key, 23).await;
        let copied = item.item_stack_copy().ok_or("missing dropped stack")?;
        if item.get_int(ns, key).await != Some(23)
            || item.as_mob().is_some()
            || item.as_living().is_some()
            || item.remaining_air().is_some()
            || !item.set_pickup_delay(31)
            || item.pickup_delay() != Some(31)
            || !item.set_item_stack(&copied).await
            || copied.get_count().await != 2
            || item.mount(&item).await
            || item.vehicle().is_some()
            || item.nearby(1., 1., 1.).iter().any(|other| other.id() == id)
        {
            return Err("entity queries or borrowed stack failed".into());
        }
        item.remove_custom_data(ns, key);
        item.set_visual_fire(true);
        if !item.has_visual_fire()
            || !item.add_scoreboard_tag("probe")
            || !item.has_scoreboard_tag("probe")
            || !item.remove_scoreboard_tag("probe")
        {
            return Err("entity state did not persist".into());
        }
        item.remove();
        if item.is_alive() {
            return Err("removed entity still alive".into());
        }
        let pig = world
            .spawn_entity(EntityType::Pig, (-46.5, 200., 16.5))
            .await
            .ok_or("missing pig")?;
        let animal = pig.as_living().ok_or("missing living view")?;
        let max = animal.max_health();
        animal.set_health(max + 1.);
        animal
            .set_equipment(EquipmentSlot::MainHand, Some(&stack))
            .await;
        if animal.health() != max
            || animal.as_mob().is_none()
            || stack.get_count().await != 2
            || animal
                .equipment(EquipmentSlot::MainHand)
                .ok_or("missing equipment")?
                .get_count()
                .await
                != 2
        {
            return Err("living health or equipment failed".into());
        }
        animal.set_equipment(EquipmentSlot::MainHand, None).await;
        if animal.equipment(EquipmentSlot::MainHand).is_some() {
            return Err("slot not cleared".into());
        }
        let speed = StatusEffectInstance {
            effect_type: StatusEffectType::Speed,
            duration: u32::MAX,
            amplifier: 0,
            ambient: false,
            show_particles: false,
            show_icon: false,
        };
        if !animal.add_effect(speed).await
            || animal
                .effect(StatusEffectType::Speed)
                .ok_or("missing effect")?
                .duration
                != u32::MAX
        {
            return Err("infinite effect did not round-trip".into());
        }
        animal.clear_effects().await;
        animal.set_attribute_base(Attribute::MaxHealth, 40.);
        animal.reset_attribute(Attribute::MaxHealth);
        if animal.max_health() != max || animal.has_effect(StatusEffectType::Speed) {
            return Err("attribute or effect reset failed".into());
        }
        let mob = animal.as_mob().ok_or("missing mob view")?;
        mob.set_ai_disabled(true);
        struct InactiveGoal;
        impl pumpkin_plugin_api::ai::AiGoal for InactiveGoal {}
        let goal = pumpkin_plugin_api::ai::register_ai_goal(InactiveGoal);
        mob.add_custom_ai_goal(1, goal);
        mob.clear_ai_goals().await;
        let other = world
            .spawn_entity(EntityType::Pig, (-43.5, 200., 16.5))
            .await
            .ok_or("missing target")?;
        mob.set_target(Some(&other));
        let target = mob.target().ok_or("target was not set")?;
        mob.set_target(None);
        if mob.target().is_some() || target.id() != other.id() {
            return Err("borrowed target lost or not cleared".into());
        }
        other.remove();
        mob.navigate_to((-41.5, 200., 16.5), 1.);
        if !mob.is_navigating() {
            return Err("navigation did not start".into());
        }
        mob.stop_navigation();
        let base = mob.as_entity();
        if mob.is_navigating() || !mob.is_ai_disabled() || base.id() != pig.id() {
            return Err("mob state not shared".into());
        }
        pig.remove();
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
