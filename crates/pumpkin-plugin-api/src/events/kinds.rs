//! Setter argument ownership follows wit-bindgen's analysis of the full record,
//! including lists and owned resources nested inside other types.

use super::{Event, EventAccessError, EventKind, EventType};

include!(concat!(env!("OUT_DIR"), "/event_bindings.rs"));
