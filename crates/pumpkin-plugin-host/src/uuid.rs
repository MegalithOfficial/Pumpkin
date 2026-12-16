use pumpkin_macros::api;
use uuid::Uuid;

/// Generates a new random v4 UUID.
#[api]
#[must_use]
pub fn generate() -> Uuid {
    Uuid::new_v4()
}

/// Parses a UUID from a string. Returns none if the string is not a valid UUID.
#[api]
#[must_use]
pub fn parse(s: &str) -> Option<Uuid> {
    Uuid::parse_str(s).ok()
}

/// Converts a UUID to its standard string representation.
#[api]
#[must_use]
pub fn to_string(id: Uuid) -> String {
    id.to_string()
}
