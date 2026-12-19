use std::sync::Arc;
use wasmtime::component::Resource;

use crate::pumpkin::plugin::world::{HostMob, Mob as WitMob, PathNodeType as WitPathNodeType};
use crate::{plugin::WasmPlugin, state::PluginHostState};
use pumpkin_core::entity::ai::goal::Goal;
use pumpkin_core::entity::mob::Mob as InternalMob;
use pumpkin_core::server::Server;

#[must_use]
pub const fn from_wit_path_node_type(
    t: WitPathNodeType,
) -> pumpkin_core::entity::ai::pathfinder::node::PathType {
    use pumpkin_core::entity::ai::pathfinder::node::PathType;
    match t {
        WitPathNodeType::Blocked => PathType::Blocked,
        WitPathNodeType::Open => PathType::Open,
        WitPathNodeType::Walkable => PathType::Walkable,
        WitPathNodeType::WalkableDoor => PathType::WalkableDoor,
        WitPathNodeType::Trapdoor => PathType::Trapdoor,
        WitPathNodeType::PowderSnow => PathType::PowderSnow,
        WitPathNodeType::DangerPowderSnow => PathType::DangerPowderSnow,
        WitPathNodeType::Fence => PathType::Fence,
        WitPathNodeType::Lava => PathType::Lava,
        WitPathNodeType::Water => PathType::Water,
        WitPathNodeType::WaterBorder => PathType::WaterBorder,
        WitPathNodeType::Rail => PathType::Rail,
        WitPathNodeType::UnpassableRail => PathType::UnpassableRail,
        WitPathNodeType::DangerFire => PathType::DangerFire,
        WitPathNodeType::DamageFire => PathType::DamageFire,
        WitPathNodeType::DangerOther => PathType::DangerOther,
        WitPathNodeType::DamageOther => PathType::DamageOther,
        WitPathNodeType::DoorOpen => PathType::DoorOpen,
        WitPathNodeType::DoorWoodClosed => PathType::DoorWoodClosed,
        WitPathNodeType::DoorIronClosed => PathType::DoorIronClosed,
        WitPathNodeType::Breach => PathType::Breach,
        WitPathNodeType::Leaves => PathType::Leaves,
        WitPathNodeType::StickyHoney => PathType::StickyHoney,
        WitPathNodeType::Cocoa => PathType::Cocoa,
        WitPathNodeType::DamageCautious => PathType::DamageCautious,
        WitPathNodeType::DangerTrapdoor => PathType::DangerTrapdoor,
    }
}

pub struct CustomWasmGoal {
    pub plugin: Arc<WasmPlugin>,
    pub goal_id: u32,
}

fn current_mob_entity(mob: &dyn InternalMob) -> Option<Arc<dyn pumpkin_core::entity::EntityBase>> {
    let entity = mob.get_entity();
    entity.world.load().get_entity_by_id(entity.entity_id)
}

#[derive(Clone, Copy)]
enum GoalCall {
    Start,
    Tick,
    Stop,
}

impl CustomWasmGoal {
    fn invoke(&self, mob: &dyn InternalMob, call: GoalCall) {
        let Some(entity) = current_mob_entity(mob) else {
            return;
        };
        let world = entity.get_entity().world.load();
        let Some(server) = world.server.upgrade() else {
            return;
        };
        let plugin = self.plugin.clone();
        let goal_id = self.goal_id;
        let run = async move {
            let plugin_for_call = Arc::clone(&plugin);
            if let Err(error) = plugin
                .store
                .call_guest(move |mut guest| {
                    Box::pin(async move {
                        let (server_resource, entity_resource) = guest.with(|mut store| {
                            let server = store.data_mut().server.clone().ok_or_else(|| {
                                wasmtime::Error::msg("Wasm plugin server is not available")
                            })?;
                            let server_resource = store.data_mut().add(server)?;
                            let server_rep = server_resource.rep();
                            let entity_resource = match store.data_mut().add(entity) {
                                Ok(resource) => resource,
                                Err(error) => {
                                    let _ = store.data_mut().resource_table.delete::<Arc<Server>>(
                                        wasmtime::component::Resource::new_own(server_rep),
                                    );
                                    return Err(error);
                                }
                            };
                            Ok::<_, wasmtime::Error>((server_resource, entity_resource))
                        })?;
                        let instance = plugin_for_call.instance::<crate::Plugin>();
                        match call {
                            GoalCall::Start => {
                                instance
                                    .call_handle_ai_goal_start(
                                        &mut guest,
                                        goal_id,
                                        server_resource,
                                        entity_resource,
                                    )
                                    .await
                            }
                            GoalCall::Tick => {
                                instance
                                    .call_handle_ai_goal_tick(
                                        &mut guest,
                                        goal_id,
                                        server_resource,
                                        entity_resource,
                                    )
                                    .await
                            }
                            GoalCall::Stop => {
                                instance
                                    .call_handle_ai_goal_stop(
                                        &mut guest,
                                        goal_id,
                                        server_resource,
                                        entity_resource,
                                    )
                                    .await
                            }
                        }
                    })
                })
                .await
            {
                tracing::error!(goal_id, %error, "Wasm AI goal callback failed");
            }
        };

        if tokio::runtime::Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| server.runtime.block_on(run));
        } else {
            server.runtime.block_on(run);
        }
    }
}

impl Goal for CustomWasmGoal {
    fn can_start(&mut self, _mob: &dyn InternalMob) -> bool {
        false
    }

    fn should_continue(&mut self, _mob: &dyn InternalMob) -> bool {
        false
    }

    fn start(&mut self, mob: &dyn InternalMob) {
        self.invoke(mob, GoalCall::Start);
    }

    fn tick(&mut self, mob: &dyn InternalMob) {
        self.invoke(mob, GoalCall::Tick);
    }

    fn stop(&mut self, mob: &dyn InternalMob) {
        self.invoke(mob, GoalCall::Stop);
    }
}

impl HostMob for PluginHostState {
    fn add_custom_ai_goal(
        &mut self,
        this: Resource<WitMob>,
        priority: u8,
        goal_id: u32,
    ) -> wasmtime::Result<()> {
        let Some(plugin) = self.plugin.as_ref().and_then(std::sync::Weak::upgrade) else {
            return Err(wasmtime::Error::msg("Plugin not active"));
        };
        let entity = self.get(&this)?;
        if let Some(mob) = entity.get_mob() {
            let mob_entity = mob.get_mob_entity();
            mob_entity.add_goal(priority, CustomWasmGoal { plugin, goal_id });
        }
        Ok(())
    }

    fn drop(&mut self, rep: Resource<WitMob>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl From<WitPathNodeType> for pumpkin_core::entity::ai::pathfinder::node::PathType {
    fn from(kind: WitPathNodeType) -> Self {
        from_wit_path_node_type(kind)
    }
}
