use pumpkin_data::Advancement;
use pumpkin_macros::api;

// The display carries two owned text handles on the wire.
#[api(mapped)]
pub type AdvancementInfo = &'static Advancement;

/// Looks up a built-in advancement, with or without the minecraft namespace.
/// Each returned display owns its title and description.
#[api]
#[must_use]
pub fn get(id: &str) -> Option<AdvancementInfo> {
    Advancement::from_name(id.strip_prefix("minecraft:").unwrap_or(id))
}

/// Lists the identifiers of the built-in advancements.
#[api]
pub fn list_ids() -> Vec<String> {
    pumpkin_data::Advancement::get_identifier_list()
        .iter()
        .map(ToString::to_string)
        .collect()
}
