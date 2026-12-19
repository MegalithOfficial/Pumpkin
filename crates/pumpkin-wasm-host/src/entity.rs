use super::{AccessorExt, run_blocking};
use crate::LockIgnorePoison;
use crate::pumpkin::plugin::world::HostEntityWithStore;

use std::sync::Arc;
use wasmtime::component::{Accessor, HasSelf, Resource};

use pumpkin_util::math::vector3::Vector3;

use crate::state::PluginHostState;
use crate::{
    events::to_wasm_position,
    pumpkin::plugin::{
        common::{EntityPose, NbtTree as WitNbtTree, Position},
        entity::Host,
        entity_types,
        text::TextComponent,
        world::{
            BlockPos as WitBlockPos, BoundingBox as WitBoundingBox, Entity, HostEntity,
            LivingEntity as WitLivingEntity, Mob as WitMob,
            RayTraceBlockResult as WitRayTraceBlockResult,
            RayTraceEntityResult as WitRayTraceEntityResult, RaycastResult as WitRaycastResult,
            World,
        },
    },
    world::to_wasm_block_direction,
};
use pumpkin_data::entity::EntityPose as InternalEntityPose;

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

impl HostEntity for PluginHostState {
    fn get_type(&mut self, entity: Resource<Entity>) -> wasmtime::Result<entity_types::EntityType> {
        let entity = self.get(&entity)?;
        let original_name = entity.get_entity().entity_type.resource_name;
        to_wit_entity_type(original_name)
    }

    fn get_pose(&mut self, entity: Resource<Entity>) -> wasmtime::Result<EntityPose> {
        let entity = self.get(&entity)?;
        Ok(map_entity_pose(entity.get_entity().pose.load()))
    }

    fn get_name(&mut self, entity: Resource<Entity>) -> wasmtime::Result<Resource<TextComponent>> {
        let entity = self.get(&entity)?;
        let name = entity.get_name();
        self.add(name)
            .map_err(|_| wasmtime::Error::msg("failed to add text component resource"))
    }

    fn set_custom_name(
        &mut self,
        entity: Resource<Entity>,
        name: Resource<TextComponent>,
    ) -> wasmtime::Result<()> {
        let text = self.take(name)?;
        let entity_base = self.get(&entity)?;
        entity_base.set_custom_name(text);
        Ok(())
    }

    fn get_custom_name(
        &mut self,
        entity: Resource<Entity>,
    ) -> wasmtime::Result<Option<Resource<TextComponent>>> {
        let entity = self.get(&entity)?;
        let name = entity.get_entity().custom_name.load();
        if let Some(name) = name.as_ref() {
            Ok(Some(self.add(name.clone()).map_err(|_| {
                wasmtime::Error::msg("failed to add text component resource")
            })?))
        } else {
            Ok(None)
        }
    }

    fn get_nearby_entities(
        &mut self,
        entity: Resource<Entity>,
        x: f64,
        y: f64,
        z: f64,
    ) -> wasmtime::Result<Vec<Resource<Entity>>> {
        let entity = self.get(&entity)?.clone();
        let pos = entity.get_entity().pos.load();
        let box_range = pumpkin_util::math::boundingbox::BoundingBox::new(
            Vector3::new(pos.x - x, pos.y - y, pos.z - z),
            Vector3::new(pos.x + x, pos.y + y, pos.z + z),
        );
        let world = entity.get_entity().world.load_full();
        // Players are kept in their own list, outside the entity query.
        let mut added = std::collections::HashSet::from([entity.get_entity().entity_id]);

        let mut result = Vec::new();
        for e in world.get_entities_at_box(&box_range) {
            if added.insert(e.get_entity().entity_id) {
                result.push(
                    self.add(e)
                        .map_err(|_| wasmtime::Error::msg("failed to add entity resource"))?,
                );
            }
        }
        for player in world.get_players_at_box(&box_range) {
            let player: Arc<dyn pumpkin_core::entity::EntityBase> = player;
            if added.insert(player.get_entity().entity_id) {
                result.push(
                    self.add(player)
                        .map_err(|_| wasmtime::Error::msg("failed to add entity resource"))?,
                );
            }
        }
        Ok(result)
    }

    fn get_vehicle(
        &mut self,
        entity: Resource<Entity>,
    ) -> wasmtime::Result<Option<Resource<Entity>>> {
        let entity = self.get(&entity)?.clone();
        if let Some(v) = entity.get_entity().get_vehicle() {
            Ok(Some(self.add(v).map_err(|_| {
                wasmtime::Error::msg("failed to add entity resource")
            })?))
        } else {
            Ok(None)
        }
    }

    fn get_passengers(
        &mut self,
        entity: Resource<Entity>,
    ) -> wasmtime::Result<Vec<Resource<Entity>>> {
        let entity = self.get(&entity)?.clone();
        let passengers = entity.get_entity().passengers.lock_ignore_poison();
        let mut result = Vec::new();
        for p in passengers.iter() {
            result.push(
                self.add(Arc::clone(p))
                    .map_err(|_| wasmtime::Error::msg("failed to add entity resource"))?,
            );
        }
        Ok(result)
    }

    fn get_bounding_box(&mut self, entity: Resource<Entity>) -> wasmtime::Result<WitBoundingBox> {
        let entity = self.get(&entity)?;
        let bb = entity.get_entity().bounding_box.load();
        Ok(WitBoundingBox {
            min: to_wasm_position(bb.min),
            max: to_wasm_position(bb.max),
        })
    }

    fn get_max_freeze_ticks(&mut self, _entity: Resource<Entity>) -> wasmtime::Result<i32> {
        Ok(pumpkin_core::entity::Entity::MAX_FROZEN_TICKS)
    }

    fn get_remaining_air(&mut self, entity: Resource<Entity>) -> wasmtime::Result<i32> {
        let entity = self.get(&entity)?;
        Ok(entity.get_player().map_or(0, |player| {
            player
                .breath_manager
                .air_supply
                .load(std::sync::atomic::Ordering::Relaxed)
        }))
    }

    fn set_remaining_air(&mut self, entity: Resource<Entity>, air: i32) -> wasmtime::Result<()> {
        let entity = self.get(&entity)?;
        if let Some(player) = entity.get_player() {
            player
                .breath_manager
                .air_supply
                .store(air, std::sync::atomic::Ordering::Relaxed);
            player.breath_manager.send_air_supply(player);
        }
        Ok(())
    }

    fn get_max_air(&mut self, _entity: Resource<Entity>) -> wasmtime::Result<i32> {
        Ok(pumpkin_core::entity::breath::MAX_AIR)
    }

    fn raycast(
        &mut self,
        entity: Resource<Entity>,
        max_distance: f64,
        fluid_handling: bool,
    ) -> wasmtime::Result<Option<WitRaycastResult>> {
        let entity = self.get(&entity)?;
        let start = entity.get_eye_pos();
        let direction = entity.get_looking_vector();
        let end = start + direction * max_distance;
        let world = entity.get_entity().world.load_full();

        let hit = world.ray_trace_block(start, end, fluid_handling);

        Ok(hit.map(|(pos, face, _)| WitRaycastResult {
            pos: WitBlockPos {
                x: pos.0.x,
                y: pos.0.y,
                z: pos.0.z,
            },
            face: to_wasm_block_direction(face),
        }))
    }

    fn ray_trace_block(
        &mut self,
        entity: Resource<Entity>,
        max_distance: f64,
        include_fluids: bool,
    ) -> wasmtime::Result<Option<WitRayTraceBlockResult>> {
        let entity = self.get(&entity)?;
        let start = entity.get_eye_pos();
        let direction = entity.get_looking_vector();
        let end = start + direction * max_distance;
        let world = entity.get_entity().world.load_full();

        let hit = world.ray_trace_block(start, end, include_fluids);

        Ok(hit.map(|(pos, face, hit_pos)| WitRayTraceBlockResult {
            pos: WitBlockPos {
                x: pos.0.x,
                y: pos.0.y,
                z: pos.0.z,
            },
            face: to_wasm_block_direction(face),
            hit_pos: to_wasm_position(hit_pos),
        }))
    }

    fn ray_trace_entity(
        &mut self,
        entity: Resource<Entity>,
        max_distance: f64,
    ) -> wasmtime::Result<Option<WitRayTraceEntityResult>> {
        let entity_base = self.get(&entity)?;
        let start = entity_base.get_eye_pos();
        let direction = entity_base.get_looking_vector();
        let end = start + direction * max_distance;
        let world = entity_base.get_entity().world.load_full();
        let self_id = entity_base.get_entity().entity_id;

        let hits = world.ray_trace_entities(start, end);
        for (hit_entity, hit_pos, distance) in hits {
            if hit_entity.get_entity().entity_id != self_id {
                let entity_res = self
                    .add(hit_entity)
                    .map_err(|_| wasmtime::Error::msg("failed to add entity resource"))?;
                return Ok(Some(WitRayTraceEntityResult {
                    entity: entity_res,
                    hit_pos: to_wasm_position(hit_pos),
                    distance,
                }));
            }
        }

        Ok(None)
    }

    fn get_target_entity(
        &mut self,
        entity: Resource<Entity>,
        max_distance: f64,
    ) -> wasmtime::Result<Option<Resource<Entity>>> {
        let res = self.ray_trace_entity(entity, max_distance)?;
        Ok(res.map(|r| r.entity))
    }

    fn set_custom_data(
        &mut self,
        this: Resource<Entity>,
        namespace: String,
        key: String,
        value: WitNbtTree,
    ) -> wasmtime::Result<()> {
        let entity = self.get(&this)?;
        let base_entity = entity.get_entity();
        let tag = super::common::from_wit_nbt_tree(&value).map_err(wasmtime::Error::msg)?;
        base_entity.set_custom_data(&namespace, &key, tag);
        Ok(())
    }

    fn get_custom_data(
        &mut self,
        this: Resource<Entity>,
        namespace: String,
        key: String,
    ) -> wasmtime::Result<Option<WitNbtTree>> {
        let entity = self.get(&this)?;
        let base_entity = entity.get_entity();
        let tag = base_entity.get_custom_data(&namespace, &key);
        Ok(tag.map(super::common::to_wit_nbt_tree))
    }

    fn remove_custom_data(
        &mut self,
        this: Resource<Entity>,
        namespace: String,
        key: String,
    ) -> wasmtime::Result<()> {
        let entity = self.get(&this)?;
        let base_entity = entity.get_entity();
        base_entity.remove_custom_data(&namespace, &key);
        Ok(())
    }

    fn has_custom_data(
        &mut self,
        this: Resource<Entity>,
        namespace: String,
        key: String,
    ) -> wasmtime::Result<bool> {
        let entity = self.get(&this)?;
        let base_entity = entity.get_entity();
        Ok(base_entity.has_custom_data(&namespace, &key))
    }

    fn as_living(
        &mut self,
        this: Resource<Entity>,
    ) -> wasmtime::Result<Option<Resource<WitLivingEntity>>> {
        let entity = self.get(&this)?.clone();
        if entity.get_living_entity().is_some() {
            Ok(Some(self.add(entity)?))
        } else {
            Ok(None)
        }
    }

    fn as_mob(&mut self, this: Resource<Entity>) -> wasmtime::Result<Option<Resource<WitMob>>> {
        let entity = self.get(&this)?.clone();
        if entity.get_mob().is_some() {
            Ok(Some(self.add(entity)?))
        } else {
            Ok(None)
        }
    }

    fn is_living(&mut self, this: Resource<Entity>) -> wasmtime::Result<bool> {
        let entity = self.get(&this)?;
        Ok(entity.get_living_entity().is_some())
    }

    fn is_mob(&mut self, this: Resource<Entity>) -> wasmtime::Result<bool> {
        let entity = self.get(&this)?;
        Ok(entity.get_mob().is_some())
    }

    fn get_item_stack(
        &mut self,
        this: Resource<Entity>,
    ) -> wasmtime::Result<Option<Resource<crate::pumpkin::plugin::item_stack::ItemStack>>> {
        let entity = self.get(&this)?;
        let Some(item_entity) = entity.get_item_entity() else {
            return Ok(None);
        };
        let stack = item_entity.get_item_stack().lock_ignore_poison().clone();
        if stack.is_empty() {
            Ok(None)
        } else {
            Ok(Some(self.add(Arc::new(tokio::sync::Mutex::new(stack)))?))
        }
    }

    fn get_pickup_delay(&mut self, this: Resource<Entity>) -> wasmtime::Result<Option<u32>> {
        let entity = self.get(&this)?;
        Ok(entity
            .get_item_entity()
            .map(|item_entity| u32::from(item_entity.get_pickup_delay())))
    }

    fn set_pickup_delay(&mut self, this: Resource<Entity>, ticks: u8) -> wasmtime::Result<bool> {
        let entity = self.get(&this)?;
        Ok(entity.get_item_entity().is_some_and(|item_entity| {
            item_entity.set_pickup_delay(ticks);
            true
        }))
    }

    fn clear_custom_name(&mut self, entity: Resource<Entity>) -> wasmtime::Result<()> {
        let entity = self.get(&entity)?;
        entity.get_entity().clear_custom_name();
        Ok(())
    }

    fn drop(&mut self, rep: Resource<Entity>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

async fn teleport_entity(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    entity: Resource<Entity>,
    pos: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
    world: Resource<World>,
) -> wasmtime::Result<()> {
    let (entity, world) = accessor.with(|mut host| -> wasmtime::Result<_> {
        let state = host.get();
        let world = state.take(world)?;
        let entity = state.get(&entity)?.clone();
        Ok((entity, world))
    })?;
    if entity.get_player().is_none() && !Arc::ptr_eq(&entity.get_entity().world.load(), &world) {
        return Err(wasmtime::Error::msg(
            "Cross-world teleport is not supported for non-player entities",
        ));
    }
    let pos = Vector3::new(pos.0, pos.1, pos.2);
    run_blocking(accessor, move || entity.teleport(pos, yaw, pitch, world)).await
}

impl HostEntityWithStore<PluginHostState> for HasSelf<PluginHostState> {
    async fn teleport(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        pos: Position,
        world: Resource<World>,
    ) -> wasmtime::Result<()> {
        teleport_entity(accessor, entity, pos, None, None, world).await
    }

    async fn teleport_with_rotation(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        pos: Position,
        yaw: f32,
        pitch: f32,
        world: Resource<World>,
    ) -> wasmtime::Result<()> {
        teleport_entity(accessor, entity, pos, Some(yaw), Some(pitch), world).await
    }

    async fn set_pose(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        pose: EntityPose,
    ) -> wasmtime::Result<()> {
        let entity = accessor.get_res(&entity)?;
        let pose = from_wit_entity_pose(pose);
        run_blocking(accessor, move || {
            entity.get_entity().set_pose(pose);
        })
        .await
    }

    async fn set_swimming(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        swimming: bool,
    ) -> wasmtime::Result<()> {
        let entity = accessor.get_res(&entity)?;
        run_blocking(accessor, move || {
            entity.get_entity().set_swimming(swimming);
        })
        .await
    }

    async fn set_vehicle(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        vehicle: Option<Resource<Entity>>,
    ) -> wasmtime::Result<()> {
        let (entity, vehicle) = accessor.with(|mut host| -> wasmtime::Result<_> {
            let state = host.get();
            let entity = state.get(&entity)?.clone();
            let vehicle = vehicle.map(|vehicle| state.take(vehicle)).transpose()?;
            Ok((entity, vehicle))
        })?;
        run_blocking(accessor, move || {
            if let Some(current_vehicle) = entity.get_entity().get_vehicle() {
                current_vehicle
                    .get_entity()
                    .remove_passenger(entity.get_entity().entity_id);
            }
            if let Some(vehicle) = vehicle {
                vehicle
                    .get_entity()
                    .add_passenger(Arc::clone(&vehicle), entity);
            }
        })
        .await
    }

    async fn add_passenger(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        passenger: Resource<Entity>,
    ) -> wasmtime::Result<()> {
        let (entity, passenger) = accessor.with(|mut host| -> wasmtime::Result<_> {
            let state = host.get();
            Ok((state.get(&entity)?.clone(), state.take(passenger)?))
        })?;
        run_blocking(accessor, move || {
            entity
                .get_entity()
                .add_passenger(Arc::clone(&entity), passenger);
        })
        .await
    }

    async fn remove_passenger(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
        passenger: Resource<Entity>,
    ) -> wasmtime::Result<()> {
        let (entity, passenger_id) = accessor.with(|mut host| -> wasmtime::Result<_> {
            let state = host.get();
            let entity = state.get(&entity)?.clone();
            let passenger = state.take(passenger)?;
            Ok((entity, passenger.get_entity().entity_id))
        })?;
        run_blocking(accessor, move || {
            entity.get_entity().remove_passenger(passenger_id);
        })
        .await
    }

    async fn eject_passengers(
        accessor: &Accessor<PluginHostState, Self>,
        entity: Resource<Entity>,
    ) -> wasmtime::Result<()> {
        let entity = accessor.get_res(&entity)?;
        run_blocking(accessor, move || {
            let passenger_ids: Vec<i32> = entity
                .get_entity()
                .passengers
                .lock_ignore_poison()
                .iter()
                .map(|passenger| passenger.get_entity().entity_id)
                .collect();
            for passenger_id in passenger_ids {
                entity.get_entity().remove_passenger(passenger_id);
            }
        })
        .await
    }

    async fn set_item_stack(
        accessor: &Accessor<PluginHostState, Self>,
        this: Resource<Entity>,
        item: Resource<crate::pumpkin::plugin::item_stack::ItemStack>,
    ) -> wasmtime::Result<bool> {
        let stack = accessor.take_res(item)?.lock().await.clone();
        let entity = accessor.get_res(&this)?;
        let Some(item_entity) = entity.get_item_entity() else {
            return Ok(false);
        };
        *item_entity.get_item_stack().lock_ignore_poison() = stack;
        entity.init_data_tracker();
        Ok(true)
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
