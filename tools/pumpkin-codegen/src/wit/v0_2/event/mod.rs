//! Resolve core events against the v0.2 ABI without reading generated WIT or host code.
//! Inspect with `cargo run --locked -p pumpkin-codegen -- event-ir-v0.2`.
//! The index of a WIT case in abi.lock is its stable v0.2 discriminant.
mod emit;
mod order;
mod types;

use crate::wit::events::{Event, Type, Writeback};
use heck::ToKebabCase;
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
pub use types::Conversion;
use types::named;
use wit_encoder::Type as Wit;

#[derive(Debug, Serialize)]
pub struct ResolvedEvent<'a> {
    pub core: &'a Event,
    pub case: String,
    pub record: String,
    pub fields: Vec<WireField<'a>>,
    // The existing host reconstructs some fields from constants, even on a full replace.
    pub defaults: BTreeMap<&'a str, &'static str>,
}

#[derive(Debug, Serialize)]
pub struct WireField<'a> {
    pub name: String,
    pub ty: Wit,
    pub docs: Option<&'a str>,
    pub conversion: Conversion,
    pub sources: Vec<&'a str>,
    pub writable: bool,
}

pub use order::resolve_and_update;

pub fn build() -> Result<String, String> {
    let events = crate::wit::events::collect()?;
    let lock = order::current_lock()?;
    let resolved = order::resolve(&events, &lock)?;
    let methods = order::method_order(&resolved, &lock)?;
    Ok(emit::render(&resolved, &methods))
}

fn resolve_event<'a>(name: &str, core: &'a Event) -> Result<ResolvedEvent<'a>, String> {
    let case = match name {
        "PlayerSwapHandItemsEvent" => "player-swap-hands".into(),
        _ => name.strip_suffix("Event").unwrap_or(name).to_kebab_case(),
    };
    let mut event = ResolvedEvent {
        core,
        record: format!("{case}-event"),
        case,
        fields: Vec::new(),
        defaults: BTreeMap::new(),
    };
    for field in &core.fields {
        let source = field.name.as_str();
        match source {
            "chunk" | "chunk_pos" => {
                check_chunk(name, &field.ty)?;
                event.push("chunk-x".into(), Wit::S32, Conversion::ChunkX, vec![source]);
                event.push("chunk-z".into(), Wit::S32, Conversion::ChunkZ, vec![source]);
            }
            "level_requirements" | "enchantment_id" | "enchantment_level"
                if name == "PrepareItemEnchantEvent" =>
            {
                if !matches!(&field.ty, Type::Array { element, len: 3 } if named(element, "i32")) {
                    return Err(format!("expected [i32; 3] for {source}"));
                }
                if source == "level_requirements" {
                    event.push(
                        "offers".into(),
                        Wit::list(Wit::named("enchantment-offer")),
                        Conversion::EnchantmentOffers,
                        vec!["level_requirements", "enchantment_id", "enchantment_level"],
                    );
                }
            }
            "clicked_face" if name == "PlayerInteractEvent" => {
                if !matches!(&field.ty, Type::Named { path, args } if path == "Option" && matches!(args.as_slice(), [inner] if named(inner, "pumpkin_data::BlockDirection")))
                {
                    return Err("clicked_face: expected Option<BlockDirection>".into());
                }
                event.push(
                    "clicked-face".into(),
                    Wit::option(Wit::named("block-direction")),
                    Conversion::Option(Box::new(Conversion::Enum)),
                    vec![source],
                );
            }
            "packet" if name == "PacketSentEvent" => {
                if !types::arc_dyn(&field.ty, &["std::any::Any", "Send", "Sync"]) {
                    return Err("unsupported clientbound packet representation".into());
                }
                event.push(
                    "packet".into(),
                    Wit::named("clientbound-packet"),
                    Conversion::ClientboundPacket,
                    vec!["player", source],
                );
            }
            _ => {
                let (ty, conversion) = if source == "player_uuid"
                    && matches!(name, "AsyncPlayerPreLoginEvent" | "PlayerPreLoginEvent")
                    && named(&field.ty, "uuid::Uuid")
                {
                    (Wit::String, Conversion::Text)
                } else {
                    types::map(&field.ty).map_err(|e| format!("{source}: {e}"))?
                };
                if let Some((default, expected, exposed)) = default_value(name, source) {
                    if ty != expected {
                        return Err(format!("{source}: incompatible default {default} for {ty}"));
                    }
                    event.defaults.insert(source, default);
                    if !exposed {
                        continue;
                    }
                }
                if source == "entity"
                    && matches!(
                        name,
                        "HangingBreakEvent" | "HangingBreakByEntityEvent" | "HangingPlaceEvent"
                    )
                {
                    if conversion != Conversion::EntityId {
                        return Err("entity: expected entity handle".into());
                    }
                    event.push(
                        "target-world".into(),
                        Wit::named("world"),
                        Conversion::EntityWorld,
                        vec![source],
                    );
                }
                event.push(wire_name(name, source), ty, conversion, vec![source]);
                if name == "PacketReceivedEvent" && source == "player" {
                    event.push(
                        "packet".into(),
                        Wit::named("serverbound-packet"),
                        Conversion::ServerboundPacket,
                        vec!["player", "packet_id", "payload"],
                    );
                }
            }
        }
    }

    // Two WIT records differ from core declaration order.
    let reorder = match name {
        "BlockBurnEvent" => Some(("target-world", 3)),
        "PacketSentEvent" => Some(("packet", 1)),
        _ => None,
    };
    if let Some((field, index)) = reorder {
        let pos = event
            .fields
            .iter()
            .position(|f| f.name == field)
            .ok_or_else(|| format!("missing {field}"))?;
        if index >= event.fields.len() {
            return Err(format!("invalid offset for {field}"));
        }
        let moved = event.fields.remove(pos);
        event.fields.insert(index, moved);
    }
    event.validate()?;
    Ok(event)
}

impl<'a> ResolvedEvent<'a> {
    fn validate(&self) -> Result<(), String> {
        let mut seen = HashSet::new();
        for field in &self.fields {
            if !seen.insert(&field.name) {
                return Err(format!("duplicate WIT field {}", field.name));
            }
            for source in &field.sources {
                if !self.core.fields.iter().any(|f| f.name == *source) {
                    return Err(format!("missing source {source} for {}", field.name));
                }
            }
        }
        for field in &self.core.fields {
            let source = field.name.as_str();
            if !self.defaults.contains_key(source)
                && !self.fields.iter().any(|f| f.sources.contains(&source))
            {
                return Err(format!("unmapped core field {source}"));
            }
        }
        if let Writeback::Only(fields) = &self.core.writeback {
            for field in fields {
                if !self
                    .fields
                    .iter()
                    .any(|f| f.writable && f.sources.contains(&field.as_str()))
                {
                    return Err(format!("invalid writeback field {field}"));
                }
            }
        }
        Ok(())
    }

    fn push(&mut self, name: String, ty: Wit, conversion: Conversion, sources: Vec<&'a str>) {
        let writable = match &self.core.writeback {
            Writeback::Replace => sources.iter().all(|s| !self.defaults.contains_key(s)),
            Writeback::Only(fields) => sources
                .iter()
                .all(|s| fields.iter().any(|field| field == s)),
        };
        // A projection such as chunk -> (chunk-x, chunk-z) needs its own description.
        let docs = match sources.as_slice() {
            [_] if matches!(
                conversion,
                Conversion::ChunkX | Conversion::ChunkZ | Conversion::EntityWorld
            ) =>
            {
                None
            }
            [source] => self
                .core
                .fields
                .iter()
                .find(|f| f.name == *source)
                .and_then(|f| f.docs.as_deref()),
            _ => None,
        };
        self.fields.push(WireField {
            docs,
            name,
            ty,
            conversion,
            sources,
            writable,
        });
    }
}

fn check_chunk(name: &str, ty: &Type) -> Result<(), String> {
    let Type::Named { path, args } = ty else {
        return Err("expected chunk type".into());
    };
    let valid = match (name, path.as_str(), args.as_slice()) {
        ("ChunkLoad" | "ChunkSave", "std::sync::Arc", [Type::Named { path, args }])
            if path == "tokio::sync::RwLock" =>
        {
            matches!(args.as_slice(), [inner] if named(inner, "pumpkin_world::chunk::ChunkData"))
        }
        ("ChunkSend", "std::sync::Arc", [inner]) => named(inner, "pumpkin_world::chunk::ChunkData"),
        (_, "pumpkin_util::math::vector2::Vector2", [inner]) => named(inner, "i32"),
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(format!("unsupported chunk type {ty:?}"))
    }
}

// A few v0.2 fields are returned by getters but ignored when reconstructing core events.
fn default_value(event: &str, field: &str) -> Option<(&'static str, Wit, bool)> {
    Some(match (event, field) {
        ("BlockDamageEvent", "block") => ("Block::AIR", Wit::String, false),
        ("BlockFromToEvent", "block") => ("Block::WATER", Wit::String, false),
        ("BlockFormEvent", "block") => ("Block::SNOW", Wit::String, false),
        ("BlockFadeEvent", "block") => ("Block::ICE", Wit::String, false),
        ("BlockIgniteEvent", "igniting_block") => ("Block::FIRE", Wit::String, false),
        ("BlockIgniteEvent", "player") => ("None", Wit::option(Wit::named("player")), false),
        ("PlayerInteractEntityEvent", "target_position") => {
            ("None", Wit::option(Wit::named("position")), false)
        }
        ("InventoryClickEvent", "cursor" | "clicked_item") => {
            ("None", Wit::option(Wit::named("item-stack")), true)
        }
        ("EntityDyeEvent", "color") => ("DyeColor::White", Wit::String, true),
        _ => return None,
    })
}

fn wire_name(event: &str, field: &str) -> String {
    match (event, field) {
        ("PlayerPermissionCheckEvent", "result") => "permission-result",
        ("PlayerInteractEntityEvent", "target") => "entity-id",
        ("BlockRedstoneEvent", "block_state_id") => "state-id",
        ("BlockBreakEvent", "drop") => "should-drop",
        ("EntityMountEvent", "mount_id") => "mounted-id",
        ("GenericGameEvent", "event_key") => "event-id",
        ("GenericGameEvent", "position")
        | ("PortalCreateEvent" | "StructureGrowEvent", "block_pos") => "pos",
        ("EnchantItemEvent", "exp_level_cost") => "cost",
        ("DialogClickActionEvent", "payload") => "payload",
        (_, "payload") => "raw-payload",
        (_, "world") => "target-world",
        (_, "block_position") => "block-pos",
        (_, "from") => "from-position",
        (_, "to") => "to-position",
        (_, "entity") => "entity-id",
        (_, "remover") => "remover-entity-id",
        (_, "source_entity") => "source-entity-id",
        (_, "target") => "target-entity-id",
        _ => return field.to_kebab_case(),
    }
    .into()
}

#[cfg(test)]
mod tests;
