use crate::pumpkin::plugin::{
    common::EntityPose,
    entity::Host,
    entity_types,
    world::{BoundingBox, Entity, HostEntity},
};
use crate::state::PluginHostState;
use pumpkin_data::entity::EntityPose as InternalEntityPose;
use wasmtime::component::Resource;

impl Host for PluginHostState {}
impl entity_types::Host for PluginHostState {}

const fn map_entity_pose(pose: InternalEntityPose) -> EntityPose {
    match pose {
        InternalEntityPose::Standing => EntityPose::Standing,
        InternalEntityPose::FallFlying => EntityPose::FallFlying,
        InternalEntityPose::Sleeping => EntityPose::Sleeping,
        InternalEntityPose::Swimming => EntityPose::Swimming,
        InternalEntityPose::SpinAttack => EntityPose::SpinAttack,
        InternalEntityPose::Crouching => EntityPose::Crouching,
        InternalEntityPose::LongJumping => EntityPose::LongJumping,
        InternalEntityPose::Dying => EntityPose::Dying,
        InternalEntityPose::Croaking => EntityPose::Croaking,
        InternalEntityPose::UsingTongue => EntityPose::UsingTongue,
        InternalEntityPose::Sitting => EntityPose::Sitting,
        InternalEntityPose::Roaring => EntityPose::Roaring,
        InternalEntityPose::Sniffing => EntityPose::Sniffing,
        InternalEntityPose::Emerging => EntityPose::Emerging,
        InternalEntityPose::Digging => EntityPose::Digging,
        InternalEntityPose::Sliding => EntityPose::Sliding,
        InternalEntityPose::Shooting => EntityPose::Shooting,
        InternalEntityPose::Inhaling => EntityPose::Inhaling,
    }
}

const fn from_wit_entity_pose(pose: EntityPose) -> InternalEntityPose {
    match pose {
        EntityPose::Standing => InternalEntityPose::Standing,
        EntityPose::FallFlying => InternalEntityPose::FallFlying,
        EntityPose::Sleeping => InternalEntityPose::Sleeping,
        EntityPose::Swimming => InternalEntityPose::Swimming,
        EntityPose::SpinAttack => InternalEntityPose::SpinAttack,
        EntityPose::Crouching => InternalEntityPose::Crouching,
        EntityPose::LongJumping => InternalEntityPose::LongJumping,
        EntityPose::Dying => InternalEntityPose::Dying,
        EntityPose::Croaking => InternalEntityPose::Croaking,
        EntityPose::UsingTongue => InternalEntityPose::UsingTongue,
        EntityPose::Sitting => InternalEntityPose::Sitting,
        EntityPose::Roaring => InternalEntityPose::Roaring,
        EntityPose::Sniffing => InternalEntityPose::Sniffing,
        EntityPose::Emerging => InternalEntityPose::Emerging,
        EntityPose::Digging => InternalEntityPose::Digging,
        EntityPose::Sliding => InternalEntityPose::Sliding,
        EntityPose::Shooting => InternalEntityPose::Shooting,
        EntityPose::Inhaling => InternalEntityPose::Inhaling,
    }
}

impl From<InternalEntityPose> for EntityPose {
    fn from(pose: InternalEntityPose) -> Self {
        map_entity_pose(pose)
    }
}
impl From<EntityPose> for InternalEntityPose {
    fn from(pose: EntityPose) -> Self {
        from_wit_entity_pose(pose)
    }
}
impl From<pumpkin_plugin_host::entity_queries::Bounds> for BoundingBox {
    fn from(bounds: pumpkin_plugin_host::entity_queries::Bounds) -> Self {
        crate::world::to_wit_bounding_box(bounds)
    }
}
impl HostEntity for PluginHostState {
    fn drop(&mut self, rep: Resource<Entity>) -> wasmtime::Result<()> {
        self.drop(rep)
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
