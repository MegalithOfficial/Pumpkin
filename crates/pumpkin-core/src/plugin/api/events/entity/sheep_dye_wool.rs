use pumpkin_data::dye_color::DyeColor;
use pumpkin_macros::{Event, cancellable};

/// An event that occurs when a sheep has its wool dyed.
#[cancellable]
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct SheepDyeWoolEvent {
    /// The ID of the sheep.
    pub entity_id: i32,

    /// The new dye color.
    #[event(writable)]
    pub dye_color: DyeColor,

    /// The player ID who dyed the sheep, if any.
    pub player_id: Option<i32>,
}
