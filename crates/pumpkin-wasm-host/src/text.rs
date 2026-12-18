use crate::pumpkin::plugin::common::{ArgbColor, RgbColor};
use pumpkin_util::text::color;

impl From<RgbColor> for color::RGBColor {
    fn from(value: RgbColor) -> Self {
        Self::new(value.r, value.g, value.b)
    }
}
impl From<ArgbColor> for color::ARGBColor {
    fn from(value: ArgbColor) -> Self {
        Self::new(value.a, value.r, value.g, value.b)
    }
}
