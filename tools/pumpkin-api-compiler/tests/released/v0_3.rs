use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, WorldBorder,
    host::{chunks, datapack, logging, server_status, weather, worlds},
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
        let border = WorldBorder::of(&worlds[0]);
        let chunk = chunks::load(&worlds[0], -3, 1, true)
            .await
            .ok_or("missing chunk")?;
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
