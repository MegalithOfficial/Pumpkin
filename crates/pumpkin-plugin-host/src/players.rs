use crate::permission::PermissionLevel;
use crate::server_status::GameMode;
use crate::{HostContext, HostResult, uuid::Uuid};
use pumpkin_core::entity::EntityBase;
use pumpkin_macros::api;
use std::sync::{Arc, atomic::Ordering};

#[api(resource = "player")]
pub type Player = Arc<pumpkin_core::entity::player::Player>;

/// Returns handles for the players currently online across all worlds.
/// Players can disconnect after the snapshot is taken.
#[api]
pub fn online(ctx: &HostContext<'_>) -> HostResult<Vec<Player>> {
    Ok(ctx.require_server()?.get_all_players())
}

/// Finds an online player by their name.
#[api]
pub fn by_name(ctx: &HostContext<'_>, name: &str) -> HostResult<Option<Player>> {
    Ok(ctx.require_server()?.get_player_by_name(name))
}

/// Finds an online player by their UUID.
#[api]
pub fn by_uuid(ctx: &HostContext<'_>, id: Uuid) -> HostResult<Option<Player>> {
    Ok(ctx.require_server()?.get_player_by_uuid(id.into()))
}

#[api(resource = "world")]
pub type Entity = crate::display::Entity;
#[api(resource = "world")]
pub type World = crate::worlds::World;
#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;
#[api(import = "common", name = "position")]
pub type Position = crate::world_effects::Position;

/// Opens an independent entity handle for this player.
#[api]
#[must_use]
pub fn as_entity(player: &Player) -> Entity {
    player.clone()
}

/// Returns the profile UUID, which persists across sessions.
#[api]
#[must_use]
pub fn profile_uuid(player: &Player) -> Uuid {
    player.gameprofile.id.into()
}

/// Returns the profile name without display formatting.
#[api]
#[must_use]
pub fn name(player: &Player) -> String {
    player.gameprofile.name.clone()
}

/// Returns the player's feet position in the current world.
#[api]
#[must_use]
pub fn feet_position(player: &Player) -> Position {
    player.position()
}

/// Returns the horizontal rotation in degrees.
#[api]
#[must_use]
pub fn yaw(player: &Player) -> f32 {
    player.get_entity().yaw.load()
}

/// Returns the vertical rotation in degrees.
#[api]
#[must_use]
pub fn pitch(player: &Player) -> f32 {
    player.get_entity().pitch.load()
}

/// Opens a handle to the world the player currently occupies.
#[api]
#[must_use]
pub fn current_world(player: &Player) -> World {
    player.world()
}

/// Returns the player's current game mode.
#[api]
#[must_use]
pub fn current_game_mode(player: &Player) -> GameMode {
    player.gamemode.load()
}

/// Requests a game mode change. Returns false if unchanged or cancelled.
#[api(blocking)]
#[must_use]
pub fn set_game_mode(player: &Player, mode: GameMode) -> bool {
    player.set_gamemode(mode)
}

/// Returns the language code reported by the client.
#[api]
#[must_use]
pub fn locale(player: &Player) -> String {
    player.config.load().locale.clone()
}

/// Returns the latest measured round trip time in milliseconds.
#[api]
#[must_use]
pub fn ping_ms(player: &Player) -> u32 {
    player.ping.load(Ordering::Relaxed)
}

/// Returns the player's current command permission level.
#[api]
#[must_use]
pub fn command_level(player: &Player) -> PermissionLevel {
    player.permission_lvl.load().into()
}

/// Changes the player's permission level and refreshes available commands.
#[api(blocking)]
pub fn set_permission_level(
    ctx: &HostContext<'_>,
    player: &Player,
    level: PermissionLevel,
) -> HostResult<()> {
    let server = ctx.require_server()?;
    player.set_permission_lvl(server, level.into(), &server.command_dispatcher.load());
    Ok(())
}

/// Grants or denies a permission node explicitly for this player.
#[api]
pub fn set_permission(
    ctx: &HostContext<'_>,
    player: &Player,
    node: String,
    value: bool,
) -> HostResult<()> {
    ctx.require_server()?
        .permission_manager
        .set_permission(player.gameprofile.id, node, value);
    Ok(())
}

/// Removes an explicit grant or denial so normal permission resolution applies.
#[api]
pub fn unset_permission(ctx: &HostContext<'_>, player: &Player, node: &str) -> HostResult<()> {
    ctx.require_server()?
        .permission_manager
        .unset_permission(&player.gameprofile.id, node);
    Ok(())
}

/// Returns the explicit grant or denial, or none if the node has no override.
#[api]
pub fn permission_override(
    ctx: &HostContext<'_>,
    player: &Player,
    node: &str,
) -> HostResult<Option<bool>> {
    Ok(ctx
        .require_server()?
        .permission_manager
        .has_permission_set(&player.gameprofile.id, node))
}

/// Evaluates the effective permission, including defaults.
#[api(blocking)]
pub fn has_permission(ctx: &HostContext<'_>, player: &Player, node: &str) -> HostResult<bool> {
    Ok(player.has_permission(ctx.require_server()?, node))
}

/// Returns the formatted display name, including the fallback when unset.
#[api]
#[must_use]
pub fn display_name(player: &Player) -> TextComponent {
    player.get_display_name()
}

/// Sets the display name or clears the override. The caller retains the text handle.
#[api]
pub fn set_display_name(player: &Player, name: Option<&TextComponent>) {
    player.set_display_name(name.cloned());
}

/// Returns the custom player list name, if present.
#[api]
#[must_use]
pub fn tab_list_name(player: &Player) -> Option<TextComponent> {
    player.get_tab_list_name()
}

/// Sets or clears the player list name. The caller retains the text handle.
#[api]
pub fn set_tab_list_name(player: &Player, name: Option<&TextComponent>) {
    player.set_tab_list_name(name.cloned());
}

/// Returns the name of the player's current scoreboard team, if any.
#[api]
#[must_use]
pub fn team_name(player: &Player) -> Option<String> {
    player.get_team().map(|team| team.name)
}

/// Starts or replaces a cooldown for a group and updates the client overlay.
#[api]
pub fn start_cooldown(player: &Player, group: String, duration_ticks: i32) {
    player.start_cooldown(group, duration_ticks);
}

/// Returns the fraction remaining, from one at the start to zero when inactive.
#[api]
#[must_use]
pub fn cooldown_fraction(player: &Player, group: &str) -> f32 {
    player.get_cooldown(group)
}

/// Returns the remaining ticks, or none if the group is inactive.
#[api]
#[must_use]
pub fn cooldown_ticks(player: &Player, item_id: &str) -> Option<i32> {
    player.get_item_cooldown(item_id)
}

/// Checks whether a cooldown is active for the group.
#[api]
#[must_use]
pub fn is_on_cooldown(player: &Player, group: &str) -> bool {
    player.is_on_cooldown(group)
}

/// Allows or disallows flight without changing the player's game mode.
#[api]
pub fn set_flight_allowed(player: &Player, allowed: bool) {
    player.set_allow_flight(allowed);
}

/// Changes the flying speed sent in the player's abilities.
#[api]
pub fn set_fly_speed(player: &Player, speed: f32) {
    player.set_fly_speed(speed);
}

/// Changes the walking speed sent in the player's abilities.
#[api]
pub fn set_walk_speed(player: &Player, speed: f32) {
    player.set_walk_speed(speed);
}

/// Changes the player's invulnerability ability.
#[api]
pub fn set_invulnerable(player: &Player, invulnerable: bool) {
    player.set_invulnerable(invulnerable);
}

/// Overrides this player's clock with a fixed time or an offset from world time.
#[api]
pub fn set_time(player: &Player, time: u64, relative: bool) {
    player.set_player_time(time, relative);
}

/// Resumes displaying the world's time.
#[api]
pub fn reset_time(player: &Player) {
    player.reset_player_time();
}

/// Returns the configured fixed time or offset in ticks, if set.
#[api]
#[must_use]
pub fn time_override(player: &Player) -> Option<u64> {
    player.get_player_time()
}

/// Returns true for relative offsets and when no clock override exists.
#[api]
#[must_use]
pub fn is_time_relative(player: &Player) -> bool {
    player.is_player_time_relative()
}

/// Returns the view distance requested by the client in chunks.
#[api]
#[must_use]
pub fn client_view_distance(player: &Player) -> u8 {
    player.config.load().view_distance.get()
}

/// Adds the other profile to this viewer's hidden player set.
#[api]
pub fn hide(player: &Player, other: &Player) {
    player.hide_player(other.gameprofile.id);
}

/// Removes the other profile from this viewer's hidden player set.
#[api]
pub fn show(player: &Player, other: &Player) {
    player.show_player(other.gameprofile.id);
}

/// Checks the viewer's hidden player set. This does not test line of sight.
#[api]
#[must_use]
pub fn can_see(player: &Player, other: &Player) -> bool {
    player.can_see(&other.gameprofile.id)
}

/// Changes the player's sort order in the player list.
#[api]
pub fn set_tab_list_order(player: &Player, order: i32) {
    player.set_tab_list_order(order);
}

/// Changes the latency shown in the player list without changing measured ping.
#[api]
pub fn set_tab_list_latency(player: &Player, latency_ms: i32) {
    player.set_tab_list_latency(latency_ms);
}

/// Controls whether the player appears in the player list.
#[api]
pub fn set_listed(player: &Player, listed: bool) {
    player.set_tab_list_listed(listed);
}

/// Returns whether the player is sleeping.
#[api]
#[must_use]
pub fn is_sleeping(player: &Player) -> bool {
    player.is_sleeping()
}

/// Returns whether this player is excluded from the sleep requirement.
#[api]
#[must_use]
pub fn is_sleeping_ignored(player: &Player) -> bool {
    player.sleeping_ignored.load(Ordering::Relaxed)
}

/// Controls whether to count this player toward the sleep requirement.
#[api]
pub fn set_sleeping_ignored(player: &Player, ignored: bool) {
    player.sleeping_ignored.store(ignored, Ordering::Relaxed);
}

/// Returns whether the player's movement is locked.
#[api]
#[must_use]
pub fn is_movement_locked(player: &Player) -> bool {
    player.is_movement_locked()
}

/// Locks or unlocks player movement.
#[api]
pub fn set_movement_locked(player: &Player, locked: bool) {
    player.set_movement_locked(locked);
}

/// Returns the current food level in hunger points.
#[api]
#[must_use]
pub fn food_level(player: &Player) -> u8 {
    player.get_food_level()
}

/// Requests a food level change. Event handlers can cancel or adjust the request.
#[api(blocking)]
pub fn set_food_level(player: &Player, food_level: u8) {
    player.set_food_level(food_level);
}

/// Returns the saturation available before food starts decreasing.
#[api]
#[must_use]
pub fn saturation(player: &Player) -> f32 {
    player.get_saturation()
}

/// Sets saturation and synchronizes the hunger display.
#[api]
pub fn set_saturation(player: &Player, saturation: f32) {
    player.set_saturation(saturation);
}

/// Returns the exhaustion accumulated since the last hunger adjustment.
#[api]
#[must_use]
pub fn exhaustion(player: &Player) -> f32 {
    player.get_exhaustion()
}

/// Sets accumulated exhaustion.
#[api]
pub fn set_exhaustion(player: &Player, exhaustion: f32) {
    player.set_exhaustion(exhaustion);
}

/// Resends health, food level and saturation to the client.
#[api]
pub fn sync_health(player: &Player) {
    player.send_health();
}

/// Plays a damage animation without applying damage.
#[api]
pub fn send_hurt_animation(player: &Player, yaw: f32) {
    player.send_hurt_animation(yaw);
}

/// Returns the player's experience level.
#[api]
#[must_use]
pub fn experience_level(player: &Player) -> i32 {
    player.experience_level.load(Ordering::Relaxed)
}

/// Returns the filled fraction of the current level's experience bar.
#[api]
#[must_use]
pub fn experience_progress(player: &Player) -> f32 {
    player.experience_progress.load()
}

/// Returns points earned within the current level.
#[api]
#[must_use]
pub fn experience_points(player: &Player) -> i32 {
    player.experience_points.load(Ordering::Relaxed)
}

/// Returns the full cost of the current level, including points already earned.
#[api]
#[must_use]
pub fn points_per_level(player: &Player) -> i32 {
    pumpkin_util::math::experience::points_in_level(experience_level(player))
}

/// Changes the level while retaining fractional progress.
#[api(blocking)]
pub fn set_experience_level(player: &Player, level: i32) {
    player.set_experience_level(level, true);
}

/// Changes points within the current level and updates the bar.
/// An unchanged point count succeeds without adjusting the bar. Other out-of-range values fail.
#[api(blocking)]
#[must_use]
pub fn set_experience_points(player: &Player, points: i32) -> bool {
    player.set_experience_points(points)
}

/// Adds or subtracts levels, resetting progress if the result would be negative.
#[api(blocking)]
pub fn add_experience_levels(player: &Player, levels: i32) {
    player.add_experience_levels(levels);
}

/// Adds or subtracts points across level boundaries and fires the experience change event.
#[api(blocking)]
pub fn add_experience_points(player: &Player, points: i32) {
    player.add_experience_points(points);
}

/// Returns whether the player is currently flying.
#[api]
#[must_use]
pub fn is_flying(player: &Player) -> bool {
    player.is_flying()
}

/// Changes flight state and clears accumulated fall distance when starting flight.
#[api]
pub fn set_flying(player: &Player, flying: bool) {
    player.set_flying(flying);
}

/// Returns the client's socket address, including its port.
#[api]
#[must_use]
pub fn socket_address(player: &Player) -> String {
    player.get_ip()
}

/// Returns the client port of the connection.
#[api]
#[must_use]
pub fn port(player: &Player) -> u16 {
    player.client.address().port()
}

/// Wakes the player and ends the current sleep session.
#[api(blocking)]
pub fn wake_up(player: &Player) {
    player.wake_up();
}

/// Respawns the player using the server's normal respawn path.
#[api]
pub async fn respawn(player: &Player) {
    Box::pin(player.respawn()).await;
}
