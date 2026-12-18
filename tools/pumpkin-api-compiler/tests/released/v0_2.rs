use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, host::logging, register_plugin};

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
        let border = worlds[0].get_world_border();
        let chunk = worlds[0].get_chunk_at_async(-3, 1).await;
        drop(worlds);
        let x = chunk.get_x();
        let z = chunk.get_z();
        drop(chunk);
        let size = border.get_size();
        logging::log(
            logging::Level::Info,
            &format!("releasedprobe limit={limit} vanilla={enabled} diameter={size} chunk={x},{z}"),
        );
        Ok(())
    }
}
register_plugin!(Probe);
