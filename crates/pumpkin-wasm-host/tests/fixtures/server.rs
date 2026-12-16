async fn test_server() -> wasmtime::Result<(
    tempfile::TempDir,
    std::sync::Arc<pumpkin_core::server::Server>,
)> {
    let world = tempfile::tempdir()?;
    let server = pumpkin_core::server::Server::new(
        pumpkin_config::BasicConfiguration {
            default_level_name: world.path().to_string_lossy().into_owned(),
            ..Default::default()
        },
        pumpkin_config::AdvancedConfiguration::default(),
        pumpkin_config::TelemetryConfig::default(),
        pumpkin_core::data::VanillaData::default(),
        Vec::new(),
    )
    .await
    .map_err(|e| wasmtime::Error::msg(format!("start test server: {e:?}")))?;
    Ok((world, server))
}
