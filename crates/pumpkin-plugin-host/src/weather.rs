use pumpkin_core::world::weather::Weather;
use pumpkin_macros::api;
use std::sync::MutexGuard;

#[api(resource = "world")]
pub type World = crate::worlds::World;

fn timers(world: &World) -> MutexGuard<'_, Weather> {
    world
        .weather
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Returns whether precipitation is active. The local biome determines rain or snow.
#[api(resource_method)]
#[must_use]
pub fn is_raining(world: &World) -> bool {
    world.is_raining()
}

/// Requests a change in precipitation. A weather change handler can cancel it.
#[api(blocking, resource_method)]
pub fn set_raining(world: &World, raining: bool) {
    world.set_raining(raining);
}

/// Returns whether a thunderstorm is active.
#[api(resource_method)]
#[must_use]
pub fn is_thundering(world: &World) -> bool {
    world.is_thundering()
}

/// Requests a change in thunder. A thunder change handler can cancel it.
#[api(blocking, resource_method)]
pub fn set_thundering(world: &World, thundering: bool) {
    world.set_thundering(thundering);
}

/// Returns the remaining ticks on the rain cycle.
#[api(resource_method)]
#[must_use]
pub fn rain_ticks(world: &World) -> i32 {
    timers(world).rain_time
}

/// Sets the rain cycle timer in ticks without immediately changing the weather.
#[api(resource_method)]
pub fn set_rain_ticks(world: &World, duration: i32) {
    timers(world).rain_time = duration;
}

/// Returns the remaining ticks on the thunder cycle.
#[api(resource_method)]
#[must_use]
pub fn thunder_ticks(world: &World) -> i32 {
    timers(world).thunder_time
}

/// Sets the thunder cycle timer in ticks without immediately changing the weather.
#[api(resource_method)]
pub fn set_thunder_ticks(world: &World, duration: i32) {
    timers(world).thunder_time = duration;
}

/// Returns the remaining ticks on the clear weather override.
#[api(resource_method)]
#[must_use]
pub fn clear_ticks(world: &World) -> i32 {
    timers(world).clear_weather_time
}

/// Sets the clear weather override timer in ticks without immediately changing the weather.
#[api(resource_method)]
pub fn set_clear_ticks(world: &World, duration: i32) {
    timers(world).clear_weather_time = duration;
}
