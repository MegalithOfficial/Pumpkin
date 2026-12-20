use crate::HostResult;
use pumpkin_macros::api;
use std::sync::Arc;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;
#[api(import = "block-entity", mapped)]
pub type BlockEntityType = Arc<dyn pumpkin_core::block::entities::BlockEntity>;

/// Opens a supported block entity, loading it from pending NBT when necessary.
#[api(resource_method, name = "find-block-entity")]
#[must_use]
pub fn find(world: &World, pos: BlockPos) -> Option<BlockEntityType> {
    world.get_block_entity(&pos)
}

/// Reads unnamed Java NBT, including persistent custom data, from a live or pending block entity.
#[api(resource_method, name = "read-block-entity-nbt")]
#[must_use]
pub fn read_nbt(world: &World, pos: BlockPos) -> Option<Vec<u8>> {
    let mut nbt = if let Some(entity) = world.get_block_entity(&pos) {
        let mut nbt = pumpkin_nbt::NbtCompound::new();
        entity.write_internal(&mut nbt);
        nbt
    } else {
        world
            .level
            .read_chunk_sync(&pos.chunk_position(), |chunk| {
                chunk
                    .pending_block_entities
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .get(&pos)
                    .cloned()
            })
            .flatten()?
    };

    if !nbt.child_tags.contains_key("PumpkinCustomData")
        && let Some(custom_data) = world.custom_block_entity_data.get(&pos)
    {
        nbt.put(
            "PumpkinCustomData",
            pumpkin_nbt::tag::NbtTag::Compound(custom_data.clone()),
        );
    }

    let bytes = pumpkin_nbt::Nbt::from(nbt).write_unnamed();
    Some(bytes.to_vec())
}

/// Restores unnamed Java NBT at the destination, overriding the stored coordinates.
/// Replacing a live inventory closes its open screens. Malformed NBT traps the call.
#[api(resource_method, name = "write-block-entity-nbt")]
pub fn write_nbt(
    world: &World,
    pos: BlockPos,
    nbt_data: &[u8],
) -> HostResult<Result<(), String>, String> {
    let mut cursor = std::io::Cursor::new(nbt_data);
    let mut reader = pumpkin_nbt::deserializer::NbtReadHelperJava::new(
        pumpkin_nbt::deserializer::NbtStreamReader(&mut cursor),
    );
    let mut nbt: pumpkin_nbt::NbtCompound = pumpkin_nbt::Nbt::read_unnamed(&mut reader)
        .map_err(|e| format!("Invalid NBT: {e}"))?
        .root_tag;

    if world
        .level
        .read_chunk_sync(&pos.chunk_position(), |_| ())
        .is_none()
    {
        return Ok(Err("Chunk is not loaded".to_string()));
    }

    // Override NBT position with the caller-provided position so tile
    // entities land at the correct coordinates during schematic pastes.
    nbt.put_int("x", pos.0.x);
    nbt.put_int("y", pos.0.y);
    nbt.put_int("z", pos.0.z);

    let Some(block_entity) = pumpkin_core::block::entities::block_entity_from_nbt(&nbt) else {
        return Ok(Err("Unsupported or invalid block entity NBT".to_string()));
    };

    let current = world.get_block_entity(&pos);
    // The block decides the block entity type, as in vanilla.
    if let Some(current) = &current
        && block_entity.resource_location() != current.resource_location()
    {
        return Ok(Err(format!(
            "NBT id {} does not match the block entity {} at this position",
            block_entity.resource_location(),
            current.resource_location()
        )));
    }

    // Preserve custom persistent data (e.g. Bukkit PDC) on both live and pending paths.
    if let Some(custom_data) = nbt
        .get_compound("PumpkinCustomData")
        .or_else(|| nbt.get_compound("BukkitValues"))
    {
        world
            .custom_block_entity_data
            .insert(pos, custom_data.clone());
    } else {
        world.custom_block_entity_data.remove(&pos);
    }

    // A loaded block entity never reads the pending NBT again, so swap in
    // a new one like `/clone` does, which also sends it to clients.
    if current.is_some() {
        // Open screens hold the old block entity's inventory, and clicks
        // there would no longer reach the block.
        world.close_container_screens_at(&pos);
        world.add_block_entity(block_entity);
        // Like vanilla `BlockEntity.setChanged`, so comparators see the change.
        world.update_neighbour_for_output_signal(&pos, world.get_block(&pos));
        return Ok(Ok(()));
    }

    world.add_block_entity(block_entity);
    // Always persist raw caller NBT too: `add_block_entity` skips pending NBT when
    // `chunk_data_nbt()` is `None` (e.g. chests) and otherwise drops save-only fields.
    world.add_block_entity_nbt(pos, &nbt);
    world.close_container_screens_at(&pos);
    Ok(Ok(()))
}

/// Removes the block entity and closes screens backed by its inventory.
#[api(resource_method, name = "remove-block-entity")]
pub fn remove(world: &World, pos: BlockPos) {
    world.remove_block_entity(&pos);
    world.close_container_screens_at(&pos);
}
