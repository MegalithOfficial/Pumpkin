use pumpkin_macros::api;
use pumpkin_util::math::vector3::Vector3;

#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(import = "common", name = "position")]
pub type Position = Vector3<f64>;
#[api(import = "sounds", name = "sound")]
pub type Sound = crate::HostResult<pumpkin_data::sound::Sound, String>;
#[api(import = "sounds")]
pub type SoundCategory = pumpkin_data::sound::SoundCategory;
#[api(import = "particles", name = "particle")]
pub type Particle = crate::HostResult<pumpkin_data::particle::Particle>;
#[api(import = "world", name = "explosion-interaction", structural)]
pub type ExplosionInteraction = pumpkin_core::world::explosion::ExplosionInteraction;

/// Sends a reusable text component to this world's players. Overlay targets the action bar.
#[api(resource_method)]
pub fn broadcast(world: &World, message: &TextComponent, overlay: bool) {
    world.broadcast_system_message(message, overlay);
}

/// Plays a built-in sound. Supply a seed to synchronize the sound variant across listeners.
#[api(resource_method)]
pub fn play_sound(
    world: &World,
    sound: Sound,
    category: SoundCategory,
    pos: Position,
    volume: f32,
    pitch: f32,
    seed: Option<i64>,
) -> crate::HostResult<(), String> {
    let sound = sound?;
    if let Some(seed) = seed {
        world.play_sound_raw_with_seed(sound as u16, category, &pos, volume, pitch, seed);
    } else {
        world.play_sound_raw(sound as u16, category, &pos, volume, pitch);
    }
    Ok(())
}

/// Plays a named sound supplied by a client resource pack.
#[api(resource_method)]
pub fn play_custom_sound(
    world: &World,
    sound_name: &str,
    category: SoundCategory,
    pos: Position,
    volume: f32,
    pitch: f32,
) {
    world.play_custom_sound(sound_name, category, &pos, volume, pitch);
}

pub(crate) const fn spread(offset: Position) -> Vector3<f32> {
    Vector3::new(offset.x as f32, offset.y as f32, offset.z as f32)
}

/// Sends a particle without additional data to Java clients in this world.
#[api(resource_method)]
pub fn spawn_particle(
    world: &World,
    particle: Particle,
    pos: Position,
    offset: Position,
    max_speed: f32,
    count: i32,
) -> crate::HostResult<()> {
    world.spawn_particle(pos, spread(offset), max_speed, count, particle?);
    Ok(())
}

/// Sends a Java particle to all players in the world. Data must match the particle's wire format.
#[api(resource_method)]
#[expect(clippy::too_many_arguments, reason = "Raw particle packet fields")]
pub fn spawn_particle_raw(
    world: &World,
    particle: Particle,
    force: bool,
    pos: Position,
    offset: Position,
    max_speed: f32,
    count: i32,
    data: &[u8],
) -> crate::HostResult<()> {
    let packet = pumpkin_protocol::java::client::play::CParticle::new(
        force,
        false,
        pos,
        spread(offset),
        max_speed,
        count,
        pumpkin_protocol::codec::var_int::VarInt(particle? as i32),
        data,
    );
    world.broadcast_packet_all(&packet);
    Ok(())
}

/// Creates an explosion using the world's interaction rules.
#[api(blocking, resource_method)]
pub fn explode(world: &World, pos: Position, power: f32, interaction: ExplosionInteraction) {
    world.explode(pos, power, interaction);
}

/// Strikes the given position. Effect-only lightning skips gameplay effects.
#[api(blocking, resource_method)]
pub fn strike_lightning(world: &World, pos: Position, effect_only: bool) {
    world.strike_lightning(pos, effect_only);
}
