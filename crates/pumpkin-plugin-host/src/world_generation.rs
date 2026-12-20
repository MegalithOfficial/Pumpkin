use crate::{HostContext, HostResult};
use pumpkin_core::plugin::Context;
use pumpkin_macros::api;
use pumpkin_world::generation::generator::{
    CustomChunkGenerator, HybridChunkGenerator, VanillaGenerator, WorldGenerator,
};
use std::sync::Arc;

pub const API_INTERFACE: &str = "world";

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "server", name = "dimension")]
pub type Dimension = crate::worlds::Dimension;
#[api(import = "world", name = "generator-phases", structural)]
pub type GeneratorPhases = pumpkin_world::generation::generator::GeneratorPhases;
#[api(import = "world", name = "overlay-phases")]
pub type OverlayPhases = pumpkin_world::generation::generator::OverlayPhases;

/// The runtime owns callback dispatch and the compiled worker cache.
pub trait GeneratorBackend: Send + Sync {
    fn callback(
        self: Arc<Self>,
        context: &Arc<Context>,
        world: &World,
        id: u32,
    ) -> Arc<dyn CustomChunkGenerator>;
    fn compile(
        &self,
        bytes: &[u8],
        dimension: Dimension,
        seed: u64,
        config: Vec<u8>,
    ) -> Result<Arc<dyn CustomChunkGenerator>, String>;
}

fn backend(ctx: &HostContext<'_>) -> HostResult<Arc<dyn GeneratorBackend>> {
    ctx.generators
        .as_ref()
        .and_then(std::sync::Weak::upgrade)
        .ok_or("Generator backend unavailable")
}

/// Uses a generator registered by this plugin for future chunks.
#[api(resource_method, name = "set-generator-callback")]
pub fn set_callback(ctx: &HostContext<'_>, world: &World, generator_id: u32) {
    if let (Ok(backend), Some(context)) = (
        backend(ctx),
        ctx.plugin_context.and_then(std::sync::Weak::upgrade),
    ) && !context.is_sealed()
    {
        let callback = backend.callback(&context, world, generator_id);
        world
            .level
            .set_world_gen(Arc::new(WorldGenerator::Custom(callback)));
    }
}

fn vanilla_base(
    existing: &WorldGenerator,
    phases: GeneratorPhases,
) -> Option<Arc<VanillaGenerator>> {
    // Preserve saved noise settings even if the current worker replaces every vanilla phase.
    existing.vanilla().cloned().or_else(|| {
        phases.uses_vanilla().then(|| {
            Arc::new(VanillaGenerator::new_with_settings(
                pumpkin_util::world_seed::Seed(existing.seed()),
                existing.dimension().clone(),
                None,
            ))
        })
    })
}

/// Opens a saved world or creates a new one with a worker installed before generation.
/// An explicit seed overrides the saved seed. Already loaded worlds are rejected.
#[api(blocking, name = "open-with-worker")]
pub fn open(
    ctx: &HostContext<'_>,
    name: String,
    dimension: Dimension,
    seed: Option<i64>,
    wasm_bytes: &[u8],
    config: Vec<u8>,
    phases: GeneratorPhases,
) -> HostResult<Result<World, String>> {
    let backend = backend(ctx)?;
    Ok(ctx
        .require_server()?
        .create_world_with_generator(name, dimension, seed, |existing| {
            let worker = backend.compile(
                wasm_bytes,
                existing.dimension().clone(),
                existing.seed(),
                config,
            )?;
            Ok(Arc::new(WorldGenerator::Hybrid(Box::new(
                HybridChunkGenerator::new(vanilla_base(existing, phases), Some(worker), phases),
            ))))
        }))
}

/// Replaces the base generator for future chunks while keeping existing overlays.
#[api(blocking, resource_method, name = "set-generator-worker")]
pub fn set_worker(
    ctx: &HostContext<'_>,
    world: &World,
    wasm_bytes: &[u8],
    config: Vec<u8>,
    phases: GeneratorPhases,
) -> Result<(), String> {
    let worker = backend(ctx)?.compile(
        wasm_bytes,
        world.dimension.clone(),
        world.level.seed.0,
        config,
    )?;
    let vanilla = vanilla_base(&world.level.world_gen(), phases);
    world.level.world_gen.rcu(|current| {
        let next = match &**current {
            WorldGenerator::Hybrid(hybrid) => {
                hybrid.with_base(vanilla.clone(), Some(worker.clone()), phases)
            }
            _ => HybridChunkGenerator::new(vanilla.clone(), Some(worker.clone()), phases),
        };
        Arc::new(WorldGenerator::Hybrid(Box::new(next)))
    });
    Ok(())
}

/// Adds a worker after the base generator. Lower priorities run first, then insertion order.
///
/// Overlays belong to the registering plugin and are removed on unload. Flat worlds reject them.
/// Only future chunks are affected. Structures follow the base terrain and overlays cannot run vanilla.
#[api(blocking, resource_method, name = "add-generation-overlay")]
pub fn add_overlay(
    ctx: &HostContext<'_>,
    world: &World,
    priority: i32,
    wasm_bytes: &[u8],
    config: Vec<u8>,
    phases: OverlayPhases,
) -> Result<u32, String> {
    let name = ctx.name.ok_or("the plugin is unloading")?;
    let context = ctx
        .plugin_context
        .and_then(std::sync::Weak::upgrade)
        .filter(|context| !context.is_sealed())
        .ok_or("the plugin is unloading")?;
    let owner = Some(Arc::<str>::from(name));
    let worker = backend(ctx)?.compile(
        wasm_bytes,
        world.dimension.clone(),
        world.level.seed.0,
        config,
    )?;
    let mut id = Err("flat worlds can't take worldgen overlays".to_string());
    world.level.world_gen.rcu(|current| {
        // Checked per attempt on this plugin instance's context, so an overlay can't land
        // after the unload's last sweep even if the same plugin name reloads meanwhile.
        if context.is_sealed() {
            id = Err("the plugin is unloading".to_string());
            return Arc::clone(current);
        }
        let Some(hybrid) = HybridChunkGenerator::from_world_generator(current) else {
            id = Err("flat worlds can't take worldgen overlays".to_string());
            return Arc::clone(current);
        };
        let (next, overlay_id) =
            hybrid.with_overlay(priority, owner.clone(), worker.clone(), phases);
        id = Ok(overlay_id);
        Arc::new(WorldGenerator::Hybrid(Box::new(next)))
    });
    // The unload sweep can run between the check above and the publish, so take the
    // overlay back out if the plugin got sealed meanwhile.
    if let Ok(overlay_id) = id
        && context.is_sealed()
    {
        world.level.world_gen.rcu(|current| match &**current {
            WorldGenerator::Hybrid(hybrid) => hybrid
                .without_overlays(|overlay| {
                    overlay.id == overlay_id && Arc::ptr_eq(&overlay.generator, &worker)
                })
                .map_or_else(
                    || Arc::clone(current),
                    |next| Arc::new(WorldGenerator::Hybrid(Box::new(next))),
                ),
            _ => Arc::clone(current),
        });
        return Err("the plugin is unloading".to_string());
    }
    id
}

/// Removes an overlay owned by the calling plugin. Existing chunks are unchanged.
#[api(blocking, resource_method, name = "remove-generation-overlay")]
pub fn remove_overlay(ctx: &HostContext<'_>, world: &World, id: u32) -> Result<(), String> {
    let owner = ctx.name.ok_or("the plugin is unloading")?;
    let context = ctx
        .plugin_context
        .and_then(std::sync::Weak::upgrade)
        .ok_or("the plugin is unloading")?;
    let mut removed = false;
    world.level.world_gen.rcu(|current| {
        // A reloaded plugin can have the same name and reuse an overlay ID.
        if context.is_sealed() {
            removed = false;
            return Arc::clone(current);
        }
        let next = match &**current {
            WorldGenerator::Hybrid(hybrid) => hybrid.without_overlays(|overlay| {
                overlay.id == id && overlay.owner.as_deref() == Some(owner)
            }),
            _ => None,
        };
        removed = next.is_some();
        next.map_or_else(
            || Arc::clone(current),
            |next| Arc::new(WorldGenerator::Hybrid(Box::new(next))),
        )
    });

    if removed {
        Ok(())
    } else {
        Err(format!(
            "this plugin has no worldgen overlay {id} on this world"
        ))
    }
}
