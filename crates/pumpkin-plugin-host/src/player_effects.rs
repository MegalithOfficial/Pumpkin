use crate::HostResult;
use pumpkin_core::entity::player::TitleMode;
use pumpkin_macros::api;
use pumpkin_protocol::{
    codec::{item_stack_seralizer::ItemStackSerializer, var_int::VarInt},
    java::client::play::{
        CClearTitle, CCustomChatCompletions, CEntitySoundEffect, CPlayerLookAt, CSetEquipment,
    },
};
use pumpkin_util::resource_location::ResourceLocation;

#[api(resource = "player")]
pub type Player = crate::players::Player;
#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;
#[api(import = "sounds", name = "sound")]
pub type Sound = crate::world_effects::Sound;
#[api(import = "sounds", name = "sound-category")]
pub type SoundCategory = crate::world_effects::SoundCategory;
#[api(import = "particles", name = "particle")]
pub type Particle = crate::world_effects::Particle;

#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "world", name = "equipment-slot")]
pub type EquipmentSlot = crate::living::EquipmentSlot;

/// Overrides one equipment slot for this viewer without changing the entity's inventory.
/// A missing stack clears the displayed slot. The caller keeps the supplied stack.
#[api(resource_method)]
pub async fn show_equipment(
    player: &Player,
    entity_id: i32,
    slot: EquipmentSlot,
    item: Option<&ItemStack>,
) {
    let stack = match item {
        Some(item) => item.lock().await.clone(),
        None => pumpkin_data::item_stack::ItemStack::EMPTY.clone(),
    };
    let equipment = vec![(slot.discriminant(), ItemStackSerializer::from(stack))];
    player.try_send_client_packet(&CSetEquipment::new(VarInt(entity_id), equipment));
}

/// Sends a system message to chat, or to the action bar when overlay is true.
#[api(resource_method)]
pub fn send_system_message(player: &Player, text: &TextComponent, overlay: bool) {
    player.send_system_message_raw(text, overlay);
}

/// Updates both ends of the player list. The same text handle may be used twice.
#[api(resource_method)]
pub fn set_tab_list_header_footer(player: &Player, header: &TextComponent, footer: &TextComponent) {
    player.set_tab_list_header_footer(header, footer);
}

/// Displays the main title using the current animation timings.
#[api(resource_method)]
pub fn show_title(player: &Player, text: &TextComponent) {
    player.show_title(text, &TitleMode::Title);
}

/// Sets the subtitle displayed with the main title.
#[api(resource_method)]
pub fn show_subtitle(player: &Player, text: &TextComponent) {
    player.show_title(text, &TitleMode::SubTitle);
}

/// Shows a short message above the hotbar.
#[api(resource_method)]
pub fn show_action_bar(player: &Player, text: &TextComponent) {
    player.show_title(text, &TitleMode::ActionBar);
}

/// Sets title fade-in, display and fade-out durations in ticks.
#[api(resource_method)]
pub fn set_title_times(player: &Player, fade_in: i32, stay: i32, fade_out: i32) {
    player.send_title_animation(fade_in, stay, fade_out);
}

/// Clears the current title and restores the default timings.
#[api(resource_method)]
pub fn reset_title(player: &Player) {
    player.try_enqueue_packet_editioned(
        &CClearTitle::new(true),
        &pumpkin_protocol::bedrock::client::set_title::CSetTitle::new(
            pumpkin_protocol::bedrock::client::TitleType::Reset,
            String::new(),
            0,
            0,
            0,
        ),
    );
}

/// Attaches the camera to an entity. Omit the target to return to the player's perspective.
#[api(resource_method)]
pub fn set_camera(player: &Player, target: Option<&Entity>) {
    if let Some(entity) = target {
        player.set_camera_entity_id(crate::entity_state::id(entity));
    } else {
        player.reset_camera();
    }
}

/// Returns the camera target's network ID, or the player's own ID when detached.
#[api(resource_method)]
#[must_use]
pub fn camera_entity_id(player: &Player) -> i32 {
    player.get_camera_entity_id()
}

/// Rotates the Java client's view toward a world position from the player's eyes.
#[api(resource_method)]
pub fn look_at(player: &Player, target: Position) {
    player.try_send_client_packet(&CPlayerLookAt::at_position(
        VarInt(1),
        target.x,
        target.y,
        target.z,
    ));
}

/// How the Java client should update its list of chat suggestions.
#[api(owner = "player")]
#[derive(Clone, Copy)]
pub enum CompletionAction {
    Add,
    Remove,
    Replace,
}

/// Updates the Java client's chat suggestions. Replace with an empty list to clear them.
#[api(resource_method)]
pub fn update_chat_completions(player: &Player, action: CompletionAction, completions: &[String]) {
    let action = match action {
        CompletionAction::Add => 0,
        CompletionAction::Remove => 1,
        CompletionAction::Replace => 2,
    };
    let entries: Vec<_> = completions.iter().map(String::as_str).collect();
    player.try_send_client_packet(&CCustomChatCompletions::new(VarInt(action), &entries));
}

/// Plays a built-in sound at a position or at the player's feet. Omit the seed for a random variant.
#[api(resource_method)]
pub fn play_sound(
    player: &Player,
    sound: Sound,
    category: SoundCategory,
    pos: Option<Position>,
    volume: f32,
    pitch: f32,
    seed: Option<i64>,
) -> HostResult<(), String> {
    player.play_sound(
        sound? as u16,
        category,
        &pos.unwrap_or_else(|| player.position()),
        volume,
        pitch,
        seed.unwrap_or_else(rand::random),
    );
    Ok(())
}

/// Plays a named resource pack sound. Omit the position to use the player's feet.
#[api(resource_method)]
pub fn play_custom_sound(
    player: &Player,
    sound_name: &str,
    category: SoundCategory,
    pos: Option<Position>,
    volume: f32,
    pitch: f32,
) {
    player.play_custom_sound(
        sound_name,
        category,
        &pos.unwrap_or_else(|| player.position()),
        volume,
        pitch,
    );
}

/// Plays a Java sound that follows the entity with the specified network ID.
#[api(resource_method)]
pub fn play_entity_sound(
    player: &Player,
    entity_id: i32,
    sound: Sound,
    category: SoundCategory,
    volume: f32,
    pitch: f32,
    seed: i64,
) -> HostResult<(), String> {
    let sound = sound?;
    if let Some(client) = player.client.java() {
        client.try_send_packet(&CEntitySoundEffect::new(
            pumpkin_protocol::IdOr::Id(sound as u16),
            category,
            entity_id.into(),
            volume,
            pitch,
            seed,
        ));
    }
    Ok(())
}

/// Stops matching built-in sounds. Omit both filters to stop all sounds.
#[api(resource_method)]
pub fn stop_sound(
    player: &Player,
    sound: Option<Sound>,
    category: Option<SoundCategory>,
) -> HostResult<(), String> {
    player.stop_sound(sound.transpose()?.map(|s| s.to_name().into()), category);
    Ok(())
}

/// Stops a named sound in one category or in all categories when omitted.
#[api(resource_method)]
pub fn stop_custom_sound(player: &Player, sound_name: &str, category: Option<SoundCategory>) {
    player.stop_sound(Some(ResourceLocation::from(sound_name)), category);
}

/// Sends a Java particle with no additional data to this player only.
#[api(resource_method)]
pub fn spawn_particle(
    player: &Player,
    particle: Particle,
    pos: Position,
    offset: Position,
    max_speed: f32,
    count: i32,
) -> HostResult<()> {
    spawn_particle_raw(player, particle, false, pos, offset, max_speed, count, &[])
}

/// Sends a Java particle with type-specific payload bytes to this player only.
#[api(resource_method)]
#[expect(
    clippy::too_many_arguments,
    reason = "Particle parameters mirror the world operation"
)]
pub fn spawn_particle_raw(
    player: &Player,
    particle: Particle,
    force: bool,
    pos: Position,
    offset: Position,
    max_speed: f32,
    count: i32,
    data: &[u8],
) -> HostResult<()> {
    let particle = particle?;
    if let Some(client) = player.client.java() {
        client.try_send_packet(&pumpkin_protocol::java::client::play::CParticle::new(
            force,
            false,
            pos,
            crate::world_effects::spread(offset),
            max_speed,
            count,
            VarInt(particle as i32),
            data,
        ));
    }
    Ok(())
}
