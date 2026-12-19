//! Plugin functions for datapack-defined `GameTest` instances.
use crate::{HostContext, HostResult};
use pumpkin_core::server::Server;
use pumpkin_data::BlockStateId;
use pumpkin_gametest::GameTestContext;
use pumpkin_macros::api;
use std::sync::{Arc, Weak};

#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;

#[api(import = "gametest", name = "async-test-callback-id")]
pub type AsyncTestCallbackId = u32;

pub trait TestOwner: Send + Sync {
    fn register(
        self: Arc<Self>,
        server: &Arc<Server>,
        id: String,
        callback: u32,
    ) -> Result<(), String>;
}

/// Registers a function under the plugin's namespace for the lifetime of this plugin.
/// The datapack test instance selects its structure, rotations and timeout.
#[api]
pub fn register_function(
    ctx: &HostContext<'_>,
    path: &str,
    callback: AsyncTestCallbackId,
) -> HostResult<Result<(), String>> {
    let owner = ctx
        .tests
        .as_ref()
        .and_then(Weak::upgrade)
        .ok_or("Plugin not active")?;
    let name = ctx.name.ok_or("Missing plugin name")?.to_ascii_lowercase();
    if !valid_name(&name) || !path.split('/').all(valid_name) {
        return Ok(Err("Invalid GameTest function identifier".into()));
    }
    Ok(owner.register(ctx.require_server()?, format!("{name}:{path}"), callback))
}

fn valid_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.')
        })
}

/// A handle must not prolong the lifetime of a completed test or its world.
#[repr(transparent)]
#[derive(ref_cast::RefCast)]
pub struct Test(pub Weak<GameTestContext>);

impl<'a> From<&'a Weak<GameTestContext>> for &'a Test {
    fn from(value: &'a Weak<GameTestContext>) -> Self {
        ref_cast::RefCast::ref_cast(value)
    }
}

impl Test {
    // Bound the offsets before rotation, including on error paths.
    fn at(&self, pos: &BlockPos) -> HostResult<Arc<GameTestContext>> {
        let test = self.active()?;
        let [width, height, depth] = test.placement().source_size();
        if !(0..width).contains(&pos.0.x)
            || !(0..height).contains(&pos.0.y)
            || !(0..depth).contains(&pos.0.z)
        {
            return Err("Position outside the GameTest structure");
        }
        Ok(test)
    }

    fn active(&self) -> HostResult<Arc<GameTestContext>> {
        self.0.upgrade().ok_or("GameTest callback has finished")
    }
}

#[api(resource = "test", mapped)]
impl Test {
    /// Returns the test tick at which the function was invoked.
    pub fn tick(&self) -> HostResult<u32> {
        Ok(self.active()?.tick())
    }

    /// Returns the time limit supplied by the datapack test instance.
    pub fn tick_limit(&self) -> HostResult<u32> {
        Ok(self.active()?.max_ticks())
    }

    /// Transforms a structure-relative position using this run's rotation.
    pub fn absolute_position(&self, pos: BlockPos) -> HostResult<BlockPos> {
        Ok(self.at(&pos)?.absolute_pos(&pos))
    }

    /// Reads the block state at a structure-relative position.
    pub async fn state_at(&self, pos: BlockPos) -> HostResult<u16> {
        Ok(self.at(&pos)?.block_state_id(&pos).await.as_u16())
    }

    /// Places a state inside the test structure and notifies neighboring blocks.
    pub async fn set_state(&self, pos: BlockPos, state: u16) -> HostResult<Result<(), String>> {
        let test = self.at(&pos)?;
        let Some(id) = BlockStateId::new(state) else {
            return Ok(Err("Unknown block state".into()));
        };
        Ok(test.set_block(&pos, id).await.map_err(|e| e.to_string()))
    }

    /// Records a failure at a structure-relative position. Returning cannot undo the failure.
    pub fn fail_at(&self, pos: BlockPos, message: String) -> HostResult<()> {
        self.at(&pos)?.fail_at(&pos, message);
        Ok(())
    }
}
