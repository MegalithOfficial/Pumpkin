use std::sync::Arc;

use crate::plugin::WasmPlugin;
use crate::pumpkin::plugin::world::PathNodeType as WitPathNodeType;
use pumpkin_plugin_host::mob_control::{Entity, GoalCall, GoalCallbacks};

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

impl GoalCallbacks for WasmPlugin {
    fn invoke_goal(self: Arc<Self>, entity: Entity, goal_id: u32, call: GoalCall) -> bool {
        let Some(server) = entity.get_entity().world.load().server.upgrade() else {
            return false;
        };
        let plugin = self;
        let run = async move {
            let plugin_for_call = Arc::clone(&plugin);
            match plugin
                .store
                .call_guest(move |mut guest| {
                    Box::pin(async move {
                        let instance = plugin_for_call.instance::<crate::Plugin>();
                        let (server_resource, entity_resource) = guest.with(|mut store| {
                            let state = store.data_mut();
                            let server = if instance.needs_server_handle() {
                                let server = state.server.clone().ok_or_else(|| {
                                    wasmtime::Error::msg("Wasm plugin server is not available")
                                })?;
                                Some(state.add(server)?)
                            } else {
                                None
                            };
                            match state.add(entity) {
                                Ok(entity) => Ok((server, entity)),
                                Err(error) => {
                                    if let Some(server) = server {
                                        state.discard(server);
                                    }
                                    Err(error)
                                }
                            }
                        })?;
                        instance
                            .call_ai_goal(
                                &mut guest,
                                call,
                                goal_id,
                                server_resource,
                                entity_resource,
                            )
                            .await
                    })
                })
                .await
            {
                Ok(result) => result,
                Err(error) => {
                    tracing::error!(goal_id, %error, "Wasm AI goal callback failed");
                    false
                }
            }
        };

        match tokio::runtime::Handle::try_current() {
            Ok(handle) if handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread => {
                tokio::task::block_in_place(|| server.runtime.block_on(run))
            }
            // A single-threaded executor cannot drive the guest while waiting on itself.
            Ok(_) => false,
            Err(_) => server.runtime.block_on(run),
        }
    }
}

impl From<WitPathNodeType> for pumpkin_core::entity::ai::pathfinder::node::PathType {
    fn from(kind: WitPathNodeType) -> Self {
        from_wit_path_node_type(kind)
    }
}
