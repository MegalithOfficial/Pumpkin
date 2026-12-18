use pumpkin_core::world::border::{MAX_CENTER_COORDINATE, MAX_SIZE, Worldborder};
use pumpkin_macros::api;
use std::sync::MutexGuard;

#[api(resource = "world")]
pub type World = crate::worlds::World;

/// A live view that keeps its world alive independently of the original handle.
pub struct WorldBorder(pub World);

impl WorldBorder {
    fn border(&self) -> MutexGuard<'_, Worldborder> {
        self.0
            .worldborder
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[api(resource = "world-border")]
impl WorldBorder {
    /// Borrows a world to open a live view of its border. All views of the same
    /// world share changes. Dropping a view leaves the border intact.
    #[must_use]
    pub fn of(world: &World) -> Self {
        Self(world.clone())
    }

    /// Returns the horizontal center as (x, z) in blocks.
    #[must_use]
    pub fn center(&self) -> (f64, f64) {
        let border = self.border();
        (border.center_x, border.center_z)
    }

    /// Moves the center and notifies players in this world.
    /// Rejects non-finite coordinates and centers outside the command limits.
    pub fn move_center(&self, x: f64, z: f64) -> Result<(), String> {
        if ![x, z].into_iter().all(|v| v.abs() <= MAX_CENTER_COORDINATE) {
            return Err(format!(
                "Center coordinates must be within ±{MAX_CENTER_COORDINATE} blocks"
            ));
        }
        self.border().set_center(&self.0, x, z);
        Ok(())
    }

    /// Returns the target diameter in blocks, even during a client transition.
    #[must_use]
    pub fn target_diameter(&self) -> f64 {
        self.border().new_diameter
    }

    /// Sets the diameter in blocks. Omit the duration for an instant change.
    /// The server applies the target immediately while clients animate the transition.
    pub fn resize(&self, diameter: f64, duration_ms: Option<u64>) -> Result<(), String> {
        if !(1.0..=MAX_SIZE).contains(&diameter) {
            return Err(format!("Diameter must be between 1 and {MAX_SIZE} blocks"));
        }
        let duration = duration_ms
            .map(i64::try_from)
            .transpose()
            .map_err(|_| "Transition duration exceeds i64::MAX milliseconds")?;
        self.border().set_diameter(&self.0, diameter, duration);
        Ok(())
    }

    /// Returns the distance in blocks at which clients warn players.
    #[must_use]
    pub fn warning_distance(&self) -> i32 {
        self.border().warning_blocks
    }

    /// Changes the warning distance in blocks for all players in the world.
    pub fn set_warning_distance(&self, distance: i32) {
        self.border().set_warning_distance(&self.0, distance);
    }

    /// Returns the client warning time in seconds.
    #[must_use]
    pub fn warning_time(&self) -> i32 {
        self.border().warning_time
    }

    /// Sets how many seconds before a border crossing clients warn players.
    pub fn set_warning_time(&self, time: i32) {
        self.border().set_warning_delay(&self.0, time);
    }

    /// Returns the safe distance in blocks beyond the border.
    #[must_use]
    pub fn damage_buffer(&self) -> f64 {
        f64::from(self.border().buffer)
    }

    /// Sets the safe distance in blocks beyond the border.
    pub fn set_damage_buffer(&self, buffer: f64) {
        self.border().set_damage_buffer(buffer as f32);
    }

    /// Returns the damage per second for each block beyond the safe distance.
    #[must_use]
    pub fn damage_per_block(&self) -> f64 {
        f64::from(self.border().damage_per_block)
    }

    /// Sets the damage per second for each block beyond the safe distance.
    pub fn set_damage_per_block(&self, damage: f64) {
        self.border().set_damage_per_block(damage as f32);
    }

    /// Tests horizontal coordinates against the server bounds. Minimum edges
    /// are inclusive and maximum edges are exclusive.
    #[must_use]
    pub fn contains(&self, x: f64, z: f64) -> bool {
        self.border().contains(x, z)
    }

    /// Returns the portal teleport boundary in blocks.
    #[must_use]
    pub fn portal_teleport_boundary(&self) -> i32 {
        self.border().portal_teleport_boundary
    }

    /// Sets the portal teleport boundary without moving the border center.
    pub fn set_portal_teleport_boundary(&self, max: i32) {
        self.border().portal_teleport_boundary = max;
    }

    /// Restores the server defaults and notifies players in this world.
    pub fn reset(&self) {
        self.border().reset(&self.0);
    }
}
