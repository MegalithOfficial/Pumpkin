use crate::{HostContext, HostResult, entity_state, uuid::Uuid};
use pumpkin_core::entity::{
    ai::pathfinder::{Navigator, NavigatorGoal},
    mob::{Mob as InternalMob, cube_mob::CubeMob, neutral::NeutralMob},
    passive::tamable::TamableAnimal,
};
use pumpkin_macros::api;
use std::sync::{Arc, MutexGuard, Weak, atomic::Ordering};

#[api(resource = "world")]
pub type Mob = crate::display::Entity;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type LivingEntity = crate::display::Entity;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;
#[api(import = "world", name = "path-node-type")]
pub type PathNodeType = pumpkin_core::entity::ai::pathfinder::node::PathType;

fn internal(entity: &Mob) -> HostResult<&dyn InternalMob> {
    entity.get_mob().ok_or("Expected a mob")
}
fn navigator(mob: &dyn InternalMob) -> MutexGuard<'_, Navigator> {
    mob.get_mob_entity()
        .navigator
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Returns an independent handle to the base entity.
#[api(resource_method)]
#[must_use]
pub fn as_entity(mob: &Mob) -> Entity {
    mob.clone()
}

/// Returns an independent handle to this mob's living view.
#[api(resource_method)]
#[must_use]
pub fn as_living(mob: &Mob) -> LivingEntity {
    mob.clone()
}

/// Built-in behaviors that can be registered on a mob. Movement speeds are multipliers.
#[api(owner = "world")]
#[derive(Clone, Copy)]
pub enum BuiltinAiGoal {
    Swim,
    WanderAround(f32),
    MeleeAttack(f32),
    LookAround,
    EscapeDanger(f32),
}

/// Adds a goal to the mob's selector. Lower priority numbers take precedence for conflicting controls.
#[api(resource_method)]
pub fn add_ai_goal(mob: &Mob, priority: u8, goal: BuiltinAiGoal) -> HostResult<()> {
    use pumpkin_core::entity::ai::goal::{
        escape_danger::EscapeDangerGoal, look_around::RandomLookAroundGoal,
        melee_attack::MeleeAttackGoal, swim::SwimGoal, wander_around::WanderAroundGoal,
    };

    let mob = internal(mob)?.get_mob_entity();
    match goal {
        BuiltinAiGoal::Swim => mob.add_goal(priority, SwimGoal::default()),
        BuiltinAiGoal::WanderAround(speed) => {
            mob.add_goal(priority, WanderAroundGoal::new(f64::from(speed)));
        }
        BuiltinAiGoal::MeleeAttack(speed) => {
            mob.add_goal(priority, MeleeAttackGoal::new(f64::from(speed), false));
        }
        BuiltinAiGoal::LookAround => mob.add_goal(priority, RandomLookAroundGoal::default()),
        BuiltinAiGoal::EscapeDanger(speed) => mob
            .goals_selector
            .add_goal(priority, EscapeDangerGoal::new(f64::from(speed))),
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub enum GoalCall {
    CanStart,
    ShouldContinue,
    Start,
    Tick,
    Stop,
}

pub trait GoalCallbacks: Send + Sync {
    /// Predicates return the guest's decision. Lifecycle hooks ignore the result.
    fn invoke_goal(self: Arc<Self>, entity: Entity, goal_id: u32, call: GoalCall) -> bool;
}

struct PluginGoal {
    callbacks: Weak<dyn GoalCallbacks>,
    // A selector belongs to its mob. Retaining either the mob or the plugin
    // here would keep it alive after despawn or unload.
    entity: Weak<dyn pumpkin_core::entity::EntityBase>,
    goal_id: u32,
}

impl PluginGoal {
    fn invoke(&self, call: GoalCall) -> bool {
        let (Some(plugin), Some(entity)) = (self.callbacks.upgrade(), self.entity.upgrade()) else {
            return false;
        };
        plugin.invoke_goal(entity, self.goal_id, call)
    }
}

impl pumpkin_core::entity::ai::goal::Goal for PluginGoal {
    fn can_start(&mut self, _: &dyn InternalMob) -> bool {
        self.invoke(GoalCall::CanStart)
    }

    fn should_continue(&mut self, _: &dyn InternalMob) -> bool {
        self.invoke(GoalCall::ShouldContinue)
    }

    fn start(&mut self, _: &dyn InternalMob) {
        self.invoke(GoalCall::Start);
    }

    fn tick(&mut self, _: &dyn InternalMob) {
        self.invoke(GoalCall::Tick);
    }

    fn stop(&mut self, _: &dyn InternalMob) {
        self.invoke(GoalCall::Stop);
    }
}

/// Attaches a goal registered by the calling plugin to this mob.
/// The mob waits for each callback during its tick. A callback must not wait
/// for a future tick to complete.
#[api(resource_method)]
pub fn add_custom_ai_goal(
    ctx: &HostContext<'_>,
    mob: &Mob,
    priority: u8,
    goal_id: u32,
) -> HostResult<()> {
    let callbacks = ctx
        .goal_callbacks
        .as_ref()
        .and_then(Weak::upgrade)
        .ok_or("Plugin not active")?;
    internal(mob)?.get_mob_entity().add_goal(
        priority,
        PluginGoal {
            callbacks: Arc::downgrade(&callbacks),
            entity: Arc::downgrade(mob),
            goal_id,
        },
    );
    Ok(())
}

/// Clears the registered goals, stopping any goals currently running.
#[api(blocking, resource_method)]
pub fn clear_ai_goals(mob: &Mob) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity().clear_ai_goals(mob);
    Ok(())
}

/// Changes the mob's no-AI flag without deleting its goals.
#[api(resource_method)]
pub fn set_ai_disabled(mob: &Mob, disabled: bool) -> HostResult<()> {
    internal(mob)?.get_mob_entity().set_no_ai(disabled);
    Ok(())
}

/// Returns whether AI is disabled for this mob.
#[api(resource_method)]
pub fn is_ai_disabled(mob: &Mob) -> HostResult<bool> {
    Ok(internal(mob)?.get_mob_entity().is_no_ai())
}

/// Assigns a combat target. Omit the target to clear it. Both handles remain usable.
#[api(resource_method)]
pub fn set_target(mob: &Mob, target: Option<&Entity>) -> HostResult<()> {
    internal(mob)?.get_mob_entity().set_target(target.cloned());
    Ok(())
}

/// Returns a new handle to the current target if it is still available.
#[api(resource_method)]
pub fn target(mob: &Mob) -> HostResult<Option<Entity>> {
    Ok(internal(mob)?.get_mob_entity().get_target())
}

/// Starts navigation to a fixed position. This does not guarantee a route exists.
#[api(resource_method)]
pub fn navigate_to(mob: &Mob, pos: Position, speed: f64) -> HostResult<()> {
    navigator(internal(mob)?).set_progress(NavigatorGoal::new(
        entity_state::get_position(mob),
        pos,
        speed,
    ));
    Ok(())
}

/// Faces the target and navigates to a snapshot of its position. This does not track later movement.
#[api(resource_method)]
pub fn navigate_to_entity(mob: &Mob, target: &Entity, speed: f64) -> HostResult<()> {
    navigate_to(mob, entity_state::get_position(target), speed)?;
    look_at_entity(mob, target)
}

/// Cancels the current navigation goal.
#[api(resource_method)]
pub fn stop_navigation(mob: &Mob) -> HostResult<()> {
    navigator(internal(mob)?).stop();
    Ok(())
}

/// Returns false when navigation is idle, including after cancellation.
#[api(resource_method)]
pub fn is_navigating(mob: &Mob) -> HostResult<bool> {
    Ok(!navigator(internal(mob)?).is_idle())
}

/// Changes the movement speed requested by the navigator.
#[api(resource_method)]
pub fn set_navigation_speed(mob: &Mob, speed: f64) -> HostResult<()> {
    navigator(internal(mob)?).set_speed(speed);
    Ok(())
}

/// Checks reachability within the supplied distance without starting navigation.
#[api(resource_method)]
pub fn can_reach(mob: &Mob, pos: Position, max_distance: f32) -> HostResult<bool> {
    let mob = internal(mob)?;
    Ok(navigator(mob).can_reach_within(&mob.get_mob_entity().living_entity, pos, max_distance))
}

/// Sets this mob's traversal penalty for one path node type.
#[api(resource_method)]
pub fn set_pathfinding_malus(mob: &Mob, node_type: PathNodeType, malus: f32) -> HostResult<()> {
    navigator(internal(mob)?).set_pathfinding_malus(node_type, malus);
    Ok(())
}

/// Reads the traversal penalty for a path node type.
#[api(resource_method)]
pub fn pathfinding_malus(mob: &Mob, node_type: PathNodeType) -> HostResult<f32> {
    Ok(navigator(internal(mob)?).get_pathfinding_malus(node_type))
}

/// Directs the mob's look control toward a position without moving it.
#[api(resource_method)]
pub fn look_at(mob: &Mob, pos: Position) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity()
        .look_control
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .look_at(mob, pos.x, pos.y, pos.z);
    Ok(())
}

/// Directs the mob's look control toward an entity without consuming its handle.
#[api(resource_method)]
pub fn look_at_entity(mob: &Mob, target: &Entity) -> HostResult<()> {
    let mob = internal(mob)?;
    mob.get_mob_entity()
        .look_control
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .look_at_entity(mob, target);
    Ok(())
}

#[api(import = "common", name = "dye-color")]
pub type DyeColor = crate::block_entity::DyeColor;
#[api(import = "world")]
pub type BlockDirection = pumpkin_data::BlockDirection;
#[api(import = "world")]
pub type VillagerProfession = pumpkin_data::villager::VillagerProfession;

#[api(owner = "world")]
pub struct SheepData {
    pub color: DyeColor,
    pub is_sheared: bool,
}

#[api(owner = "world")]
pub struct WolfData {
    pub is_tamed: bool,
    pub owner: Option<Uuid>,
    pub is_sitting: bool,
    pub collar_color: DyeColor,
    /// Read-only snapshot. Updating this record does not change this value.
    pub is_angry: bool,
}

#[api(owner = "world")]
pub struct CatData {
    pub is_tamed: bool,
    pub owner: Option<Uuid>,
    pub is_sitting: bool,
    pub collar_color: DyeColor,
}

#[api(owner = "world")]
pub struct VillagerData {
    pub profession: VillagerProfession,
    pub level: u8,
    pub experience: u32,
}

#[api(owner = "world")]
pub struct CreeperData {
    pub is_powered: bool,
    pub fuse: i32,
    pub is_ignited: bool,
    pub explosion_radius: u8,
}

#[api(owner = "world")]
pub struct SlimeData {
    pub size: i32,
}

#[api(owner = "world")]
pub struct EndermanData {
    pub carried_block_state: Option<u16>,
    pub is_screaming: bool,
}

#[api(owner = "world")]
pub struct IronGolemData {
    pub is_player_created: bool,
}

#[api(owner = "world")]
pub struct FoxData {
    pub is_sitting: bool,
    pub is_sleeping: bool,
    pub is_crouching: bool,
}

#[api(owner = "world")]
pub struct AgeableData {
    pub is_baby: bool,
    pub age: i32,
    /// Read-only snapshot. Updating this record does not change this value.
    pub in_love_ticks: i32,
}

#[api(owner = "world")]
pub struct ZombieData {
    pub is_baby: bool,
    pub can_break_doors: bool,
}

#[api(owner = "world")]
pub struct ShulkerData {
    pub attached_face: BlockDirection,
    pub peek_amount: u8,
    pub color: Option<DyeColor>,
}

/// A snapshot of the mob's supported species-specific state.
#[api(owner = "world")]
pub enum MobData {
    Sheep(SheepData),
    Wolf(WolfData),
    Cat(CatData),
    Villager(VillagerData),
    Creeper(CreeperData),
    Slime(SlimeData),
    Enderman(EndermanData),
    IronGolem(IronGolemData),
    Fox(FoxData),
    Ageable(AgeableData),
    Zombie(ZombieData),
    Shulker(ShulkerData),
    Generic,
}

fn dye(id: u8) -> DyeColor {
    DyeColor::by_id(id).unwrap_or(DyeColor::Black)
}

/// Reads specialized state, falling back to age data only for ageable mobs.
#[api(resource_method, name = "mob-data")]
#[must_use]
pub fn data(entity: &Mob) -> MobData {
    let any = entity.cast_any();

    if let Some(sheep) = any.downcast_ref::<pumpkin_core::entity::passive::sheep::SheepEntity>() {
        return MobData::Sheep(SheepData {
            color: dye(sheep.get_color()),
            is_sheared: sheep.is_sheared(),
        });
    }

    if let Some(wolf) = any.downcast_ref::<pumpkin_core::entity::passive::wolf::WolfEntity>() {
        return MobData::Wolf(WolfData {
            is_tamed: wolf.is_tame(),
            owner: wolf.get_owner().map(Into::into),
            is_sitting: wolf.is_in_sitting_pose(),
            collar_color: dye(wolf.get_collar_color()),
            is_angry: wolf.is_angry(),
        });
    }

    if let Some(cat) = any.downcast_ref::<pumpkin_core::entity::passive::cat::CatEntity>() {
        return MobData::Cat(CatData {
            is_tamed: cat.is_tame(),
            owner: cat.get_owner().map(Into::into),
            is_sitting: cat.is_in_sitting_pose(),
            collar_color: dye(cat.get_collar_color()),
        });
    }

    if let Some(villager) =
        any.downcast_ref::<pumpkin_core::entity::passive::villager::VillagerEntity>()
    {
        let data = *villager
            .villager_data
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return MobData::Villager(VillagerData {
            profession: data.profession_enum(),
            level: u8::try_from(data.level.0.max(0)).unwrap_or(u8::MAX),
            experience: villager.xp.load(Ordering::Relaxed).max(0).cast_unsigned(),
        });
    }

    if let Some(creeper) = any.downcast_ref::<pumpkin_core::entity::mob::creeper::CreeperEntity>() {
        return MobData::Creeper(CreeperData {
            is_powered: creeper.is_charged(),
            fuse: creeper.get_fuse(),
            is_ignited: creeper.is_ignited(),
            explosion_radius: u8::try_from(creeper.get_explosion_radius().max(0))
                .unwrap_or(u8::MAX),
        });
    }

    if let Some(slime) = any.downcast_ref::<pumpkin_core::entity::mob::slime::SlimeEntity>() {
        return MobData::Slime(SlimeData {
            size: slime.get_size(),
        });
    }

    if let Some(enderman) =
        any.downcast_ref::<pumpkin_core::entity::mob::enderman::EndermanEntity>()
    {
        return MobData::Enderman(EndermanData {
            carried_block_state: enderman
                .get_carried_block()
                .map(pumpkin_data::BlockStateId::as_u16),
            is_screaming: enderman.is_creepy(),
        });
    }

    if let Some(iron_golem) =
        any.downcast_ref::<pumpkin_core::entity::passive::iron_golem::IronGolemEntity>()
    {
        return MobData::IronGolem(IronGolemData {
            is_player_created: iron_golem.is_player_created(),
        });
    }

    if let Some(fox) = any.downcast_ref::<pumpkin_core::entity::passive::fox::FoxEntity>() {
        return MobData::Fox(FoxData {
            is_sitting: fox.is_sitting(),
            is_sleeping: fox.is_sleeping(),
            is_crouching: fox.is_crouching(),
        });
    }

    if let Some(shulker) = any.downcast_ref::<pumpkin_core::entity::mob::shulker::ShulkerEntity>() {
        return MobData::Shulker(ShulkerData {
            attached_face: shulker.get_attach_face(),
            peek_amount: shulker.get_raw_peek(),
            color: shulker.get_color().map(dye),
        });
    }

    if let Some(zombie) =
        any.downcast_ref::<pumpkin_core::entity::mob::zombie::zombie::ZombieEntity>()
    {
        return MobData::Zombie(ZombieData {
            is_baby: zombie.is_baby(),
            can_break_doors: zombie.can_break_doors(),
        });
    }

    if let Some(mob) = entity.get_mob()
        && let Some(ageable) = mob.as_ageable()
    {
        return MobData::Ageable(AgeableData {
            age: ageable.get_age(),
            is_baby: ageable.is_baby(),
            in_love_ticks: mob.get_mob_entity().love_ticks.load(Ordering::Relaxed),
        });
    }
    MobData::Generic
}

/// Updates matching species data. Invalid block IDs and out-of-range experience
/// return false without changing the mob. Read-only fields are ignored.
#[api(resource_method, name = "set-mob-data")]
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "Each species has distinct state mutations"
)]
pub fn set_data(entity: &Mob, data: MobData) -> bool {
    let any = entity.cast_any();
    match data {
        MobData::Sheep(sheep_data) => {
            if let Some(sheep) =
                any.downcast_ref::<pumpkin_core::entity::passive::sheep::SheepEntity>()
            {
                sheep.set_color(sheep_data.color.id());
                sheep.set_sheared(sheep_data.is_sheared);
                return true;
            }
        }
        MobData::Wolf(wolf_data) => {
            if let Some(wolf) =
                any.downcast_ref::<pumpkin_core::entity::passive::wolf::WolfEntity>()
            {
                wolf.set_tame(wolf_data.is_tamed);
                wolf.set_owner(wolf_data.owner.map(Into::into));
                wolf.set_ordered_to_sit(wolf_data.is_sitting);
                wolf.set_in_sitting_pose(wolf_data.is_sitting);
                wolf.set_collar_color(wolf_data.collar_color.id());
                return true;
            }
        }
        MobData::Cat(cat_data) => {
            if let Some(cat) = any.downcast_ref::<pumpkin_core::entity::passive::cat::CatEntity>() {
                cat.set_tame(cat_data.is_tamed);
                cat.set_owner(cat_data.owner.map(Into::into));
                cat.set_ordered_to_sit(cat_data.is_sitting);
                cat.set_in_sitting_pose(cat_data.is_sitting);
                cat.set_collar_color(cat_data.collar_color.id());
                return true;
            }
        }
        MobData::Villager(villager_data) => {
            if let Some(villager) =
                any.downcast_ref::<pumpkin_core::entity::passive::villager::VillagerEntity>()
            {
                if !(1..=5).contains(&villager_data.level) {
                    return false;
                }
                let Ok(xp) = i32::try_from(villager_data.experience) else {
                    return false;
                };
                let mut vdata = *villager
                    .villager_data
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                vdata.profession = (villager_data.profession as i32).into();
                vdata.level = i32::from(villager_data.level).into();
                villager.xp.store(xp, Ordering::Relaxed);
                villager.set_villager_data(vdata);
                return true;
            }
        }
        MobData::Creeper(creeper_data) => {
            if let Some(creeper) =
                any.downcast_ref::<pumpkin_core::entity::mob::creeper::CreeperEntity>()
            {
                creeper.set_charged(creeper_data.is_powered);
                creeper.set_fuse(creeper_data.fuse);
                creeper.set_ignited(creeper_data.is_ignited);
                creeper.set_explosion_radius(i32::from(creeper_data.explosion_radius));
                return true;
            }
        }
        MobData::Slime(slime_data) => {
            if let Some(slime) = any.downcast_ref::<pumpkin_core::entity::mob::slime::SlimeEntity>()
            {
                slime.set_size(slime_data.size, false);
                return true;
            }
        }
        MobData::Enderman(enderman_data) => {
            if let Some(enderman) =
                any.downcast_ref::<pumpkin_core::entity::mob::enderman::EndermanEntity>()
            {
                let block = match enderman_data.carried_block_state {
                    Some(id) => {
                        let Some(block) = pumpkin_data::BlockStateId::new(id) else {
                            return false;
                        };
                        Some(block)
                    }
                    None => None,
                };
                enderman.set_carried_block(block);
                enderman.set_creepy(enderman_data.is_screaming);
                return true;
            }
        }
        MobData::IronGolem(iron_golem_data) => {
            if let Some(iron_golem) =
                any.downcast_ref::<pumpkin_core::entity::passive::iron_golem::IronGolemEntity>()
            {
                iron_golem.set_player_created(iron_golem_data.is_player_created);
                return true;
            }
        }
        MobData::Fox(fox_data) => {
            if let Some(fox) = any.downcast_ref::<pumpkin_core::entity::passive::fox::FoxEntity>() {
                fox.set_sitting(fox_data.is_sitting);
                fox.set_sleeping(fox_data.is_sleeping);
                fox.set_crouching(fox_data.is_crouching);
                return true;
            }
        }
        MobData::Shulker(shulker_data) => {
            if let Some(shulker) =
                any.downcast_ref::<pumpkin_core::entity::mob::shulker::ShulkerEntity>()
            {
                shulker.set_attach_face(shulker_data.attached_face);
                shulker.set_raw_peek(shulker_data.peek_amount);
                shulker.set_color(shulker_data.color.map(|color| color.id()));
                return true;
            }
        }
        MobData::Zombie(zombie_data) => {
            if let Some(zombie) =
                any.downcast_ref::<pumpkin_core::entity::mob::zombie::zombie::ZombieEntity>()
            {
                zombie.set_baby(zombie_data.is_baby);
                zombie.set_can_break_doors(zombie_data.can_break_doors);
                return true;
            }
        }

        MobData::Ageable(data) => {
            if let Some(ageable) = entity.get_mob().and_then(InternalMob::as_ageable) {
                if (data.is_baby || data.age < 0) && !ageable.can_be_a_baby() {
                    return false;
                }
                if data.is_baby && data.age >= 0 {
                    ageable.set_baby(true);
                } else {
                    ageable.set_age(data.age);
                }
                return true;
            }
        }
        MobData::Generic => return false,
    }
    false
}
