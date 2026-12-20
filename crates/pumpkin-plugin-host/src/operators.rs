use crate::{HostContext, HostResult, permission::PermissionLevel, uuid::Uuid};
use pumpkin_config::op::Op;
use pumpkin_core::data::{SaveJSONConfiguration, op::OperatorConfig};
use pumpkin_core::server::Server;
use pumpkin_macros::api;
use pumpkin_util::PermissionLvl;
use std::sync::{PoisonError, RwLockReadGuard};

pub const API_SINCE: &str = "0.3.0";

/// An operator entry in the server configuration.
#[api]
pub struct OpEntry {
    pub uuid: Uuid,
    pub name: String,
    pub level: PermissionLevel,
    pub bypasses_player_limit: bool,
}

impl From<&Op> for OpEntry {
    fn from(entry: &Op) -> Self {
        Self {
            uuid: entry.uuid.into(),
            name: entry.name.clone(),
            level: entry.level.into(),
            bypasses_player_limit: entry.bypasses_player_limit,
        }
    }
}

fn operators<'a>(ctx: &HostContext<'a>) -> HostResult<RwLockReadGuard<'a, OperatorConfig>> {
    Ok(ctx
        .require_server()?
        .data
        .operator_config
        .read()
        .unwrap_or_else(PoisonError::into_inner))
}

/// Checks if a player UUID is currently an operator.
#[api]
pub fn is_op(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    Ok(operators(ctx)?.get_entry(&id.into()).is_some())
}

/// Retrieves the operator entry for a player UUID, if present.
#[api]
pub fn get_op(ctx: &HostContext<'_>, id: Uuid) -> HostResult<Option<OpEntry>> {
    Ok(operators(ctx)?.get_entry(&id.into()).map(OpEntry::from))
}

/// Returns zero for a player without an operator entry.
#[api]
pub fn get_permission_level(ctx: &HostContext<'_>, id: Uuid) -> HostResult<PermissionLevel> {
    Ok(operators(ctx)?
        .get_entry(&id.into())
        .map_or(PermissionLevel::Zero, |entry| entry.level.into()))
}

/// Returns all operator entries on the server.
#[api]
pub fn list_ops(ctx: &HostContext<'_>) -> HostResult<Vec<OpEntry>> {
    Ok(operators(ctx)?.ops.iter().map(OpEntry::from).collect())
}

fn update_online(server: &std::sync::Arc<Server>, uuid: uuid::Uuid, level: PermissionLvl) {
    if let Some(player) = server.get_player_by_uuid(uuid) {
        let dispatcher = server.command_dispatcher.load();
        player.set_permission_lvl(server, level, &dispatcher);
    }
}

/// Grants operator status or updates the existing entry for a player UUID.
#[api(blocking)]
pub fn op_player(
    ctx: &HostContext<'_>,
    name: String,
    id: Uuid,
    level: PermissionLevel,
    bypasses_player_limit: bool,
) -> HostResult<()> {
    let server = ctx.require_server()?;
    let uuid = id.into();
    let level = level.into();
    let mut config = server
        .data
        .operator_config
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let entry = Op::new(uuid, name, level, bypasses_player_limit);
    if let Some(slot) = config.ops.iter_mut().find(|op| op.uuid == uuid) {
        *slot = entry;
    } else {
        config.ops.push(entry);
    }
    config.save();
    drop(config);
    update_online(server, uuid, level);
    Ok(())
}

/// Revokes operator status and returns whether the player was an operator.
#[api(blocking)]
pub fn deop_player(ctx: &HostContext<'_>, id: Uuid) -> HostResult<bool> {
    let server = ctx.require_server()?;
    let uuid = uuid::Uuid::from(id);
    let mut config = server
        .data
        .operator_config
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let Some(index) = config.ops.iter().position(|entry| entry.uuid == uuid) else {
        return Ok(false);
    };
    config.ops.remove(index);
    config.save();
    drop(config);
    update_online(server, uuid, PermissionLvl::Zero);
    Ok(true)
}
