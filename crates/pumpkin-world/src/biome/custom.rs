//! Names of biomes registered at runtime, so chunks can store them by name on disk.
//!
//! Chunks keep biomes as `u8` raw IDs. Vanilla IDs map to names through `pumpkin_data`, but
//! runtime biomes only exist in the server's dynamic registry, and their raw IDs depend on the
//! order they were registered in.

use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

use pumpkin_data::chunk::Biome;

#[derive(Default)]
struct CustomBiomes {
    names: HashMap<u8, Box<str>>,
    ids: HashMap<Box<str>, u8>,
    features_from: HashMap<u8, &'static Biome>,
}

static CUSTOM_BIOMES: LazyLock<RwLock<CustomBiomes>> = LazyLock::new(RwLock::default);

/// Records the namespaced `name` of a runtime biome with raw ID `id`.
pub fn register(id: u8, name: &str) {
    let mut biomes = CUSTOM_BIOMES
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(old_name) = biomes.names.insert(id, name.into()) {
        biomes.ids.remove(&old_name);
        biomes.features_from.remove(&id);
    }
    biomes.ids.insert(name.into(), id);
}

/// Returns the namespaced name of the runtime biome with raw ID `id`.
#[must_use]
pub fn name(id: u8) -> Option<Box<str>> {
    CUSTOM_BIOMES
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .names
        .get(&id)
        .cloned()
}

/// Makes worldgen decorate the runtime biome `id` with the features of `biome`, and treat it as
/// `biome` wherever it needs vanilla biome data.
pub fn set_features_from(id: u8, biome: &'static Biome) {
    CUSTOM_BIOMES
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .features_from
        .insert(id, biome);
}

/// The vanilla biome set with [`set_features_from`] for the runtime biome `id`.
#[must_use]
pub fn features_from(id: u8) -> Option<&'static Biome> {
    CUSTOM_BIOMES
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .features_from
        .get(&id)
        .copied()
}

/// Returns the raw ID of the runtime biome called `name` (namespaced).
#[must_use]
pub fn id(name: &str) -> Option<u8> {
    CUSTOM_BIOMES
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .ids
        .get(name)
        .copied()
}
