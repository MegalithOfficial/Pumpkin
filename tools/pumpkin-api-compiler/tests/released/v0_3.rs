use pumpkin_plugin_api::{
    Context, GameRule, PersistentDataHolder, Plugin, PluginMetadata, Result, WorldBorder,
    host::{
        biomes::Biome,
        chunks,
        common::{BlockPos, NbtTag, NbtTree},
        datapack, logging, server_status, terrain, weather,
        world::WorldDifficulty,
        worlds,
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
        let id = worlds::unique_id(world);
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
        drop(worlds);
        let x = chunk.x();
        let z = chunk.z();
        drop(chunk);
        let size = border.target_diameter();
        logging::log(
            logging::Level::Info,
            &format!(
                "currentprobe limit={limit} vanilla={enabled} diameter={size} chunk={x},{z} world={dimension}/{}/{} rain={rain}",
                id.high, id.low
            ),
        );
        Ok(())
    }
}
register_plugin!(Probe);
