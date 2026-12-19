use crate::pumpkin::plugin::server::Dimension;

/// Resource identity used only by plugins with the original server handle ABI.
pub struct Server;

impl From<Dimension> for pumpkin_data::dimension::Dimension {
    fn from(dimension: Dimension) -> Self {
        match dimension {
            Dimension::Overworld => Self::OVERWORLD,
            Dimension::Nether => Self::THE_NETHER,
            Dimension::End => Self::THE_END,
        }
    }
}
