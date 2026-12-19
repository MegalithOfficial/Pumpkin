#![allow(async_fn_in_trait)]

use crate::host::{
    display::{DisplayEntity, TextDisplayEntity, Vector3f},
    text::TextComponent,
};

/// Extension trait for [`DisplayEntity`] providing convenience mutation helpers.
pub trait DisplayEntityExt {
    /// Sets translation directly without manually constructing a `DisplayTransformation`.
    fn set_translation(&self, x: f32, y: f32, z: f32);
    /// Sets scale directly without manually constructing a `DisplayTransformation`.
    fn set_scale(&self, x: f32, y: f32, z: f32);
}

impl DisplayEntityExt for DisplayEntity {
    fn set_translation(&self, x: f32, y: f32, z: f32) {
        let mut transform = self.get_transformation();
        transform.translation = Vector3f { x, y, z };
        self.set_transformation(transform);
    }

    fn set_scale(&self, x: f32, y: f32, z: f32) {
        let mut transform = self.get_transformation();
        transform.scale = Vector3f { x, y, z };
        self.set_transformation(transform);
    }
}

/// Extension trait for [`TextDisplayEntity`] providing convenience methods.
pub trait TextDisplayEntityExt {
    /// Sets text from a plain string.
    fn set_plain_text(&self, text: &str);
}

impl TextDisplayEntityExt for TextDisplayEntity {
    fn set_plain_text(&self, text: &str) {
        self.set_text(TextComponent::text(text));
    }
}
