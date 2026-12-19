use crate::pumpkin::plugin::{entity_types, world::BoundingBox};
use crate::state::PluginHostState;

impl From<pumpkin_plugin_host::entity_queries::Bounds> for BoundingBox {
    fn from(bounds: pumpkin_plugin_host::entity_queries::Bounds) -> Self {
        crate::world::to_wit_bounding_box(bounds)
    }
}

impl entity_types::EntityType {
    pub(crate) fn from_host(_state: &mut PluginHostState, name: &str) -> wasmtime::Result<Self> {
        to_wit_entity_type(name)
    }
}
pub(crate) fn to_wit_entity_type(name: &str) -> wasmtime::Result<entity_types::EntityType> {
    let name = name.strip_prefix("minecraft:").unwrap_or(name);
    let index = pumpkin_data::entity::EntityType::ALL
        .binary_search_by_key(&name, |e| e.resource_name)
        .map_err(|_| wasmtime::Error::msg(format!("Unknown entity type: {name}")))?;

    // SAFETY: The WIT enum is generated with variants matching EntityType::ALL in alphabetical order.
    Ok(unsafe { std::mem::transmute::<u8, entity_types::EntityType>(index as u8) })
}

pub(crate) fn from_wit_entity_type(
    entity_type: entity_types::EntityType,
) -> wasmtime::Result<&'static pumpkin_data::entity::EntityType> {
    let index = entity_type as usize;
    pumpkin_data::entity::EntityType::ALL
        .get(index)
        .copied()
        .ok_or_else(|| wasmtime::Error::msg(format!("Invalid entity type index: {index}")))
}
