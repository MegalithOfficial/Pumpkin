//! Semantic conversions for legacy guest operations.
use super::v0_2_player::{BanIpOptions, BanPlayerOptions, BedrockAbility};
use crate::{
    AccessorExt, LockIgnorePoison, RequireServer,
    pumpkin::plugin::{
        bans::{BanOptions, HostWithStore},
        block_entity::BlockEntityType,
        blocks,
        boss_bar::BossBar,
        chunks,
        common::{BlockPos, Position},
        gui::{Gui, HostGui},
        item_stack::ItemStack,
        player::{BedrockPlayer, Player},
        screens::Screen,
        server::Dimension,
        sounds::{Sound, SoundCategory},
        terrain,
        text::TextComponent,
        uuid::Uuid,
        world::{
            Block, BlockFlags, BlockState, BlockStateInfo, Chunk, Entity, HostChunk,
            HostWorldBorder, World, WorldBorder,
        },
        world_blocks, world_effects, worlds,
    },
    run_blocking,
    state::PluginHostState,
};
use pumpkin_plugin_host::bans::{BanTarget, ConnectedBan};
use pumpkin_plugin_host::{entity_movement, entity_queries, world_spawns};
use wasmtime::component::{Accessor, HasSelf, Resource};

use crate::pumpkin::plugin::world::{EquipmentSlot, LivingEntity};

use crate::pumpkin::plugin::{
    attributes::Attribute,
    status_effect::{StatusEffectInstance, StatusEffectType},
};
use pumpkin_plugin_host::living;

// The released getter returned zero for every negative duration, including infinity.
fn legacy_duration(mut effect: StatusEffectInstance) -> StatusEffectInstance {
    effect.duration = u32::try_from(effect.duration.cast_signed()).unwrap_or_default();
    effect
}

pub(super) fn living_effect(
    state: &mut PluginHostState,
    entity: Resource<LivingEntity>,
    effect: StatusEffectType,
) -> wasmtime::Result<Option<StatusEffectInstance>> {
    Ok(crate::pumpkin::plugin::living::Host::effect(state, entity, effect)?.map(legacy_duration))
}
pub(super) fn living_effects(
    state: &mut PluginHostState,
    entity: Resource<LivingEntity>,
) -> wasmtime::Result<Vec<StatusEffectInstance>> {
    Ok(
        crate::pumpkin::plugin::living::Host::active_effects(state, entity)?
            .into_iter()
            .map(legacy_duration)
            .collect(),
    )
}

// Removing the instance used the global default for the effective value in 0.2.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn living_reset_attribute(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
    attr: Attribute,
) -> wasmtime::Result<()> {
    let attr: living::Attribute = attr.into();
    if let Some(target) = state.get(&entity)?.get_living_entity() {
        target
            .attributes
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&attr.id);
        pumpkin_core::entity::attributes::send_attribute_updates_for_living(
            target,
            vec![attr.clone()],
        );
    }
    Ok(())
}

// Released health writes bypassed clamping and client synchronization.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn write_living_health(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
    health: f32,
) -> wasmtime::Result<()> {
    if let Some(target) = state.get(&entity)?.get_living_entity() {
        target.health.store(health);
    }
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn living_is_mob(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
) -> wasmtime::Result<bool> {
    Ok(state.get(&entity)?.get_mob().is_some())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn living_is_gliding(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
) -> wasmtime::Result<bool> {
    Ok(pumpkin_plugin_host::entity_state::is_fall_flying(
        state.get(&entity)?,
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn living_message(
    state: &mut PluginHostState,
    entity: Resource<LivingEntity>,
    message: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let message = state.take(message)?;
    if let Some(player) = state.get(&entity)?.get_player() {
        player.send_system_message(&message);
    }
    Ok(())
}

// This synchronous method only removed active effects and their attribute modifiers.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn living_reset_attributes(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::living::clear_effects(state.get(&entity)?).map_err(wasmtime::Error::msg)
}

pub(super) async fn living_set_equipment(
    accessor: Store<'_>,
    entity: Resource<LivingEntity>,
    slot: EquipmentSlot,
    stack: Option<Resource<ItemStack>>,
) -> wasmtime::Result<()> {
    let stack = stack.map(|handle| accessor.take_res(handle)).transpose()?;
    let target = accessor.get_res(&entity)?;
    pumpkin_plugin_host::living::set_equipment(&target, slot.into(), stack.as_ref())
        .await
        .map_err(wasmtime::Error::msg)
}

pub(super) async fn living_add_effect(
    accessor: Store<'_>,
    entity: Resource<LivingEntity>,
    effect: crate::pumpkin::plugin::status_effect::StatusEffectInstance,
) -> wasmtime::Result<()> {
    let target = accessor.get_res(&entity)?;
    run_blocking(accessor, move || {
        living::apply_effect(&target, effect.into())
    })
    .await?
    .map(|_| ())
    .map_err(wasmtime::Error::msg)
}

use crate::pumpkin::plugin::world::Mob;
use pumpkin_plugin_host::{entity_state, mob_control};

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_add_ai_goal(
    state: &PluginHostState,
    mob: Resource<Mob>,
    priority: u8,
    goal: super::v0_2_world::BuiltinAiGoal,
) -> wasmtime::Result<()> {
    use super::v0_2_world::BuiltinAiGoal as Legacy;
    use mob_control::BuiltinAiGoal;

    let entity = state.get(&mob)?;
    let Some(owner) = entity.get_mob() else {
        return Ok(());
    };
    let goal = match goal {
        Legacy::Swim => BuiltinAiGoal::Swim,
        Legacy::WanderAround(speed) => BuiltinAiGoal::WanderAround(speed),
        Legacy::MeleeAttack(speed) => BuiltinAiGoal::MeleeAttack(speed),
        Legacy::LookAround => BuiltinAiGoal::LookAround,
        Legacy::EscapeDanger(speed) => BuiltinAiGoal::EscapeDanger(speed),
        Legacy::LookAtPlayer(range) => {
            use pumpkin_core::entity::{
                ai::goal::look_at_entity::LookAtEntityGoal, mob::zombie::zombie::ZombieEntity,
            };
            use pumpkin_data::entity::EntityType;
            use std::sync::Weak;

            // 0.2 registered this goal with an empty owner. It still ticks in the selector.
            owner.get_mob_entity().goals_selector.add_goal(
                priority,
                LookAtEntityGoal::with_default(
                    Weak::<ZombieEntity>::new(),
                    &EntityType::PLAYER,
                    range,
                ),
            );
            return Ok(());
        }
        // These cases were accepted but never registered a goal in 0.2.
        Legacy::AvoidEntity(_)
        | Legacy::BlazeAttack
        | Legacy::CreeperIgnite
        | Legacy::EatGrass
        | Legacy::ZombieAttack(_) => return Ok(()),
    };
    mob_control::add_ai_goal(entity, priority, goal).map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_target(
    state: &mut PluginHostState,
    mob: Resource<Mob>,
    target: Option<Resource<Entity>>,
) -> wasmtime::Result<()> {
    let target = target.map(|value| state.take(value)).transpose()?;
    mob_control::set_target(state.get(&mob)?, target.as_ref()).map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_look(
    state: &mut PluginHostState,
    mob: Resource<Mob>,
    target: Resource<Entity>,
) -> wasmtime::Result<()> {
    let target = state.take(target)?;
    mob_control::look_at_entity(state.get(&mob)?, &target).map_err(wasmtime::Error::msg)
}

// The old boolean indicated that a navigation request was issued, not that a path was found.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_navigate(
    state: &PluginHostState,
    mob: Resource<Mob>,
    pos: Position,
    speed: f64,
) -> wasmtime::Result<bool> {
    Ok(mob_control::navigate_to(state.get(&mob)?, pos.into(), speed).is_ok())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_navigate_entity(
    state: &mut PluginHostState,
    mob: Resource<Mob>,
    target: Resource<Entity>,
    speed: f64,
) -> wasmtime::Result<bool> {
    let target = state.take(target)?;
    Ok(mob_control::navigate_to_entity(state.get(&mob)?, &target, speed).is_ok())
}

pub(super) fn mob_idle(state: &mut PluginHostState, mob: Resource<Mob>) -> wasmtime::Result<bool> {
    crate::pumpkin::plugin::mob_control::Host::is_navigating(state, mob).map(|moving| !moving)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_freeze_ticks(
    state: &PluginHostState,
    mob: Resource<Mob>,
) -> wasmtime::Result<i32> {
    Ok(entity_state::freeze_ticks(state.get(&mob)?))
}
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_set_freeze_ticks(
    state: &PluginHostState,
    mob: Resource<Mob>,
    ticks: i32,
) -> wasmtime::Result<()> {
    entity_state::set_freeze_ticks(state.get(&mob)?, ticks);
    Ok(())
}

// The old getter exposed the signed server ID as an unsigned bit pattern.
pub(super) fn entity_id(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<u32> {
    crate::pumpkin::plugin::entity_state::Host::id(state, entity).map(i32::cast_unsigned)
}

// Both legacy setters changed only the visual fire flag, never the burn timer.
pub(super) fn entity_set_on_fire(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
    on_fire: bool,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::entity_state::Host::set_visual_fire(state, entity, on_fire)
}

pub(super) fn entity_is_dead(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<bool> {
    crate::pumpkin::plugin::entity_state::Host::is_alive(state, entity).map(|alive| !alive)
}

// The old API exposed global thresholds as instance methods.
#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy adapter receives a borrowed handle by value"
)]
pub(super) fn entity_max_air(
    state: &PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<i32> {
    state.get(&entity)?;
    Ok(entity_queries::max_air())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy adapter receives a borrowed handle by value"
)]
pub(super) fn entity_max_freeze_ticks(
    state: &PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<i32> {
    state.get(&entity)?;
    Ok(entity_queries::max_freeze_ticks())
}

pub(super) fn entity_air(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<i32> {
    crate::pumpkin::plugin::entity_queries::Host::remaining_air(state, entity)
        .map(Option::unwrap_or_default)
}

pub(super) fn entity_set_air(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
    air: i32,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::entity_queries::Host::set_remaining_air(state, entity, air).map(|_| ())
}

pub(super) fn entity_pickup_delay(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<Option<u32>> {
    Ok(crate::pumpkin::plugin::entity_queries::Host::pickup_delay(state, entity)?.map(u32::from))
}

pub(super) async fn entity_set_stack(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    item: Resource<ItemStack>,
) -> wasmtime::Result<bool> {
    let stack = accessor.take_res(item)?;
    let entity = accessor.get_res(&entity)?;
    Ok(entity_queries::set_item_stack(&entity, &stack).await)
}

pub(super) async fn entity_teleport(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    pos: Position,
    world: Resource<World>,
) -> wasmtime::Result<()> {
    teleport(accessor, entity, pos, None, None, world).await
}

pub(super) async fn entity_teleport_rotated(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    pos: Position,
    yaw: f32,
    pitch: f32,
    world: Resource<World>,
) -> wasmtime::Result<()> {
    teleport(accessor, entity, pos, Some(yaw), Some(pitch), world).await
}

async fn teleport(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    pos: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
    world: Resource<World>,
) -> wasmtime::Result<()> {
    let world = accessor.take_res(world)?;
    let entity = accessor.get_res(&entity)?;
    run_blocking(accessor, move || {
        entity_movement::teleport(&entity, &world, pos.into(), yaw, pitch)
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

// The old setter always attempted dismount before mounting a replacement.
pub(super) async fn entity_set_vehicle(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    vehicle: Option<Resource<Entity>>,
) -> wasmtime::Result<()> {
    let vehicle = vehicle.map(|v| accessor.take_res(v)).transpose()?;
    let entity = accessor.get_res(&entity)?;
    run_blocking(accessor, move || {
        if let Some(current) = entity_movement::vehicle(&entity) {
            let _ = entity_movement::dismount(&current, &entity);
        }
        if let Some(next) = vehicle {
            let _ = entity_movement::mount(&next, &entity);
        }
    })
    .await
}

pub(super) async fn entity_add_passenger(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    passenger: Resource<Entity>,
) -> wasmtime::Result<()> {
    let passenger = accessor.take_res(passenger)?;
    let vehicle = accessor.get_res(&entity)?;
    run_blocking(accessor, move || {
        let _ = entity_movement::mount(&vehicle, &passenger);
    })
    .await
}

pub(super) async fn entity_remove_passenger(
    accessor: Store<'_>,
    entity: Resource<Entity>,
    passenger: Resource<Entity>,
) -> wasmtime::Result<()> {
    let passenger = accessor.take_res(passenger)?;
    let vehicle = accessor.get_res(&entity)?;
    run_blocking(accessor, move || {
        let _ = entity_movement::dismount(&vehicle, &passenger);
    })
    .await
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy adapter receives a borrowed handle by value"
)]
pub(super) fn entity_name(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
    name: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let text = state.take(name)?;
    let target = state.get(&entity)?;
    pumpkin_plugin_host::entity_queries::set_custom_name(target, &text);
    Ok(())
}

pub(super) fn entity_raycast(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
    distance: f64,
    fluids: bool,
) -> wasmtime::Result<Option<super::v0_2_world::RaycastResult>> {
    use super::v0_2_world::RaycastResult;
    use crate::pumpkin::plugin::entity_queries::Host;
    Ok(state
        .trace_block(entity, distance, fluids)?
        .map(|hit| RaycastResult {
            pos: hit.pos,
            face: hit.face,
        }))
}

pub(super) fn entity_target(
    state: &mut PluginHostState,
    entity: Resource<Entity>,
    distance: f64,
) -> wasmtime::Result<Option<Resource<Entity>>> {
    use crate::pumpkin::plugin::entity_queries::Host;
    Ok(state.trace_entity(entity, distance)?.map(|hit| hit.entity))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy adapter receives a borrowed WIT handle by value"
)]
pub(super) fn entity_is_living(
    state: &PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<bool> {
    Ok(state.get(&entity)?.get_living_entity().is_some())
}
#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy adapter receives a borrowed WIT handle by value"
)]
pub(super) fn entity_is_mob(
    state: &PluginHostState,
    entity: Resource<Entity>,
) -> wasmtime::Result<bool> {
    Ok(state.get(&entity)?.get_mob().is_some())
}

// Both 0.2 operations transferred ownership of the argument before checking the player.
pub(super) async fn player_open_gui(
    accessor: Store<'_>,
    player: Resource<Player>,
    gui: Resource<Gui>,
) -> wasmtime::Result<()> {
    let gui = pumpkin_plugin_host::gui::Gui(accessor.take_res(gui)?);
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || gui.open(&player)).await
}

pub(super) async fn player_send_equipment_change(
    accessor: Store<'_>,
    player: Resource<Player>,
    entity_id: u32,
    slot: EquipmentSlot,
    item: Option<Resource<ItemStack>>,
) -> wasmtime::Result<()> {
    let item = item.map(|stack| accessor.take_res(stack)).transpose()?;
    let player = accessor.get_res(&player)?;
    player_effects::show_equipment(&player, entity_id.cast_signed(), slot.into(), item.as_ref())
        .await;
    Ok(())
}

// The original constructor named the screen parameter `type`.
pub(super) fn create_gui(
    state: &mut PluginHostState,
    screen: Screen,
    title: Resource<TextComponent>,
) -> wasmtime::Result<Resource<Gui>> {
    HostGui::new(state, screen, title)
}

// Both historical world getters return an independently owned view.
pub(super) fn open_border(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<Resource<WorldBorder>> {
    state.of(world)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Generated adapters forward the borrowed WIT handle by value"
)]
fn border_world(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<&pumpkin_core::world::World> {
    Ok(&state.get(&border)?.0)
}

pub(super) fn set_border_center(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
    x: f64,
    z: f64,
) -> wasmtime::Result<()> {
    let world = border_world(state, border)?;
    world
        .worldborder
        .lock_ignore_poison()
        .set_center(world, x, z);
    Ok(())
}

pub(super) fn border_x(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<f64> {
    Ok(state.center(border)?.0)
}

pub(super) fn border_z(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<f64> {
    Ok(state.center(border)?.1)
}

pub(super) fn border_position(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<Position> {
    let (x, z) = state.center(border)?;
    Ok((x, 0.0, z))
}

pub(super) fn border_contains_position(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
    pos: Position,
) -> wasmtime::Result<bool> {
    state.contains(border, pos.0, pos.2)
}

pub(super) fn border_size(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<f64> {
    state.target_diameter(border)
}

pub(super) fn border_warning_delay(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<i32> {
    state.warning_time(border)
}

pub(super) fn set_border_warning_delay(
    state: &mut PluginHostState,
    border: Resource<WorldBorder>,
    delay: i32,
) -> wasmtime::Result<()> {
    state.set_warning_time(border, delay)
}

// The original getter read the stored speed, which is not updated by set_diameter.
pub(super) fn border_speed(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
) -> wasmtime::Result<i64> {
    Ok(border_world(state, border)?
        .worldborder
        .lock_ignore_poison()
        .speed)
}

// Preserve the released raw duration and cast, including the seconds-to-ticks
// conversion of set-size-transition. New callers supply milliseconds directly.
pub(super) fn set_border_diameter(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
    diameter: f64,
    speed: Option<u64>,
) -> wasmtime::Result<()> {
    let world = border_world(state, border)?;
    world
        .worldborder
        .lock_ignore_poison()
        .set_diameter(world, diameter, speed.map(|s| s as i64));
    Ok(())
}

pub(super) fn set_border_size(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
    size: f64,
) -> wasmtime::Result<()> {
    set_border_diameter(state, border, size, None)
}

pub(super) fn transition_border_size(
    state: &PluginHostState,
    border: Resource<WorldBorder>,
    size: f64,
    seconds: u64,
) -> wasmtime::Result<()> {
    set_border_diameter(state, border, size, Some(seconds.saturating_mul(20)))
}

// The released resolver ignored unrecognized pairs and used the generated
// property constructors, including their handling of incomplete states.
#[expect(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "Generated migration calls transfer WIT values and require a host result"
)]
pub(super) fn legacy_resolve_state(
    _state: &PluginHostState,
    name: String,
    properties: Vec<(String, String)>,
) -> wasmtime::Result<Option<u16>> {
    let Some(block) = pumpkin_data::Block::from_name(&name) else {
        return Ok(None);
    };

    if properties.is_empty() {
        return Ok(Some(block.default_state.id.as_u16()));
    }

    let props: Vec<pumpkin_data::Property> = properties
        .iter()
        .filter_map(|(k, v)| pumpkin_data::Property::from_str_pair(k, v))
        .collect();
    // from_properties/from_value panics on unknown property values,
    // so catch panics to avoid crashing on schematics from other MC versions.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let block_props = block.from_properties(&props);
        block_props.to_state_id(block).as_u16()
    }));
    Ok(result.ok())
}

// Released queries treated invalid numeric IDs as air.
pub(super) fn legacy_state_info(
    state: &mut PluginHostState,
    id: u16,
) -> wasmtime::Result<Option<BlockStateInfo>> {
    blocks::Host::state_info(state, pumpkin_data::BlockStateId::new_or_air(id).as_u16())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy ABI passes the entire block record"
)]
pub(super) fn legacy_states(
    state: &mut PluginHostState,
    block: Block,
) -> wasmtime::Result<Vec<BlockState>> {
    blocks::Host::states(state, pumpkin_data::BlockId::new_or_air(block.id).as_u16())
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy ABI passes the entire state record"
)]
pub(super) fn legacy_block(
    host: &mut PluginHostState,
    state: BlockState,
) -> wasmtime::Result<Block> {
    let id = pumpkin_data::BlockStateId::new_or_air(state.id);
    blocks::Host::from_state_id(host, id.as_u16())?
        .ok_or_else(|| wasmtime::Error::msg("Missing block for registered state"))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The legacy ABI passes the entire block record"
)]
pub(super) fn legacy_default_state(
    state: &mut PluginHostState,
    block: Block,
) -> wasmtime::Result<BlockState> {
    let id = pumpkin_data::BlockId::new_or_air(block.id);
    blocks::Host::default_state(state, id.as_u16())?
        .ok_or_else(|| wasmtime::Error::msg("Missing default state for registered block"))
}

// These released getters always failed because the blocks did not expose a generic inventory.
// The generated wrapper checks the borrowed receiver before calling this adapter.
pub(super) fn unavailable_container<T: 'static>(
    _state: &PluginHostState,
    _entity: Resource<T>,
) -> wasmtime::Result<Resource<crate::pumpkin::plugin::block_entity::ContainerBlockEntity>> {
    Err(wasmtime::Error::msg("Block entity inventory not available"))
}

// No requirement callback was ever exported. Never turn this failure into an
// unrestricted command.
pub(super) fn unsupported_command_requirement(
    _state: &PluginHostState,
    _node: Resource<crate::pumpkin::plugin::command::CommandNode>,
    _handler_id: u32,
) -> wasmtime::Result<()> {
    Err(wasmtime::Error::msg(
        "require_with_handler_id not implemented",
    ))
}

// This released stub never spawned a projectile.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_launch_projectile(
    state: &PluginHostState,
    player: Resource<Player>,
    _kind: super::v0_2_player::ProjectileType,
) -> wasmtime::Result<Option<Resource<Entity>>> {
    state.get(&player)?;
    Ok(None)
}

// The released raw packet API addressed arbitrary UUIDs. Current callers use owned boss bars.
#[expect(
    clippy::too_many_arguments,
    clippy::needless_pass_by_value,
    reason = "Released boss bar method signature"
)]
pub(super) fn player_send_bossbar_raw(
    state: &mut PluginHostState,
    player: Resource<Player>,
    id: Uuid,
    action: u8,
    title: Option<Resource<TextComponent>>,
    health: f32,
    color: u8,
    division: u8,
    flags: u8,
) -> wasmtime::Result<()> {
    use pumpkin_core::world::bossbar::{Bossbar, BossbarColor, BossbarDivisions, BossbarFlags};
    let title_comp = title.map(|t| state.take(t)).transpose()?;
    let player = state.get(&player)?;
    let bossbar_uuid = <Uuid as crate::uuid::UuidExt>::from_wit(&id);
    let color = match color {
        0 => BossbarColor::Pink,
        1 => BossbarColor::Blue,
        2 => BossbarColor::Red,
        3 => BossbarColor::Green,
        4 => BossbarColor::Yellow,
        5 => BossbarColor::Purple,
        _ => BossbarColor::White,
    };
    let division = match division {
        1 => BossbarDivisions::Notches6,
        2 => BossbarDivisions::Notches10,
        3 => BossbarDivisions::Notches12,
        4 => BossbarDivisions::Notches20,
        _ => BossbarDivisions::NoDivision,
    };
    let flags = BossbarFlags::from_bits_truncate(flags);
    match action {
        0 => {
            let bar = Bossbar {
                uuid: bossbar_uuid,
                title: title_comp.unwrap_or_else(|| pumpkin_util::text::TextComponent::text("")),
                health: health.clamp(0.0, 1.0),
                color,
                division,
                flags,
            };
            player.send_bossbar(&bar);
        }
        1 => player.remove_bossbar(bossbar_uuid),
        2 => player.update_bossbar_health(&bossbar_uuid, health.clamp(0.0, 1.0)),
        3 => {
            if let Some(title) = title_comp {
                player.update_bossbar_title(&bossbar_uuid, title);
            }
        }
        4 => player.update_bossbar_style(&bossbar_uuid, color, division),
        5 => player.update_bossbar_flags(&bossbar_uuid, flags),
        _ => {}
    }
    Ok(())
}

// Released calls transferred the player. Current calls only borrow it.
pub(super) async fn show_boss_bar(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    bar: Resource<BossBar>,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    let player = accessor.take_res(player)?;
    let bar = pumpkin_plugin_host::boss_bar::BossBar(accessor.get_res(&bar)?);
    run_blocking(accessor, move || bar.show_to(&player)).await
}

pub(super) async fn hide_boss_bar(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    bar: Resource<BossBar>,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    let player = accessor.take_res(player)?;
    let bar = pumpkin_plugin_host::boss_bar::BossBar(accessor.get_res(&bar)?);
    run_blocking(accessor, move || bar.hide_from(&player)).await
}

// The old sender variant transfers the player, even if the server is unavailable.
pub(super) async fn execute_command(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    command: String,
    sender: super::v0_2_server::CommandSender,
) -> wasmtime::Result<()> {
    use super::v0_2_server::CommandSender;
    use pumpkin_core::command::CommandSender as Native;
    let sender = match sender {
        CommandSender::Console => Native::Console,
        CommandSender::Player(handle) => {
            Native::Player(accessor.with(|mut host| host.get().take(handle))?)
        }
    };
    let ctx = accessor.with(|mut host| host.get().api_snapshot());
    run_blocking(accessor, move || {
        pumpkin_plugin_host::server_control::dispatch(&ctx.context(), &command, sender)
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

// The released signatures transfer both text handles, even on failure.
fn take_texts(
    state: &mut PluginHostState,
    first: Resource<TextComponent>,
    second: Resource<TextComponent>,
) -> wasmtime::Result<(
    pumpkin_util::text::TextComponent,
    pumpkin_util::text::TextComponent,
)> {
    let first = state.take(first);
    let second = state.take(second);
    Ok((first?, second?))
}

pub(super) async fn broadcast_message(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    message: Resource<TextComponent>,
    sender: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let (ctx, texts) = accessor.with(|mut host| {
        let state = host.get();
        (state.api_snapshot(), take_texts(state, message, sender))
    });
    let (message, sender) = texts?;
    run_blocking(accessor, move || {
        pumpkin_plugin_host::messages::broadcast(&ctx.context(), &message, &sender)
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

pub(super) fn set_tab_list(
    state: &mut PluginHostState,
    header: Resource<TextComponent>,
    footer: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let (header, footer) = take_texts(state, header, footer)?;
    pumpkin_plugin_host::messages::set_tab_list(&state.api_context(), &header, &footer)
        .map_err(wasmtime::Error::msg)
}

pub(super) fn delete_by_signature(
    state: &mut PluginHostState,
    signature: Vec<u8>,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::messages::Host::delete(state, signature)?.map_err(wasmtime::Error::msg)
}

// Only old guests can request a global broadcast of a connection-local ID.
pub(super) fn delete_by_id(state: &PluginHostState, id: i32) -> wasmtime::Result<()> {
    if !(0..i32::from(pumpkin_core::entity::player::MAX_CACHED_SIGNATURES)).contains(&id) {
        wasmtime::bail!("Invalid message cache index");
    }
    state.require_server()?.broadcast_packet_all(
        &pumpkin_protocol::java::client::play::CDeleteChat::from_cache_id(id),
    );
    Ok(())
}

// Released calls transfer the component even when the world is invalid.
#[expect(
    clippy::needless_pass_by_value,
    reason = "The generated adapter passes resource handles by value"
)]
pub(super) fn world_broadcast(
    state: &mut PluginHostState,
    world: Resource<World>,
    message: Resource<TextComponent>,
    overlay: bool,
) -> wasmtime::Result<()> {
    let message = state.take(message)?;
    pumpkin_plugin_host::world_effects::broadcast(state.get(&world)?, &message, overlay);
    Ok(())
}

pub(super) fn play_world_sound(
    state: &mut PluginHostState,
    world: Resource<World>,
    sound: Sound,
    category: SoundCategory,
    pos: Position,
    volume: f32,
    pitch: f32,
) -> wasmtime::Result<()> {
    world_effects::Host::play_sound(state, world, sound, category, pos, volume, pitch, None)
}

#[expect(clippy::too_many_arguments, reason = "Released sound signature")]
pub(super) fn play_seeded_world_sound(
    state: &mut PluginHostState,
    world: Resource<World>,
    sound: Sound,
    category: SoundCategory,
    pos: Position,
    volume: f32,
    pitch: f32,
    seed: i64,
) -> wasmtime::Result<()> {
    world_effects::Host::play_sound(
        state,
        world,
        sound,
        category,
        pos,
        volume,
        pitch,
        Some(seed),
    )
}

// The released implementation ignored create-fire.
pub(super) async fn world_explosion(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    world: Resource<World>,
    pos: Position,
    power: f32,
    _create_fire: bool,
    interaction: crate::pumpkin::plugin::world::ExplosionInteraction,
) -> wasmtime::Result<()> {
    <HasSelf<PluginHostState> as world_effects::HostWithStore<PluginHostState>>::explode(
        accessor,
        world,
        pos,
        power,
        interaction,
    )
    .await
}

type Store<'a> = &'a Accessor<PluginHostState, HasSelf<PluginHostState>>;

// The released signatures return a handle even for a cancelled spawn.
pub(super) async fn spawn_world_entity(
    accessor: Store<'_>,
    world: Resource<World>,
    kind: crate::pumpkin::plugin::entity_types::EntityType,
    pos: Position,
) -> wasmtime::Result<Resource<Entity>> {
    let world = accessor.get_res(&world)?;
    let kind = crate::entity::from_wit_entity_type(kind)?;
    let entity = run_blocking(accessor, move || {
        world_spawns::spawn_candidate(&world, kind, pos.into()).0
    })
    .await?;
    accessor.add_res(entity)
}

async fn drop_candidate(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: Position,
    item: Resource<ItemStack>,
    scatter: bool,
) -> wasmtime::Result<Resource<Entity>> {
    let item = accessor.take_res(item)?;
    let world = accessor.get_res(&world)?;
    let entity = run_blocking(accessor, move || {
        world_spawns::drop_candidate(&world, pos.into(), &item, scatter).0
    })
    .await?;
    accessor.add_res(entity)
}

pub(super) async fn drop_world_item(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: Position,
    item: Resource<ItemStack>,
) -> wasmtime::Result<Resource<Entity>> {
    drop_candidate(accessor, world, pos, item, false).await
}

pub(super) async fn scatter_world_item(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: Position,
    item: Resource<ItemStack>,
) -> wasmtime::Result<Resource<Entity>> {
    drop_candidate(accessor, world, pos, item, true).await
}

pub(super) async fn drop_world_stack(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    item: Resource<ItemStack>,
) -> wasmtime::Result<()> {
    let item = accessor.take_res(item)?;
    let world = accessor.get_res(&world)?;
    run_blocking(accessor, move || {
        world_spawns::drop_stack(&world, pos.into(), &item);
    })
    .await
}

pub(super) async fn spawn_world_item(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: Position,
    item: Resource<ItemStack>,
    id: Uuid,
    yaw: f32,
    pitch: f32,
) -> wasmtime::Result<Option<Resource<Entity>>> {
    let item = accessor.take_res(item)?;
    let world = accessor.get_res(&world)?;
    let result = run_blocking(accessor, move || {
        world_spawns::spawn_item_with_uuid(&world, pos.into(), &item, id.into(), yaw, pitch)
    })
    .await?;
    result.map(|entity| accessor.add_res(entity)).transpose()
}

pub(super) async fn set_world_state(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    state: u16,
    flags: BlockFlags,
) -> wasmtime::Result<()> {
    <HasSelf<PluginHostState> as world_blocks::HostWithStore<PluginHostState>>::set_state(
        accessor, world, pos, state, flags,
    )
    .await?
    .map(|_| ())
    .map_err(wasmtime::Error::msg)
}

pub(super) async fn set_world_block(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    block: Block,
    flags: BlockFlags,
) -> wasmtime::Result<()> {
    set_world_block_id(
        accessor,
        world,
        pos,
        pumpkin_data::BlockId::new_or_air(block.id).as_u16(),
        flags,
    )
    .await
}

pub(super) async fn set_world_block_id(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    id: u16,
    flags: BlockFlags,
) -> wasmtime::Result<()> {
    let id =
        pumpkin_data::BlockId::new(id).ok_or_else(|| wasmtime::Error::msg("Invalid BlockId"))?;
    let state = pumpkin_data::Block::from_id(id).default_state.id.as_u16();
    set_world_state(accessor, world, pos, state, flags).await
}

pub(super) async fn set_world_block_name(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    name: String,
    flags: BlockFlags,
) -> wasmtime::Result<bool> {
    let Some(block) = pumpkin_data::Block::from_name(&name) else {
        return Ok(false);
    };
    set_world_state(accessor, world, pos, block.default_state.id.as_u16(), flags).await?;
    Ok(true)
}

pub(super) async fn break_world_block(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    drop_items: bool,
    mut flags: BlockFlags,
) -> wasmtime::Result<bool> {
    if !drop_items {
        flags |= BlockFlags::SKIP_DROPS;
    }
    <HasSelf<PluginHostState> as world_blocks::HostWithStore<PluginHostState>>::break_block(
        accessor, world, pos, None, flags,
    )
    .await
}

// Released calls transfer these optional handles. Take all of them before
// validating the world so a failed lookup cannot strand another argument.
fn take_optional<T: crate::state::FromResource>(
    accessor: Store<'_>,
    handle: Option<Resource<T>>,
) -> wasmtime::Result<Option<T::Internal>> {
    handle
        .map(|resource| accessor.take_res(resource))
        .transpose()
}

pub(super) async fn break_world_block_as(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    cause: Option<Resource<Entity>>,
    flags: BlockFlags,
) -> wasmtime::Result<bool> {
    let cause = take_optional(accessor, cause)?;
    let world = accessor.get_res(&world)?;
    run_blocking(accessor, move || {
        pumpkin_plugin_host::world_blocks::break_block(
            &world,
            pos.into(),
            cause.as_ref(),
            flags.into(),
        )
    })
    .await
}

pub(super) async fn break_world_block_naturally(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    tool: Option<Resource<ItemStack>>,
    effect: bool,
    flags: BlockFlags,
) -> wasmtime::Result<bool> {
    let tool = take_optional(accessor, tool)?;
    let world = accessor.get_res(&world)?;
    run_blocking(accessor, move || {
        pumpkin_plugin_host::world_blocks::break_naturally(
            &world,
            pos.into(),
            tool.as_ref(),
            effect,
            flags.into(),
        )
    })
    .await
}

pub(super) async fn world_block_drops(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    tool: Option<Resource<ItemStack>>,
    entity: Option<Resource<Entity>>,
) -> wasmtime::Result<Vec<Resource<ItemStack>>> {
    let tool = take_optional(accessor, tool);
    let entity = take_optional(accessor, entity);
    let (tool, entity) = (tool?, entity?);
    let world = accessor.get_res(&world)?;
    let stacks = run_blocking(accessor, move || {
        pumpkin_plugin_host::world_blocks::drops(&world, pos.into(), tool.as_ref(), entity.as_ref())
    })
    .await?;
    accessor.with(|mut host| host.get().add_many(stacks))
}

pub(super) async fn world_preferred_tool(
    accessor: Store<'_>,
    world: Resource<World>,
    pos: BlockPos,
    tool: Option<Resource<ItemStack>>,
) -> wasmtime::Result<bool> {
    let tool = take_optional(accessor, tool)?;
    let world = accessor.get_res(&world)?;
    run_blocking(accessor, move || {
        pumpkin_plugin_host::world_blocks::is_preferred_tool(&world, pos.into(), tool.as_ref())
    })
    .await
}

// The old setter did not expose whether the rule change was accepted.
pub(super) fn set_game_rule(
    state: &mut PluginHostState,
    world: Resource<World>,
    rule: crate::pumpkin::plugin::game_rules::GameRule,
    value: crate::pumpkin::plugin::game_rules::GameRuleValue,
) -> wasmtime::Result<()> {
    worlds::Host::set_rule(state, world, rule, value).map(|_| ())
}

// Invalid NBT trapped before the released setter had an error result.
pub(super) fn set_world_data(
    state: &mut PluginHostState,
    world: Resource<World>,
    namespace: String,
    key: String,
    value: crate::common::WitNbtTree,
) -> wasmtime::Result<()> {
    worlds::Host::set_custom_data(state, world, namespace, key, value)?
        .map_err(wasmtime::Error::msg)
}

// The released world API treated missing cells as air.
pub(super) fn world_state_id(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<u16> {
    Ok(terrain::Host::block_state_id(state, world, pos)?
        .unwrap_or(pumpkin_data::Block::AIR.default_state.id.as_u16()))
}

pub(super) fn world_state(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<BlockState> {
    let id = world_state_id(state, world, pos)?;
    Ok(crate::world::to_wit_block_state(
        pumpkin_data::BlockStateId::new_or_air(id).to_state(),
        Some(&pos.into()),
    ))
}

pub(super) fn world_block_id(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<u16> {
    let id = world_state_id(state, world, pos)?;
    Ok(pumpkin_data::BlockStateId::new_or_air(id)
        .to_block_id()
        .as_u16())
}

pub(super) fn world_block(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<Block> {
    let id = world_state_id(state, world, pos)?;
    Ok(crate::world::to_wit_block(
        pumpkin_data::Block::from_state_id(pumpkin_data::BlockStateId::new_or_air(id)),
    ))
}

pub(super) fn world_biome(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<crate::pumpkin::plugin::biomes::Biome> {
    let biome = terrain::Host::blended_biome_id(state, world, pos)?
        .and_then(pumpkin_data::biome::Biome::from_id)
        .unwrap_or(&pumpkin_data::biome::Biome::PLAINS);
    crate::world::to_wit_biome(biome)
}

pub(super) fn set_world_biome(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
    biome: crate::pumpkin::plugin::biomes::Biome,
) -> wasmtime::Result<()> {
    terrain::Host::set_biome(state, world, pos, biome).map(|_| ())
}

pub(super) fn motion_blocking_height(
    state: &mut PluginHostState,
    world: Resource<World>,
    x: i32,
    z: i32,
) -> wasmtime::Result<i32> {
    terrain::Host::height_at(
        state,
        world,
        crate::pumpkin::plugin::world::HeightmapType::MotionBlocking,
        x,
        z,
    )
}

pub(super) fn block_light(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
) -> wasmtime::Result<u8> {
    Ok(terrain::Host::block_light(state, world, pos)?.unwrap_or(0))
}

// Released light setters did not report unavailable cells. Keep host errors distinct.
pub(super) fn set_block_light(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
    level: u8,
) -> wasmtime::Result<()> {
    terrain::Host::set_block_light(state, world, pos, level).map(|_| ())
}

pub(super) fn set_sky_light(
    state: &mut PluginHostState,
    world: Resource<World>,
    pos: BlockPos,
    level: u8,
) -> wasmtime::Result<()> {
    terrain::Host::set_sky_light(state, world, pos, level).map(|_| ())
}

// The old ID was an alias for the storage name, not the UUID.
pub(super) fn world_name(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<String> {
    worlds::Host::name(state, world)
}

// Preserve the released unsigned representation of the signed daylight clock.
pub(super) fn day_time(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<u64> {
    worlds::Host::time_of_day(state, world).map(i64::cast_unsigned)
}

pub(super) fn set_day_time(
    state: &mut PluginHostState,
    world: Resource<World>,
    time: u64,
) -> wasmtime::Result<()> {
    worlds::Host::set_time_of_day(state, world, time.cast_signed())
}

pub(super) async fn save_world(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    world: Resource<World>,
) -> wasmtime::Result<Result<(), String>> {
    <HasSelf<PluginHostState> as worlds::HostWithStore<PluginHostState>>::save(accessor, world)
        .await?;
    Ok(Ok(()))
}

pub(super) async fn get_chunk_at_async(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    world: Resource<World>,
    x: i32,
    z: i32,
) -> wasmtime::Result<Resource<Chunk>> {
    <HasSelf<PluginHostState> as chunks::HostWithStore<PluginHostState>>::load(
        accessor, world, x, z, true,
    )
    .await?
    .ok_or_else(|| wasmtime::Error::msg("chunk could not be loaded"))
}

// Both released constructors trapped on failure and returned an owned handle.
pub(super) async fn create_world(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    name: String,
    dimension: Dimension,
) -> wasmtime::Result<Resource<World>> {
    create_world_with_seed(accessor, name, dimension, None).await
}

pub(super) async fn create_world_with_seed(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    name: String,
    dimension: Dimension,
    seed: Option<i64>,
) -> wasmtime::Result<Resource<World>> {
    <HasSelf<PluginHostState> as worlds::HostWithStore<PluginHostState>>::open(
        accessor, name, dimension, seed,
    )
    .await?
    .map_err(wasmtime::Error::msg)
}

pub(super) async fn player_ban(
    accessor: Store<'_>,
    player: Resource<Player>,
    options: BanPlayerOptions,
) -> wasmtime::Result<()> {
    ban_connected(accessor, player, BanTarget::Profile, options).await
}

pub(super) async fn player_ban_ip(
    accessor: Store<'_>,
    player: Resource<Player>,
    options: BanIpOptions,
) -> wasmtime::Result<()> {
    ban_connected(accessor, player, BanTarget::Ip, options.into()).await
}

async fn ban_connected(
    accessor: Store<'_>,
    player: Resource<Player>,
    target: BanTarget,
    options: BanPlayerOptions,
) -> wasmtime::Result<()> {
    let (player, server, reason) = accessor.with(|mut host| -> wasmtime::Result<_> {
        let state = host.get();
        let reason = options.reason.map(|t| state.take(t)).transpose()?;
        Ok((
            state.get(&player)?.clone(),
            state.require_server().cloned()?,
            reason,
        ))
    })?;
    let ban = ConnectedBan {
        reason,
        source: options.source,
        expires: legacy_deadline(options.expires_at_utc.as_deref(), options.duration_seconds)
            .map_err(wasmtime::Error::msg)?,
        kick: options.kick_if_online,
        log_to_console: options.log_to_console,
    };
    run_blocking(accessor, move || ban.apply(&server, &player, target)).await
}

pub(super) async fn ban_player(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    name: String,
    id: Uuid,
    options: BanPlayerOptions,
) -> wasmtime::Result<()> {
    let options = accessor.with(|mut host| ban_player_options(host.get(), options))?;
    <HasSelf<PluginHostState> as HostWithStore<PluginHostState>>::ban_player(
        accessor, name, id, options,
    )
    .await
}

pub(super) async fn ban_ip(
    accessor: &Accessor<PluginHostState, HasSelf<PluginHostState>>,
    ip: String,
    options: BanIpOptions,
) -> wasmtime::Result<()> {
    let options = accessor.with(|mut host| ban_ip_options(host.get(), options))?;
    <HasSelf<PluginHostState> as HostWithStore<PluginHostState>>::ban_ip(accessor, ip, options)
        .await
}

// Legacy durations start before the call queues for blocking execution.
// Only the released API treated unrecognized timestamps as permanent bans.
fn legacy_deadline(
    absolute: Option<&str>,
    seconds: Option<u64>,
) -> pumpkin_plugin_host::HostResult<Option<time::OffsetDateTime>> {
    match pumpkin_plugin_host::bans::parse_ban_expiry(absolute, seconds) {
        Err(_) if seconds.is_none() => Ok(None),
        result => result,
    }
}

fn legacy_expiry(absolute: Option<&str>, seconds: Option<u64>) -> wasmtime::Result<Option<String>> {
    Ok(legacy_deadline(absolute, seconds)
        .map_err(wasmtime::Error::msg)?
        .map(|time| time.format(&time::format_description::well_known::Rfc3339))
        .transpose()?)
}

fn ban_player_options(
    state: &mut PluginHostState,
    options: BanPlayerOptions,
) -> wasmtime::Result<BanOptions> {
    Ok(BanOptions {
        reason: options
            .reason
            .map(|r| state.take(r))
            .transpose()?
            .map(pumpkin_util::text::TextComponent::to_pretty_console),
        source: options.source,
        expires_at_utc: legacy_expiry(options.expires_at_utc.as_deref(), options.duration_seconds)?,
        duration_seconds: None,
        kick: options.kick_if_online,
        log_to_console: options.log_to_console,
    })
}

fn ban_ip_options(
    state: &mut PluginHostState,
    options: BanIpOptions,
) -> wasmtime::Result<BanOptions> {
    ban_player_options(state, options.into())
}

impl From<BanIpOptions> for BanPlayerOptions {
    fn from(options: BanIpOptions) -> Self {
        Self {
            reason: options.reason,
            source: options.source,
            expires_at_utc: options.expires_at_utc,
            duration_seconds: options.duration_seconds,
            kick_if_online: options.kick_matching_players,
            log_to_console: options.log_to_console,
        }
    }
}

// The released methods transfer ownership of the world even for a query.
pub(super) fn world_players(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<Vec<Resource<Player>>> {
    let world = state.take(world)?;
    state.add_many(pumpkin_plugin_host::worlds::players(&world))
}

pub(super) fn world_player_count(
    state: &mut PluginHostState,
    world: Resource<World>,
) -> wasmtime::Result<u32> {
    let world = state.take(world)?;
    Ok(pumpkin_plugin_host::worlds::player_count(&world))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Generated adapters forward the borrowed WIT handle by value"
)]
fn chunk_view(
    state: &PluginHostState,
    chunk: Resource<Chunk>,
) -> wasmtime::Result<&pumpkin_plugin_host::world::Chunk> {
    state.get(&chunk)
}

pub(super) fn chunk_get_block_state(
    state: &PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
) -> wasmtime::Result<BlockState> {
    let chunk = chunk_view(state, chunk)?;
    let absolute = chunk
        .absolute_pos(pos.into())
        .map_err(wasmtime::Error::msg)?;
    let id = chunk
        .block_state_id(pos.into())
        .map_err(wasmtime::Error::msg)?;
    Ok(crate::world::to_wit_block_state(
        pumpkin_data::BlockStateId::new_or_air(id).to_state(),
        Some(&absolute),
    ))
}

pub(super) fn chunk_get_block(
    state: &mut PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
) -> wasmtime::Result<Block> {
    let id = HostChunk::block_state_id(state, chunk, pos)?;
    Ok(crate::world::to_wit_block(
        pumpkin_data::Block::from_state_id(pumpkin_data::BlockStateId::new_or_air(id)),
    ))
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "The released ABI passes the entire block record"
)]
pub(super) fn chunk_set_block(
    state: &mut PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
    block: Block,
) -> wasmtime::Result<()> {
    chunk_set_block_by_id(
        state,
        chunk,
        pos,
        pumpkin_data::BlockId::new_or_air(block.id).as_u16(),
    )
}

pub(super) fn chunk_set_block_by_id(
    state: &mut PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
    id: u16,
) -> wasmtime::Result<()> {
    let id =
        pumpkin_data::BlockId::new(id).ok_or_else(|| wasmtime::Error::msg("Invalid BlockId"))?;
    HostChunk::set_block_state(
        state,
        chunk,
        pos,
        pumpkin_data::Block::from_id(id).default_state.id.as_u16(),
    )
}

pub(super) fn chunk_get_biome(
    state: &PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
) -> wasmtime::Result<crate::pumpkin::plugin::biomes::Biome> {
    let chunk = chunk_view(state, chunk)?;
    let id = chunk
        .loaded_biome_id(pos.into())
        .map_err(wasmtime::Error::msg)?
        .unwrap_or(0);
    crate::world::to_wit_biome(
        pumpkin_data::biome::Biome::from_id(id).unwrap_or(&pumpkin_data::biome::Biome::PLAINS),
    )
}

pub(super) fn chunk_get_block_entity(
    state: &mut PluginHostState,
    chunk: Resource<Chunk>,
    pos: BlockPos,
) -> wasmtime::Result<Option<BlockEntityType>> {
    let chunk = chunk_view(state, chunk)?;
    let absolute = chunk
        .absolute_pos(pos.into())
        .map_err(wasmtime::Error::msg)?;
    chunk.0.get_block_entity(&absolute).map_or_else(
        || Ok(None),
        |entity| BlockEntityType::from_host(state, entity),
    )
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_display_name(
    state: &mut PluginHostState,
    player: Resource<Player>,
    name: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let name = state.take(name)?;
    pumpkin_plugin_host::players::set_display_name(state.get(&player)?, Some(&name));
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_tab_list_name(
    state: &mut PluginHostState,
    player: Resource<Player>,
    name: Option<Resource<TextComponent>>,
) -> wasmtime::Result<()> {
    let name = name.map(|n| state.take(n)).transpose()?;
    pumpkin_plugin_host::players::set_tab_list_name(state.get(&player)?, name.as_ref());
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_hide(
    state: &mut PluginHostState,
    player: Resource<Player>,
    other: Resource<Player>,
) -> wasmtime::Result<()> {
    let other = state.take(other)?;
    pumpkin_plugin_host::players::hide(state.get(&player)?, &other);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_show(
    state: &mut PluginHostState,
    player: Resource<Player>,
    other: Resource<Player>,
) -> wasmtime::Result<()> {
    let other = state.take(other)?;
    pumpkin_plugin_host::players::show(state.get(&player)?, &other);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_can_see(
    state: &mut PluginHostState,
    player: Resource<Player>,
    other: Resource<Player>,
) -> wasmtime::Result<bool> {
    let other = state.take(other)?;
    Ok(pumpkin_plugin_host::players::can_see(
        state.get(&player)?,
        &other,
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "WIT passes owned arguments")]
pub(super) fn player_set_item_cooldown(
    state: &PluginHostState,
    player: Resource<Player>,
    item: String,
    ticks: i32,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::players::start_cooldown(state.get(&player)?, item, ticks);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "WIT passes owned arguments")]
pub(super) fn player_has_item_cooldown(
    state: &PluginHostState,
    player: Resource<Player>,
    item: String,
) -> wasmtime::Result<bool> {
    Ok(pumpkin_plugin_host::players::is_on_cooldown(
        state.get(&player)?,
        &item,
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "WIT passes owned arguments")]
pub(super) fn player_set_tab_list_latency(
    state: &PluginHostState,
    player: Resource<Player>,
    latency: i32,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::players::set_tab_list_latency(state.get(&player)?, latency);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_clear_display_name(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::players::set_display_name(state.get(&player)?, None);
    Ok(())
}

// 0.2 changed only the ability flag and preserved accumulated fall distance.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_flying(
    state: &PluginHostState,
    player: Resource<Player>,
    flying: bool,
) -> wasmtime::Result<()> {
    let player = state.get(&player)?;
    player.abilities.lock_ignore_poison().flying = flying;
    player.send_abilities_update();
    Ok(())
}

// The released setters changed the bar and point count independently.
pub(super) async fn player_set_experience_progress(
    accessor: Store<'_>,
    player: Resource<Player>,
    progress: f32,
) -> wasmtime::Result<()> {
    use pumpkin_plugin_host::players::{experience_level, experience_points};
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        player.set_experience(
            experience_level(&player),
            progress,
            experience_points(&player),
        );
    })
    .await
}

pub(super) async fn player_set_experience_points(
    accessor: Store<'_>,
    player: Resource<Player>,
    points: i32,
) -> wasmtime::Result<()> {
    use pumpkin_plugin_host::players::{experience_level, experience_progress};
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        player.set_experience(
            experience_level(&player),
            experience_progress(&player),
            points,
        );
    })
    .await
}

use crate::pumpkin::plugin::player_effects::Host as EffectsHost;
use pumpkin_plugin_host::player_effects;

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_show_title(
    state: &mut PluginHostState,
    player: Resource<Player>,
    text: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let text = state.take(text)?;
    player_effects::show_title(state.get(&player)?, &text);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_show_subtitle(
    state: &mut PluginHostState,
    player: Resource<Player>,
    text: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let text = state.take(text)?;
    player_effects::show_subtitle(state.get(&player)?, &text);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_show_actionbar(
    state: &mut PluginHostState,
    player: Resource<Player>,
    text: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let text = state.take(text)?;
    player_effects::show_action_bar(state.get(&player)?, &text);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_send_system_message(
    state: &mut PluginHostState,
    player: Resource<Player>,
    text: Resource<TextComponent>,
    overlay: bool,
) -> wasmtime::Result<()> {
    let text = state.take(text)?;
    player_effects::send_system_message(state.get(&player)?, &text, overlay);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_set_tab_list_header_footer(
    state: &mut PluginHostState,
    player: Resource<Player>,
    header: Resource<TextComponent>,
    footer: Resource<TextComponent>,
) -> wasmtime::Result<()> {
    let header = state.take(header);
    let footer = state.take(footer);
    player_effects::set_tab_list_header_footer(state.get(&player)?, &header?, &footer?);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_set_camera(
    state: &mut PluginHostState,
    player: Resource<Player>,
    entity: Option<Resource<Entity>>,
) -> wasmtime::Result<()> {
    let target = entity.map(|e| state.take(e)).transpose()?;
    player_effects::set_camera(state.get(&player)?, target.as_ref());
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_set_camera_entity_id(
    state: &PluginHostState,
    player: Resource<Player>,
    entity_id: u32,
) -> wasmtime::Result<()> {
    state
        .get(&player)?
        .set_camera_entity_id(entity_id.cast_signed());
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_get_camera_entity_id(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<u32> {
    Ok(player_effects::camera_entity_id(state.get(&player)?).cast_unsigned())
}

pub(super) fn player_reset_camera(
    state: &mut PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    EffectsHost::set_camera(state, player, None)
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_add_custom_chat_completions(
    state: &PluginHostState,
    player: Resource<Player>,
    completions: Vec<String>,
) -> wasmtime::Result<()> {
    player_effects::update_chat_completions(
        state.get(&player)?,
        player_effects::CompletionAction::Add,
        &completions,
    );
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_remove_custom_chat_completions(
    state: &PluginHostState,
    player: Resource<Player>,
    completions: Vec<String>,
) -> wasmtime::Result<()> {
    player_effects::update_chat_completions(
        state.get(&player)?,
        player_effects::CompletionAction::Remove,
        &completions,
    );
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Released WIT receiver")]
pub(super) fn player_set_custom_chat_completions(
    state: &PluginHostState,
    player: Resource<Player>,
    completions: Vec<String>,
) -> wasmtime::Result<()> {
    player_effects::update_chat_completions(
        state.get(&player)?,
        player_effects::CompletionAction::Replace,
        &completions,
    );
    Ok(())
}

pub(super) fn player_play_sound(
    state: &mut PluginHostState,
    player: Resource<Player>,
    sound: Sound,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
) -> wasmtime::Result<()> {
    EffectsHost::play_sound(state, player, sound, category, None, volume, pitch, None)
}

pub(super) fn player_play_sound_at(
    state: &mut PluginHostState,
    player: Resource<Player>,
    pos: Position,
    sound: Sound,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
) -> wasmtime::Result<()> {
    EffectsHost::play_sound(
        state,
        player,
        sound,
        category,
        Some(pos),
        volume,
        pitch,
        None,
    )
}

#[expect(clippy::too_many_arguments, reason = "Released sound signature")]
pub(super) fn player_play_sound_at_with_seed(
    state: &mut PluginHostState,
    player: Resource<Player>,
    pos: Position,
    sound: Sound,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
    seed: i64,
) -> wasmtime::Result<()> {
    EffectsHost::play_sound(
        state,
        player,
        sound,
        category,
        Some(pos),
        volume,
        pitch,
        Some(seed),
    )
}

pub(super) fn player_play_custom_sound(
    state: &mut PluginHostState,
    player: Resource<Player>,
    sound: String,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
) -> wasmtime::Result<()> {
    EffectsHost::play_custom_sound(state, player, sound, category, None, volume, pitch)
}

pub(super) fn player_play_custom_sound_at(
    state: &mut PluginHostState,
    player: Resource<Player>,
    pos: Position,
    sound: String,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
) -> wasmtime::Result<()> {
    EffectsHost::play_custom_sound(state, player, sound, category, Some(pos), volume, pitch)
}

pub(super) fn player_stop_custom_sound(
    state: &mut PluginHostState,
    player: Resource<Player>,
    sound_name: Option<String>,
    category: Option<SoundCategory>,
) -> wasmtime::Result<()> {
    match sound_name {
        Some(name) => EffectsHost::stop_custom_sound(state, player, name, category),
        None => EffectsHost::stop_sound(state, player, None, category),
    }
}

pub(super) fn player_stop_all_sounds(
    state: &mut PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    EffectsHost::stop_sound(state, player, None, None)
}

pub(super) fn player_spawn_particles(
    state: &mut PluginHostState,
    player: Resource<Player>,
    particle: crate::pumpkin::plugin::particles::Particle,
    pos: Position,
    count: u32,
    offset: Position,
    max_speed: f32,
) -> wasmtime::Result<()> {
    EffectsHost::spawn_particle(
        state,
        player,
        particle,
        pos,
        offset,
        max_speed,
        count.cast_signed(),
    )
}

use pumpkin_plugin_host::players;

// 0.2 stored a separate position that the respawn path never consulted.
const fn legacy_block_pos(pos: Position) -> players::BlockPos {
    players::BlockPos::new(pos.0 as i32, pos.1 as i32, pos.2 as i32)
}

fn legacy_position(pos: players::BlockPos) -> Position {
    (f64::from(pos.0.x), f64::from(pos.0.y), f64::from(pos.0.z))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_respawn_location(
    state: &PluginHostState,
    player: Resource<Player>,
    pos: Position,
) -> wasmtime::Result<()> {
    state
        .get(&player)?
        .set_respawn_location(legacy_block_pos(pos));
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_respawn_location(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<Option<Position>> {
    Ok(state
        .get(&player)?
        .get_respawn_location()
        .map(legacy_position))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_compass_target(
    state: &PluginHostState,
    player: Resource<Player>,
    pos: Position,
) -> wasmtime::Result<()> {
    players::set_compass_target(state.get(&player)?, legacy_block_pos(pos));
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_compass_target(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<Position> {
    Ok(players::compass_target(state.get(&player)?)
        .map(legacy_position)
        .unwrap_or_default())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_respawn_location_full(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<Option<(String, BlockPos, f32, f32)>> {
    Ok(players::respawn_point(state.get(&player)?).map(|point| {
        (
            point.dimension,
            point.position.into(),
            point.yaw,
            point.pitch,
        )
    }))
}

pub(super) async fn player_set_respawn_location_full(
    accessor: Store<'_>,
    player: Resource<Player>,
    world: Resource<World>,
    pos: BlockPos,
    yaw: f32,
    pitch: f32,
    force: bool,
) -> wasmtime::Result<()> {
    let world = accessor.take_res(world)?;
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        let _ = players::set_respawn_point(&player, &world, pos.into(), yaw, pitch, force);
    })
    .await
}

// The released API forwarded even unregistered state IDs to the client.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_send_block_change(
    state: &PluginHostState,
    player: Resource<Player>,
    pos: BlockPos,
    block_id: u16,
) -> wasmtime::Result<()> {
    state.get(&player)?.send_block_change(pos.into(), block_id);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_open_sign_editor(
    state: &PluginHostState,
    player: Resource<Player>,
    pos: BlockPos,
    is_front_text: bool,
) -> wasmtime::Result<()> {
    players::open_sign_editor(state.get(&player)?, pos.into(), is_front_text);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_velocity(
    state: &PluginHostState,
    player: Resource<Player>,
    velocity: Position,
) -> wasmtime::Result<()> {
    players::set_velocity(state.get(&player)?, velocity.into());
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_apply_knockback(
    state: &PluginHostState,
    player: Resource<Player>,
    strength: f64,
    x: f64,
    z: f64,
) -> wasmtime::Result<()> {
    players::apply_knockback(state.get(&player)?, strength, x, z);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_is_sneaking(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<bool> {
    Ok(pumpkin_plugin_host::entity_state::is_sneaking(
        &players::as_entity(state.get(&player)?),
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_is_sprinting(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<bool> {
    Ok(pumpkin_plugin_host::entity_state::is_sprinting(
        &players::as_entity(state.get(&player)?),
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_is_on_ground(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<bool> {
    Ok(pumpkin_plugin_host::entity_state::is_on_ground(
        &players::as_entity(state.get(&player)?),
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_freeze_ticks(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<i32> {
    Ok(pumpkin_plugin_host::entity_state::freeze_ticks(
        &players::as_entity(state.get(&player)?),
    ))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_sneaking(
    state: &PluginHostState,
    player: Resource<Player>,
    value: bool,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::entity_state::set_sneaking(
        &players::as_entity(state.get(&player)?),
        value,
    );
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_freeze_ticks(
    state: &PluginHostState,
    player: Resource<Player>,
    value: i32,
) -> wasmtime::Result<()> {
    pumpkin_plugin_host::entity_state::set_freeze_ticks(
        &players::as_entity(state.get(&player)?),
        value,
    );
    Ok(())
}

// 0.2 teleport scheduled cross-world transfers and returned immediately.
pub(super) async fn player_teleport(
    accessor: Store<'_>,
    player: Resource<Player>,
    position: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
    world: Resource<World>,
) -> wasmtime::Result<()> {
    let world = accessor.take_res(world)?;
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        entity_movement::teleport(
            &players::as_entity(&player),
            &world,
            position.into(),
            yaw,
            pitch,
        )
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

// The dedicated world transition always took the world-change path, even for the same world.
pub(super) async fn player_teleport_world(
    accessor: Store<'_>,
    player: Resource<Player>,
    world: Resource<World>,
    position: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
) -> wasmtime::Result<()> {
    let world = accessor.take_res(world)?;
    let player = accessor.get_res(&player)?;
    crate::in_active_context(
        accessor,
        players::change_world(&player, &world, position.into(), yaw, pitch),
    )
    .await
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_increment_statistic(
    state: &PluginHostState,
    player: Resource<Player>,
    category: crate::pumpkin::plugin::statistics::StatisticCategory,
    stat_id: i32,
    amount: i32,
) -> wasmtime::Result<()> {
    players::increment_statistic(state.get(&player)?, category.into(), stat_id, amount);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_increment_custom_statistic(
    state: &PluginHostState,
    player: Resource<Player>,
    stat: crate::pumpkin::plugin::statistics::CustomStatistic,
    amount: i32,
) -> wasmtime::Result<()> {
    players::increment_custom_statistic(state.get(&player)?, stat.into(), amount);
    Ok(())
}

pub(super) fn player_get_target_entity(
    state: &mut PluginHostState,
    player: Resource<Player>,
    max_distance: f64,
) -> wasmtime::Result<Option<Resource<Entity>>> {
    Ok(
        crate::pumpkin::plugin::players::Host::trace_entity(state, player, max_distance)?
            .map(|hit| hit.entity),
    )
}

// Preserve the original integer range and eye-angle calculation for the coarse query.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_target_block(
    state: &PluginHostState,
    player: Resource<Player>,
    max_distance: u32,
) -> wasmtime::Result<Option<Position>> {
    let player = state.get(&player)?;
    Ok(player
        .get_target_block(&player.world(), f64::from(max_distance))
        .map(legacy_position))
}

pub(super) fn player_get_target_block_exact(
    state: &mut PluginHostState,
    player: Resource<Player>,
    max_distance: f64,
    include_fluids: bool,
) -> wasmtime::Result<Option<crate::pumpkin::plugin::world::RayTraceBlockResult>> {
    crate::pumpkin::plugin::players::Host::trace_block(state, player, max_distance, include_fluids)
}

use crate::pumpkin::plugin::common::Hand;
use pumpkin_inventory::Inventory as _;
use pumpkin_plugin_host::inventory::{Inventory, PlayerInventory};

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_item_in_hand(
    state: &mut PluginHostState,
    player: Resource<Player>,
    hand: Hand,
) -> wasmtime::Result<Option<Resource<ItemStack>>> {
    let inventory = PlayerInventory(players::storage(state.get(&player)?));
    inventory
        .get_item_in_hand(hand.into())
        .map(|stack| state.add(stack))
        .transpose()
}

pub(super) async fn player_set_item_in_hand(
    accessor: Store<'_>,
    player: Resource<Player>,
    hand: Hand,
    stack: Option<Resource<ItemStack>>,
) -> wasmtime::Result<()> {
    let item = stack.map(|item| accessor.take_res(item)).transpose()?;
    PlayerInventory(accessor.get_res(&player)?)
        .set_item_in_hand(hand.into(), item)
        .await;
    Ok(())
}

// The old flat indices also addressed equipment, outside the storage view.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_inventory_item(
    state: &mut PluginHostState,
    player: Resource<Player>,
    slot: u8,
) -> wasmtime::Result<Option<Resource<ItemStack>>> {
    let stack = state.get(&player)?.inventory().get_stack(usize::from(slot));
    (!stack.is_empty())
        .then(|| state.add(std::sync::Arc::new(tokio::sync::Mutex::new(stack))))
        .transpose()
}

pub(super) async fn player_set_inventory_item(
    accessor: Store<'_>,
    player: Resource<Player>,
    slot: u8,
    stack: Option<Resource<ItemStack>>,
) -> wasmtime::Result<()> {
    let stack = match stack {
        Some(item) => accessor.take_res(item)?.lock().await.clone(),
        None => pumpkin_data::item_stack::ItemStack::EMPTY.clone(),
    };
    let player = accessor.get_res(&player)?;
    let index = usize::from(slot);
    player.inventory().set_stack(index, stack.clone());
    player.sync_hand_slot(index, stack);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_ender_chest_item(
    state: &mut PluginHostState,
    player: Resource<Player>,
    slot: u8,
) -> wasmtime::Result<Option<Resource<ItemStack>>> {
    let chest = Inventory(players::ender_chest(state.get(&player)?));
    chest
        .get_item(u32::from(slot))
        .map(|stack| state.add(stack))
        .transpose()
}

pub(super) async fn player_set_ender_chest_item(
    accessor: Store<'_>,
    player: Resource<Player>,
    slot: u8,
    stack: Option<Resource<ItemStack>>,
) -> wasmtime::Result<()> {
    let item = stack.map(|item| accessor.take_res(item)).transpose()?;
    let player = accessor.get_res(&player)?;
    let chest = Inventory(players::ender_chest(&player));
    chest.set_item(u32::from(slot), item).await;
    Ok(())
}

pub(super) async fn player_clear_ender_chest(
    accessor: Store<'_>,
    player: Resource<Player>,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        Inventory(players::ender_chest(&player)).clear();
    })
    .await
}

pub(super) async fn player_damage_held_item(
    accessor: Store<'_>,
    player: Resource<Player>,
    amount: i32,
) -> wasmtime::Result<bool> {
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        players::damage_equipment(&player, players::EquipmentSlot::MAIN_HAND, amount)
    })
    .await
}

pub(super) async fn player_damage_item_stack(
    accessor: Store<'_>,
    player: Resource<Player>,
    item: Resource<ItemStack>,
    amount: i32,
) -> wasmtime::Result<bool> {
    let item = accessor.take_res(item)?;
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        players::damage_stack(&player, &item, amount)
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

pub(super) async fn player_drop_item(
    accessor: Store<'_>,
    player: Resource<Player>,
    item: Resource<ItemStack>,
) -> wasmtime::Result<()> {
    let item = accessor.take_res(item)?;
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || players::drop_item(&player, &item)).await
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_health(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<f32> {
    living::health(&players::as_living(state.get(&player)?)).map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_health(
    state: &PluginHostState,
    player: Resource<Player>,
    value: f32,
) -> wasmtime::Result<()> {
    living::set_health(&players::as_living(state.get(&player)?), value)
        .map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_max_health(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<f32> {
    living::max_health(&players::as_living(state.get(&player)?)).map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_max_health(
    state: &PluginHostState,
    player: Resource<Player>,
    value: f32,
) -> wasmtime::Result<()> {
    living::set_max_health(&players::as_living(state.get(&player)?), value)
        .map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_absorption(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<f32> {
    living::absorption(&players::as_living(state.get(&player)?)).map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_has_effect(
    state: &PluginHostState,
    player: Resource<Player>,
    effect: StatusEffectType,
) -> wasmtime::Result<bool> {
    living::has_effect(&players::as_living(state.get(&player)?), effect.into())
        .map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_effect(
    state: &PluginHostState,
    player: Resource<Player>,
    effect: StatusEffectType,
) -> wasmtime::Result<Option<StatusEffectInstance>> {
    living::effect(&players::as_living(state.get(&player)?), effect.into())
        .map(|value| value.map(|v| legacy_duration(v.into())))
        .map_err(wasmtime::Error::msg)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_get_active_effects(
    state: &PluginHostState,
    player: Resource<Player>,
) -> wasmtime::Result<Vec<StatusEffectInstance>> {
    living::active_effects(&players::as_living(state.get(&player)?))
        .map(|values| {
            values
                .into_iter()
                .map(|v| legacy_duration(v.into()))
                .collect()
        })
        .map_err(wasmtime::Error::msg)
}

pub(super) async fn player_heal(
    accessor: Store<'_>,
    player: Resource<Player>,
    amount: f32,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        living::heal(&players::as_living(&player), amount)
    })
    .await?
    .map_err(wasmtime::Error::msg)
}

pub(super) async fn player_damage(
    accessor: Store<'_>,
    player: Resource<Player>,
    amount: f32,
    kind: crate::pumpkin::plugin::damage_types::DamageType,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        living::damage(&players::as_living(&player), amount, kind.into());
    })
    .await
}

pub(super) async fn player_add_effect(
    accessor: Store<'_>,
    player: Resource<Player>,
    effect: StatusEffectInstance,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    run_blocking(accessor, move || {
        living::apply_effect(&players::as_living(&player), effect.into())
    })
    .await?
    .map(|_| ())
    .map_err(wasmtime::Error::msg)
}

// The 0.2 living-entity setter bypassed clamping and synchronization, unlike player.
#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn write_living_absorption(
    state: &PluginHostState,
    entity: Resource<LivingEntity>,
    amount: f32,
) -> wasmtime::Result<()> {
    let target = state
        .get(&entity)?
        .get_living_entity()
        .ok_or_else(|| wasmtime::Error::msg("Expected a living entity"))?;
    target.absorption.store(amount);
    Ok(())
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn player_set_absorption(
    state: &PluginHostState,
    player: Resource<Player>,
    amount: f32,
) -> wasmtime::Result<()> {
    living::set_absorption(&players::as_living(state.get(&player)?), amount)
        .map_err(wasmtime::Error::msg)
}

// 0.2 always returned true after dispatch, even if parsing failed.
pub(super) async fn player_perform_command(
    accessor: Store<'_>,
    player: Resource<Player>,
    command: String,
) -> wasmtime::Result<bool> {
    <HasSelf<PluginHostState> as crate::pumpkin::plugin::players::HostWithStore<PluginHostState>>::execute_command(accessor, player, command).await?;
    Ok(true)
}

#[expect(
    clippy::unused_async,
    reason = "The released guest operation is asynchronous"
)]
pub(super) async fn player_delete_message_by_signature(
    accessor: Store<'_>,
    player: Resource<Player>,
    signature: Vec<u8>,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    if player.client.java().is_some() {
        pumpkin_plugin_host::java_clients::delete_message(&player, &signature)
            .map_err(wasmtime::Error::msg)?;
    }
    Ok(())
}

#[expect(
    clippy::unused_async,
    reason = "The released guest operation is asynchronous"
)]
pub(super) async fn player_delete_message_by_id(
    accessor: Store<'_>,
    player: Resource<Player>,
    id: i32,
) -> wasmtime::Result<()> {
    let player = accessor.get_res(&player)?;
    if player.client.java().is_some() {
        pumpkin_plugin_host::java_clients::delete_cached_message(&player, id)
            .map_err(wasmtime::Error::msg)?;
    }
    Ok(())
}

// The original Bedrock API exposed only these shared flags. Build and mine were aliases.
const fn ability_flag(
    abilities: &mut players::PlayerAbilities,
    ability: BedrockAbility,
) -> Option<&mut bool> {
    match ability {
        BedrockAbility::Build | BedrockAbility::Mine => Some(&mut abilities.allow_modify_world),
        BedrockAbility::Invulnerable => Some(&mut abilities.invulnerable),
        BedrockAbility::Flying => Some(&mut abilities.flying),
        BedrockAbility::MayFly => Some(&mut abilities.allow_flying),
        BedrockAbility::Instabuild => Some(&mut abilities.creative),
        _ => None,
    }
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn bedrock_get_ability(
    state: &PluginHostState,
    player: Resource<BedrockPlayer>,
    ability: BedrockAbility,
) -> wasmtime::Result<bool> {
    let mut abilities = players::abilities(state.get(&player)?);
    Ok(ability_flag(&mut abilities, ability).is_some_and(|flag| *flag))
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn bedrock_set_ability(
    state: &PluginHostState,
    player: Resource<BedrockPlayer>,
    ability: BedrockAbility,
    value: bool,
) -> wasmtime::Result<()> {
    let player = state.get(&player)?;
    {
        let mut abilities = player.abilities.lock_ignore_poison();
        if let Some(flag) = ability_flag(&mut abilities, ability) {
            *flag = value;
        }
    }
    // 0.2 sent the update even for unsupported flags.
    player.send_abilities_update();
    Ok(())
}

use super::v0_2_world as old_mob;

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_data(
    state: &PluginHostState,
    mob: Resource<Mob>,
) -> wasmtime::Result<old_mob::MobData> {
    use mob_control::MobData;
    let entity = state.get(&mob)?;
    Ok(match mob_control::data(entity) {
        MobData::Sheep(value) => old_mob::MobData::Sheep(old_mob::SheepData {
            color: value.color.into(),
            is_sheared: value.is_sheared,
        }),
        MobData::Wolf(value) => old_mob::MobData::Wolf(old_mob::WolfData {
            is_tamed: value.is_tamed,
            owner: value.owner.map(Into::into),
            is_sitting: value.is_sitting,
            collar_color: value.collar_color.into(),
            is_angry: false,
            is_begging: false,
        }),
        MobData::Cat(value) => old_mob::MobData::Cat(old_mob::CatData {
            is_tamed: value.is_tamed,
            owner: value.owner.map(Into::into),
            is_sitting: value.is_sitting,
            collar_color: value.collar_color.into(),
        }),
        MobData::Villager(value) => old_mob::MobData::Villager(old_mob::VillagerData {
            profession: value.profession.into(),
            level: value.level,
            experience: value.experience,
        }),
        MobData::Creeper(value) => old_mob::MobData::Creeper(old_mob::CreeperData {
            is_powered: value.is_powered,
            fuse: value.fuse,
            is_ignited: value.is_ignited,
            explosion_radius: value.explosion_radius,
        }),
        MobData::Slime(value) => old_mob::MobData::Slime(old_mob::SlimeData { size: value.size }),
        MobData::Enderman(value) => old_mob::MobData::Enderman(old_mob::EndermanData {
            carried_block_state: value.carried_block_state,
            is_screaming: value.is_screaming,
            is_staring: value.is_screaming,
        }),
        MobData::IronGolem(value) => old_mob::MobData::IronGolem(old_mob::IronGolemData {
            is_player_created: value.is_player_created,
        }),
        MobData::Fox(value) => old_mob::MobData::Fox(old_mob::FoxData {
            is_sitting: value.is_sitting,
            is_sleeping: value.is_sleeping,
            is_crouching: value.is_crouching,
        }),
        MobData::Ageable(value) => old_mob::MobData::Ageable(old_mob::AgeableData {
            is_baby: value.age < 0,
            age: value.age,
            in_love_ticks: 0,
        }),
        MobData::Zombie(value) => old_mob::MobData::Zombie(old_mob::ZombieData {
            is_baby: value.is_baby,
            can_break_doors: value.can_break_doors,
        }),
        MobData::Shulker(value) => old_mob::MobData::Shulker(old_mob::ShulkerData {
            attached_face: value.attached_face.into(),
            peek_amount: value.peek_amount,
            color: value.color.map(Into::into),
        }),
        MobData::Generic => {
            entity
                .get_living_entity()
                .map_or(old_mob::MobData::Generic, |living| {
                    let age = living.entity.age.load(std::sync::atomic::Ordering::Relaxed);
                    old_mob::MobData::Ageable(old_mob::AgeableData {
                        age,
                        is_baby: age < 0,
                        in_love_ticks: 0,
                    })
                })
        }
    })
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn mob_set_data(
    state: &PluginHostState,
    mob: Resource<Mob>,
    data: old_mob::MobData,
) -> wasmtime::Result<bool> {
    use old_mob::MobData;
    let entity = state.get(&mob)?;
    let current = match data {
        MobData::Sheep(value) => mob_control::MobData::Sheep(mob_control::SheepData {
            color: value.color.into(),
            is_sheared: value.is_sheared,
        }),
        MobData::Wolf(value) => mob_control::MobData::Wolf(mob_control::WolfData {
            is_tamed: value.is_tamed,
            owner: value.owner.map(Into::into),
            is_sitting: value.is_sitting,
            collar_color: value.collar_color.into(),
            is_angry: value.is_angry,
        }),
        MobData::Cat(value) => mob_control::MobData::Cat(mob_control::CatData {
            is_tamed: value.is_tamed,
            owner: value.owner.map(Into::into),
            is_sitting: value.is_sitting,
            collar_color: value.collar_color.into(),
        }),
        MobData::Villager(value) => {
            // Released writes changed the raw trades metadata without refreshing client state or offers.
            let Some(villager) = entity
                .cast_any()
                .downcast_ref::<pumpkin_core::entity::passive::villager::VillagerEntity>(
            ) else {
                return Ok(false);
            };
            let mut data = villager.villager_data.lock_ignore_poison();
            let profession: mob_control::VillagerProfession = value.profession.into();
            data.profession = (profession as i32).into();
            data.level = i32::from(value.level).into();
            drop(data);
            villager.xp.store(
                value.experience.cast_signed(),
                std::sync::atomic::Ordering::Relaxed,
            );
            return Ok(true);
        }
        MobData::Creeper(value) => mob_control::MobData::Creeper(mob_control::CreeperData {
            is_powered: value.is_powered,
            fuse: value.fuse,
            is_ignited: value.is_ignited,
            explosion_radius: value.explosion_radius,
        }),
        MobData::Slime(value) => {
            mob_control::MobData::Slime(mob_control::SlimeData { size: value.size })
        }
        MobData::Enderman(value) => mob_control::MobData::Enderman(mob_control::EndermanData {
            carried_block_state: value
                .carried_block_state
                .filter(|id| pumpkin_data::BlockStateId::new(*id).is_some()),
            is_screaming: value.is_screaming || value.is_staring,
        }),
        MobData::IronGolem(value) => mob_control::MobData::IronGolem(mob_control::IronGolemData {
            is_player_created: value.is_player_created,
        }),
        MobData::Fox(value) => mob_control::MobData::Fox(mob_control::FoxData {
            is_sitting: value.is_sitting,
            is_sleeping: value.is_sleeping,
            is_crouching: value.is_crouching,
        }),
        MobData::Ageable(value) => {
            let Some(living) = entity.get_living_entity() else {
                return Ok(false);
            };
            let age = if value.is_baby && value.age >= 0 {
                pumpkin_core::entity::ageable::BABY_START_AGE
            } else {
                value.age
            };
            living
                .entity
                .age
                .store(age, std::sync::atomic::Ordering::Relaxed);
            return Ok(true);
        }
        MobData::Zombie(value) => mob_control::MobData::Zombie(mob_control::ZombieData {
            is_baby: value.is_baby,
            can_break_doors: value.can_break_doors,
        }),
        MobData::Shulker(value) => mob_control::MobData::Shulker(mob_control::ShulkerData {
            attached_face: value.attached_face.into(),
            peek_amount: value.peek_amount,
            color: value.color.map(Into::into),
        }),
        MobData::Generic => return Ok(true),
    };
    Ok(mob_control::set_data(entity, current))
}

// The released packet methods never reported encoding errors or queue pressure.
#[expect(
    clippy::unused_async,
    reason = "The released Java send operation was asynchronous"
)]
pub(super) async fn java_send_packet(
    accessor: Store<'_>,
    player: Resource<crate::pumpkin::plugin::player::JavaPlayer>,
    packet: crate::pumpkin::plugin::java_packets::ClientboundPacket,
) -> wasmtime::Result<()> {
    accessor.with(|mut host| {
        crate::pumpkin::plugin::java_clients::Host::send_packet(host.get(), player, packet)
            .map(drop)
    })
}

pub(super) async fn bedrock_send_packet(
    accessor: Store<'_>,
    player: Resource<BedrockPlayer>,
    packet: crate::pumpkin::plugin::bedrock_packets::ClientboundPacket,
) -> wasmtime::Result<()> {
    <HasSelf<PluginHostState> as crate::pumpkin::plugin::bedrock_clients::HostWithStore<
        PluginHostState,
    >>::send_packet(accessor, player, packet)
    .await
    .map(drop)
}

pub(super) fn java_send_raw_packet(
    state: &mut PluginHostState,
    player: Resource<crate::pumpkin::plugin::player::JavaPlayer>,
    id: i32,
    payload: Vec<u8>,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::java_clients::Host::send_raw_packet(state, player, id, payload)
        .map(drop)
}

pub(super) fn java_send_raw_packet_data_unobserved(
    state: &mut PluginHostState,
    player: Resource<crate::pumpkin::plugin::player::JavaPlayer>,
    data: Vec<u8>,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::java_clients::Host::send_unobserved(state, player, data).map(drop)
}

pub(super) fn bedrock_send_raw_packet(
    state: &mut PluginHostState,
    player: Resource<BedrockPlayer>,
    id: u16,
    payload: Vec<u8>,
) -> wasmtime::Result<()> {
    crate::pumpkin::plugin::bedrock_clients::Host::send_raw_packet(state, player, id, payload)
        .map(drop)
}

#[expect(clippy::needless_pass_by_value, reason = "Borrowed WIT receiver")]
pub(super) fn context_server(
    state: &mut PluginHostState,
    context: Resource<crate::pumpkin::plugin::context::Context>,
) -> wasmtime::Result<Resource<crate::server::Server>> {
    let server = state.get(&context)?.core.server.clone();
    state.add(server)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_first_text_does_not_leak_the_second() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let second = state.add(pumpkin_util::text::TextComponent::text("footer"))?;
        let missing = Resource::new_own(u32::MAX);
        assert!(set_tab_list(&mut state, missing, second).is_err());
        assert!(state.resource_table.is_empty());
        Ok(())
    }

    #[test]
    fn unrecognized_legacy_deadlines_remain_permanent() -> wasmtime::Result<()> {
        assert_eq!(legacy_expiry(Some("invalid"), None)?, None);
        assert_eq!(legacy_deadline(Some("invalid"), None), Ok(None));
        Ok(())
    }

    #[test]
    fn failed_conversion_consumes_the_owned_reason() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let options = BanIpOptions {
            reason: Some(state.add(pumpkin_util::text::TextComponent::text("expired"))?),
            source: None,
            expires_at_utc: None,
            duration_seconds: Some(u64::MAX),
            kick_matching_players: false,
            log_to_console: false,
        };
        assert!(ban_ip_options(&mut state, options).is_err());
        assert!(state.resource_table.is_empty());
        Ok(())
    }
}
