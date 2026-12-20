use pumpkin_core::server::Server;
use std::sync::Arc;

pub mod advancement;
pub mod args;
pub mod bans;
pub mod bedrock_clients;
pub mod biome_registry;
pub mod block_entity;
pub mod blocks;
pub mod boss_bar;
pub mod chunks;
pub mod command;
pub mod context;
pub mod datapack;
pub mod display;
pub mod enchantments;
pub mod entity_movement;
pub mod entity_queries;
pub mod entity_state;
pub mod event_types;
pub mod gametest;
pub mod gui;
pub mod i18n;
pub mod inventory;
pub mod ipc;
pub mod item_stack;
pub mod java_clients;
pub mod living;
pub mod logging;
pub mod messages;
pub mod mob_control;
pub mod operators;
pub mod permission;
pub mod player_effects;
pub mod players;
pub mod recipe;
pub mod scheduler;
pub mod scoreboard;
pub mod server_control;
pub mod server_status;
pub mod tags;
pub mod terrain;
pub mod text;
pub mod uuid;
pub mod weather;
pub mod whitelist;
pub mod world;
pub mod world_block_entities;
pub mod world_blocks;
pub mod world_effects;
pub mod world_generation;
pub mod world_queries;
pub mod world_spawns;
pub mod worlds;

/// Failure to access the host traps the call. Guest-visible errors stay inside the result.
pub type HostResult<T, E = &'static str> = Result<T, E>;

pub struct HostContext<'a> {
    pub server: Option<&'a Arc<Server>>,
    pub name: Option<&'a str>,
    pub goal_callbacks: Option<std::sync::Weak<dyn mob_control::GoalCallbacks>>,
    pub tests: Option<std::sync::Weak<dyn gametest::TestOwner>>,
    pub commands: Option<std::sync::Weak<dyn command::CommandCallbacks>>,
    pub generators: Option<std::sync::Weak<dyn world_generation::GeneratorBackend>>,
    pub plugin_context: Option<&'a std::sync::Weak<pumpkin_core::plugin::Context>>,
    pub task_owner: Option<std::sync::Weak<dyn scheduler::TaskOwner>>,
    pub permissions: &'a [String],
}

impl<'a> HostContext<'a> {
    pub fn require_server(&self) -> HostResult<&'a Arc<Server>> {
        self.server.ok_or("Server not available")
    }
}
