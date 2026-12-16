use crate::{HostContext, HostResult};
use pumpkin_core::data::datapack::dynamic_registry_manager::RegisterEntryError;
use pumpkin_macros::api;
use pumpkin_nbt::{Nbt, compound::NbtCompound};
use pumpkin_util::identifier::Identifier;

pub const API_SINCE: &str = "0.2.1";
const REGISTRY: &str = "minecraft:worldgen/biome";

/// Climate and client visuals for a custom biome. Colors use the low 24 bits
/// in RGB order (`0xRRGGBB`). Unset colors leave the corresponding override out.
#[api]
pub struct BiomeConfig {
    /// Namespaced identifier such as `myplugin:crimson_highlands`.
    pub id: String,
    /// Allows rain or snow, depending on the local temperature.
    pub has_precipitation: bool,
    /// Base biome temperature before altitude adjustments.
    pub temperature: f32,
    /// Moisture value used when computing vegetation colors.
    pub downfall: f32,
    pub sky_color: u32,
    pub fog_color: Option<u32>,
    pub water_color: u32,
    pub water_fog_color: Option<u32>,
    pub grass_color: Option<u32>,
    pub foliage_color: Option<u32>,
}

/// Registers or updates a custom biome and returns its network ID.
///
/// Call this before the server sends registries to any client. Invalid IDs,
/// the reserved `minecraft` namespace and late registrations return an error.
/// Chunks store IDs in one byte. At 256 entries only updates are possible.
#[api]
pub fn register(ctx: &HostContext<'_>, config: BiomeConfig) -> HostResult<Result<u8, String>> {
    let server = ctx.require_server()?;
    let id = if config.id.trim().len() == config.id.len() {
        config.id
    } else {
        config.id.trim().to_owned()
    };
    if id.len() > i16::MAX as usize {
        return Ok(Err(
            "custom biome ID is too long to send to clients".to_string()
        ));
    }
    let Some((namespace, _)) = id.split_once(':').filter(|(namespace, path)| {
        !namespace.is_empty()
            && !path.is_empty()
            && Identifier::is_valid_namespace(namespace)
            && Identifier::is_valid_path(path)
    }) else {
        return Ok(Err(
            "custom biome ID must be a valid namespaced ID (e.g. \"myplugin:crimson_highlands\")"
                .to_string(),
        ));
    };
    if namespace == "minecraft" {
        return Ok(Err(
            "custom biome ID cannot use the \"minecraft\" namespace".to_string(),
        ));
    }

    let fmt_hex = |rgb: u32| format!("#{:06x}", rgb & 0x00FF_FFFF);

    let mut effects = NbtCompound::new();
    effects.put_string("water_color", fmt_hex(config.water_color));
    if let Some(grass) = config.grass_color {
        effects.put_string("grass_color", fmt_hex(grass));
    }
    if let Some(foliage) = config.foliage_color {
        effects.put_string("foliage_color", fmt_hex(foliage));
    }

    let mut attributes = NbtCompound::new();
    attributes.put_string("minecraft:visual/sky_color", fmt_hex(config.sky_color));
    if let Some(fog) = config.fog_color {
        attributes.put_string("minecraft:visual/fog_color", fmt_hex(fog));
    }
    if let Some(water_fog) = config.water_fog_color {
        attributes.put_string("minecraft:visual/water_fog_color", fmt_hex(water_fog));
    }

    let mut root = NbtCompound::new();
    root.put_double("temperature", f64::from(config.temperature));
    root.put_double("downfall", f64::from(config.downfall));
    root.put_bool("has_precipitation", config.has_precipitation);
    root.put_compound("effects", effects);
    root.put_compound("attributes", attributes);
    root.put_list("carvers", Vec::new());
    root.put_list("features", Vec::new());

    let nbt_bytes = Nbt::from(root).write_unnamed().to_vec().into_boxed_slice();

    // Chunks store biomes as `u8`, so the registry cannot grow past 256 entries.
    let raw_id = server.datapack_manager.register_dynamic_registry_entry(
        REGISTRY,
        id,
        nbt_bytes,
        u32::from(u8::MAX),
    );
    let raw_id = match raw_id {
        Ok(raw_id) => u8::try_from(raw_id).ok(),
        // Clients only receive registries once, during configuration.
        Err(RegisterEntryError::SentToClient) => {
            return Ok(Err(
                "custom biomes must be registered before any player joins".to_string(),
            ));
        }
        Err(RegisterEntryError::RawIdLimit) => None,
    };
    let Some(raw_id) = raw_id else {
        return Ok(Err("biome registry is full (256 biomes)".to_string()));
    };
    Ok(Ok(raw_id))
}

/// Looks up a vanilla or custom biome by namespaced ID. Returns none for
/// unknown names. Store the namespaced ID across server restarts.
#[api]
pub fn get_raw_id(ctx: &HostContext<'_>, id: &str) -> HostResult<Option<u8>> {
    Ok(ctx
        .require_server()?
        .datapack_manager
        .get_dynamic_registry_raw_id(REGISTRY, id.trim())
        .and_then(|raw| u8::try_from(raw).ok()))
}
