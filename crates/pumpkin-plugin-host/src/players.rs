use crate::permission::PermissionLevel;
use crate::{HostContext, HostResult, uuid::Uuid};
use pumpkin_core::entity::EntityBase;
use pumpkin_macros::api;
use std::sync::{Arc, atomic::Ordering};

pub const API_INTERFACE: &str = "player";

#[api(import = "common", name = "game-mode")]
pub type GameMode = pumpkin_util::GameMode;

#[api(import = "common", name = "hand")]
pub type Hand = crate::inventory::Hand;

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

/// Returns a snapshot of the players in this world. The caller keeps the world handle.
#[api(method = "players")]
#[must_use]
pub fn in_world(world: &World) -> Vec<Player> {
    crate::worlds::players(world)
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
#[api(resource_method)]
#[must_use]
pub fn as_entity(player: &Player) -> Entity {
    player.clone()
}

/// Returns the profile UUID, which persists across sessions.
#[api(resource_method)]
#[must_use]
pub fn profile_uuid(player: &Player) -> Uuid {
    player.gameprofile.id.into()
}

/// Returns the profile name without display formatting.
#[api(resource_method)]
#[must_use]
pub fn name(player: &Player) -> String {
    player.gameprofile.name.clone()
}

/// Returns the player's feet position in the current world.
#[api(resource_method)]
#[must_use]
pub fn feet_position(player: &Player) -> Position {
    player.position()
}

/// Returns the horizontal rotation in degrees.
#[api(resource_method)]
#[must_use]
pub fn yaw(player: &Player) -> f32 {
    player.get_entity().yaw.load()
}

/// Returns the vertical rotation in degrees.
#[api(resource_method)]
#[must_use]
pub fn pitch(player: &Player) -> f32 {
    player.get_entity().pitch.load()
}

/// Opens a handle to the world the player currently occupies.
#[api(resource_method)]
#[must_use]
pub fn current_world(player: &Player) -> World {
    player.world()
}

/// Returns the player's current game mode.
#[api(resource_method)]
#[must_use]
pub fn current_game_mode(player: &Player) -> GameMode {
    player.gamemode.load()
}

/// Requests a game mode change. Returns false if unchanged or cancelled.
#[api(blocking, resource_method)]
#[must_use]
pub fn set_game_mode(player: &Player, mode: GameMode) -> bool {
    player.set_gamemode(mode)
}

/// Returns the language code reported by the client.
#[api(resource_method)]
#[must_use]
pub fn locale(player: &Player) -> String {
    player.config.load().locale.clone()
}

/// Returns the latest measured round trip time in milliseconds.
#[api(resource_method)]
#[must_use]
pub fn ping_ms(player: &Player) -> u32 {
    player.ping.load(Ordering::Relaxed)
}

/// Returns the player's current command permission level.
#[api(resource_method)]
#[must_use]
pub fn command_level(player: &Player) -> PermissionLevel {
    player.permission_lvl.load().into()
}

/// Changes the player's permission level and refreshes available commands.
#[api(blocking, resource_method)]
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
#[api(resource_method)]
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
#[api(resource_method)]
pub fn unset_permission(ctx: &HostContext<'_>, player: &Player, node: &str) -> HostResult<()> {
    ctx.require_server()?
        .permission_manager
        .unset_permission(&player.gameprofile.id, node);
    Ok(())
}

/// Returns the explicit grant or denial, or none if the node has no override.
#[api(resource_method)]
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
#[api(blocking, resource_method)]
pub fn has_permission(ctx: &HostContext<'_>, player: &Player, node: &str) -> HostResult<bool> {
    Ok(player.has_permission(ctx.require_server()?, node))
}

/// Returns the formatted display name, including the fallback when unset.
#[api(resource_method)]
#[must_use]
pub fn display_name(player: &Player) -> TextComponent {
    player.get_display_name()
}

/// Sets the display name or clears the override. The caller retains the text handle.
#[api(resource_method)]
pub fn set_display_name(player: &Player, name: Option<&TextComponent>) {
    player.set_display_name(name.cloned());
}

/// Returns the custom player list name, if present.
#[api(resource_method)]
#[must_use]
pub fn tab_list_name(player: &Player) -> Option<TextComponent> {
    player.get_tab_list_name()
}

/// Sets or clears the player list name. The caller retains the text handle.
#[api(resource_method)]
pub fn set_tab_list_name(player: &Player, name: Option<&TextComponent>) {
    player.set_tab_list_name(name.cloned());
}

/// Returns the name of the player's current scoreboard team, if any.
#[api(resource_method)]
#[must_use]
pub fn team_name(player: &Player) -> Option<String> {
    player.get_team().map(|team| team.name)
}

/// Starts or replaces a cooldown for a group and updates the client overlay.
#[api(resource_method)]
pub fn start_cooldown(player: &Player, group: String, duration_ticks: i32) {
    player.start_cooldown(group, duration_ticks);
}

/// Returns the fraction remaining, from one at the start to zero when inactive.
#[api(resource_method)]
#[must_use]
pub fn cooldown_fraction(player: &Player, group: &str) -> f32 {
    player.get_cooldown(group)
}

/// Returns the remaining ticks, or none if the group is inactive.
#[api(resource_method)]
#[must_use]
pub fn cooldown_ticks(player: &Player, item_id: &str) -> Option<i32> {
    player.get_item_cooldown(item_id)
}

/// Checks whether a cooldown is active for the group.
#[api(resource_method)]
#[must_use]
pub fn is_on_cooldown(player: &Player, group: &str) -> bool {
    player.is_on_cooldown(group)
}

/// Allows or disallows flight without changing the player's game mode.
#[api(resource_method)]
pub fn set_flight_allowed(player: &Player, allowed: bool) {
    player.set_allow_flight(allowed);
}

/// Changes the flying speed sent in the player's abilities.
#[api(resource_method)]
pub fn set_fly_speed(player: &Player, speed: f32) {
    player.set_fly_speed(speed);
}

/// Changes the walking speed sent in the player's abilities.
#[api(resource_method)]
pub fn set_walk_speed(player: &Player, speed: f32) {
    player.set_walk_speed(speed);
}

/// Changes the player's invulnerability ability.
#[api(resource_method)]
pub fn set_invulnerable(player: &Player, invulnerable: bool) {
    player.set_invulnerable(invulnerable);
}

/// Overrides this player's clock with a fixed time or an offset from world time.
#[api(resource_method)]
pub fn set_time(player: &Player, time: u64, relative: bool) {
    player.set_player_time(time, relative);
}

/// Resumes displaying the world's time.
#[api(resource_method)]
pub fn reset_time(player: &Player) {
    player.reset_player_time();
}

/// Returns the configured fixed time or offset in ticks, if set.
#[api(resource_method)]
#[must_use]
pub fn time_override(player: &Player) -> Option<u64> {
    player.get_player_time()
}

/// Returns true for relative offsets and when no clock override exists.
#[api(resource_method)]
#[must_use]
pub fn is_time_relative(player: &Player) -> bool {
    player.is_player_time_relative()
}

/// Returns the view distance requested by the client in chunks.
#[api(resource_method)]
#[must_use]
pub fn client_view_distance(player: &Player) -> u8 {
    player.config.load().view_distance.get()
}

/// Adds the other profile to this viewer's hidden player set.
#[api(resource_method)]
pub fn hide(player: &Player, other: &Player) {
    player.hide_player(other.gameprofile.id);
}

/// Removes the other profile from this viewer's hidden player set.
#[api(resource_method)]
pub fn show(player: &Player, other: &Player) {
    player.show_player(other.gameprofile.id);
}

/// Checks the viewer's hidden player set. This does not test line of sight.
#[api(resource_method)]
#[must_use]
pub fn can_see(player: &Player, other: &Player) -> bool {
    player.can_see(&other.gameprofile.id)
}

/// Changes the player's sort order in the player list.
#[api(resource_method)]
pub fn set_tab_list_order(player: &Player, order: i32) {
    player.set_tab_list_order(order);
}

/// Changes the latency shown in the player list without changing measured ping.
#[api(resource_method)]
pub fn set_tab_list_latency(player: &Player, latency_ms: i32) {
    player.set_tab_list_latency(latency_ms);
}

/// Controls whether the player appears in the player list.
#[api(resource_method)]
pub fn set_listed(player: &Player, listed: bool) {
    player.set_tab_list_listed(listed);
}

/// Returns whether the player is sleeping.
#[api(resource_method)]
#[must_use]
pub fn is_sleeping(player: &Player) -> bool {
    player.is_sleeping()
}

/// Returns whether this player is excluded from the sleep requirement.
#[api(resource_method)]
#[must_use]
pub fn is_sleeping_ignored(player: &Player) -> bool {
    player.sleeping_ignored.load(Ordering::Relaxed)
}

/// Controls whether to count this player toward the sleep requirement.
#[api(resource_method)]
pub fn set_sleeping_ignored(player: &Player, ignored: bool) {
    player.sleeping_ignored.store(ignored, Ordering::Relaxed);
}

/// Returns whether the player's movement is locked.
#[api(resource_method)]
#[must_use]
pub fn is_movement_locked(player: &Player) -> bool {
    player.is_movement_locked()
}

/// Locks or unlocks player movement.
#[api(resource_method)]
pub fn set_movement_locked(player: &Player, locked: bool) {
    player.set_movement_locked(locked);
}

/// Returns the current food level in hunger points.
#[api(resource_method)]
#[must_use]
pub fn food_level(player: &Player) -> u8 {
    player.get_food_level()
}

/// Requests a food level change. Event handlers can cancel or adjust the request.
#[api(blocking, resource_method)]
pub fn set_food_level(player: &Player, food_level: u8) {
    player.set_food_level(food_level);
}

/// Returns the saturation available before food starts decreasing.
#[api(resource_method)]
#[must_use]
pub fn saturation(player: &Player) -> f32 {
    player.get_saturation()
}

/// Sets saturation and synchronizes the hunger display.
#[api(resource_method)]
pub fn set_saturation(player: &Player, saturation: f32) {
    player.set_saturation(saturation);
}

/// Returns the exhaustion accumulated since the last hunger adjustment.
#[api(resource_method)]
#[must_use]
pub fn exhaustion(player: &Player) -> f32 {
    player.get_exhaustion()
}

/// Sets accumulated exhaustion.
#[api(resource_method)]
pub fn set_exhaustion(player: &Player, exhaustion: f32) {
    player.set_exhaustion(exhaustion);
}

/// Resends health, food level and saturation to the client.
#[api(resource_method)]
pub fn sync_health(player: &Player) {
    player.send_health();
}

/// Plays a damage animation without applying damage.
#[api(resource_method)]
pub fn send_hurt_animation(player: &Player, yaw: f32) {
    player.send_hurt_animation(yaw);
}

/// Returns the player's experience level.
#[api(resource_method)]
#[must_use]
pub fn experience_level(player: &Player) -> i32 {
    player.experience_level.load(Ordering::Relaxed)
}

/// Returns the filled fraction of the current level's experience bar.
#[api(resource_method)]
#[must_use]
pub fn experience_progress(player: &Player) -> f32 {
    player.experience_progress.load()
}

/// Returns points earned within the current level.
#[api(resource_method)]
#[must_use]
pub fn experience_points(player: &Player) -> i32 {
    player.experience_points.load(Ordering::Relaxed)
}

/// Returns the full cost of the current level, including points already earned.
#[api(resource_method)]
#[must_use]
pub fn points_per_level(player: &Player) -> i32 {
    pumpkin_util::math::experience::points_in_level(experience_level(player))
}

/// Changes the level while retaining fractional progress.
#[api(blocking, resource_method)]
pub fn set_experience_level(player: &Player, level: i32) {
    player.set_experience_level(level, true);
}

/// Changes points within the current level and updates the bar.
/// An unchanged point count succeeds without adjusting the bar. Other out-of-range values fail.
#[api(blocking, resource_method)]
#[must_use]
pub fn set_experience_points(player: &Player, points: i32) -> bool {
    player.set_experience_points(points)
}

/// Adds or subtracts levels, resetting progress if the result would be negative.
#[api(blocking, resource_method)]
pub fn add_experience_levels(player: &Player, levels: i32) {
    player.add_experience_levels(levels);
}

/// Adds or subtracts points across level boundaries and fires the experience change event.
#[api(blocking, resource_method)]
pub fn add_experience_points(player: &Player, points: i32) {
    player.add_experience_points(points);
}

/// Returns whether the player is currently flying.
#[api(resource_method)]
#[must_use]
pub fn is_flying(player: &Player) -> bool {
    player.is_flying()
}

/// Changes flight state and clears accumulated fall distance when starting flight.
#[api(resource_method)]
pub fn set_flying(player: &Player, flying: bool) {
    player.set_flying(flying);
}

/// Returns the client's socket address, including its port.
#[api(resource_method)]
#[must_use]
pub fn socket_address(player: &Player) -> String {
    player.get_ip()
}

/// Returns the client port of the connection.
#[api(resource_method)]
#[must_use]
pub fn port(player: &Player) -> u16 {
    player.client.address().port()
}

/// Wakes the player and ends the current sleep session.
#[api(blocking, resource_method)]
pub fn wake_up(player: &Player) {
    player.wake_up();
}

/// Respawns the player using the server's normal respawn path.
#[api(resource_method)]
pub async fn respawn(player: &Player) {
    Box::pin(player.respawn()).await;
}

#[api(import = "common", name = "block-pos")]
pub type BlockPos = crate::world::BlockPos;

#[api(import = "player", name = "player-weather", structural)]
pub type PlayerWeather = pumpkin_core::entity::player::PlayerWeather;

/// A stored respawn point. The server checks the destination again on respawn.
#[api]
pub struct SpawnPoint {
    pub dimension: String,
    pub position: BlockPos,
    pub yaw: f32,
    pub pitch: f32,
    /// Allows respawning without a bed or respawn anchor.
    pub forced: bool,
}

/// Returns the stored respawn point with its orientation and force flag.
#[api(resource_method)]
#[must_use]
pub fn respawn_point(player: &Player) -> Option<SpawnPoint> {
    let point = player
        .respawn_point
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    point.as_ref().map(|p| SpawnPoint {
        dimension: p.dimension.minecraft_name.to_owned(),
        position: p.position,
        yaw: p.yaw,
        pitch: p.pitch,
        forced: p.force,
    })
}

/// Requests a new respawn point. Returns false for cancellation or an unchanged non-forced location.
#[api(blocking, resource_method)]
#[must_use]
pub fn set_respawn_point(
    player: &Player,
    world: &World,
    pos: BlockPos,
    yaw: f32,
    pitch: f32,
    forced: bool,
) -> bool {
    player.set_respawn_point(world.dimension.clone(), pos, yaw, pitch, forced)
}

/// Removes this player's stored respawn point.
#[api(resource_method)]
pub fn clear_respawn_point(player: &Player) {
    *player
        .respawn_point
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    player.respawn_location.store(None);
}

/// Returns the dimension and block position of the player's last death, if recorded.
#[api(resource_method)]
#[must_use]
pub fn last_death_location(player: &Player) -> Option<(String, BlockPos)> {
    player
        .last_death_location
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}

/// Puts the player to sleep at the head of a bed without checking normal sleep conditions.
#[api(resource_method)]
pub fn sleep(player: &Player, pos: BlockPos) {
    player.sleep(pos);
}

/// Sets this player's weather override without changing the world.
#[api(resource_method)]
pub fn set_weather(player: &Player, weather: PlayerWeather) {
    player.set_player_weather(weather);
}

/// Clears this player's weather override.
#[api(resource_method)]
pub fn reset_weather(player: &Player) {
    player.reset_player_weather();
}

/// Returns none when this player follows world weather.
#[api(resource_method)]
#[must_use]
pub fn weather_override(player: &Player) -> Option<PlayerWeather> {
    player.get_player_weather()
}

/// Sets the compass target without changing where the player respawns.
#[api(resource_method)]
pub fn set_compass_target(player: &Player, pos: BlockPos) {
    player.set_compass_target(pos);
}

/// Returns none for an unset target. The origin is a valid target.
#[api(resource_method)]
#[must_use]
pub fn compass_target(player: &Player) -> Option<BlockPos> {
    player.get_compass_target()
}

/// Shows this player a block state without changing the world. Rejects unknown registry IDs.
#[api(resource_method)]
pub fn send_block_change(player: &Player, pos: BlockPos, state_id: u16) -> Result<(), String> {
    let state = pumpkin_data::BlockStateId::new(state_id).ok_or("Invalid BlockStateId")?;
    player.send_block_change(pos, state.as_u16());
    Ok(())
}

/// Restores the world block for this player. Unloaded positions appear as air.
#[api(resource_method)]
pub fn reset_block_change(player: &Player, pos: BlockPos) {
    player.reset_block_change(pos);
}

/// Shows block breaking progress to the Java client. Values outside zero to one clear the cracks.
#[api(resource_method)]
pub fn send_block_damage(player: &Player, pos: BlockPos, progress: f32) {
    let stage = if (0.0..=1.0).contains(&progress) {
        (progress * 10.0).floor().clamp(0.0, 9.0) as i8
    } else {
        -1
    };
    player.try_send_client_packet(
        &pumpkin_protocol::java::client::play::CSetBlockDestroyStage::new(
            player.entity_id().into(),
            pos,
            stage,
        ),
    );
}

/// Opens the book held in the selected hand.
#[api(resource_method)]
pub fn open_book(player: &Player, hand: Hand) {
    player.open_book(hand);
}

/// Requests the editor for one side of a sign. The open event can cancel the request.
#[api(blocking, resource_method)]
pub fn open_sign_editor(player: &Player, pos: BlockPos, is_front_text: bool) {
    player.open_sign_editor(pos, is_front_text);
}

/// Broadcasts a swing of the specified hand.
#[api(blocking, resource_method)]
pub fn swing_hand(player: &Player, hand: Hand) {
    player.swing_hand(hand, true);
}

/// Returns the zero-based index of the selected hotbar slot.
#[api(resource_method)]
#[must_use]
pub fn selected_slot(player: &Player) -> u8 {
    player.inventory.get_selected_slot()
}

/// Returns whether a screen other than the player's own inventory is open.
#[api(resource_method)]
#[must_use]
pub fn has_open_inventory(player: &Player) -> bool {
    let current = player
        .current_screen_handler
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let own: Arc<std::sync::Mutex<dyn pumpkin_inventory::screen_handler::ScreenHandler>> =
        player.player_screen_handler.clone();
    !Arc::ptr_eq(&current, &own)
}

/// Requests a velocity change through the cancellable player event and updates the client.
#[api(blocking, resource_method)]
pub fn set_velocity(player: &Player, velocity: Position) {
    player.set_velocity(velocity);
}

/// Applies horizontal knockback through the entity events and marks velocity for synchronization.
#[api(blocking, resource_method)]
pub fn apply_knockback(player: &Player, strength: f64, x: f64, z: f64) {
    player.apply_knockback(strength, x, z);
}

/// Updates sprinting and its movement speed modifier together.
#[api(resource_method)]
pub fn set_sprinting(player: &Player, sprinting: bool) {
    player.set_sprinting(sprinting);
}

/// Runs the world change event and waits for the transfer. Omitted angles use the destination spawn.
/// For a normal teleport within the same world use entity-movement.teleport instead.
#[api(resource_method)]
pub async fn change_world(
    player: &Player,
    world: &World,
    position: Position,
    yaw: Option<f32>,
    pitch: Option<f32>,
) {
    Box::pin(player.teleport_world(world.clone(), position, yaw, pitch)).await;
}

#[api(import = "statistics")]
pub type StatisticCategory = pumpkin_data::statistic::StatisticCategory;
#[api(import = "statistics")]
pub type CustomStatistic = pumpkin_data::statistic::CustomStatistic;

/// Reads a statistic by its category and registry ID. Missing entries return zero.
#[api(resource_method)]
#[must_use]
pub fn statistic(player: &Player, category: StatisticCategory, stat_id: i32) -> i32 {
    player.get_stat(category, stat_id)
}

/// Replaces the counter directly without firing an increment event.
#[api(resource_method)]
pub fn set_statistic(player: &Player, category: StatisticCategory, stat_id: i32, value: i32) {
    player.set_stat(category, stat_id, value);
}

/// Adds a signed amount. A statistic increment event can adjust or cancel the change.
#[api(blocking, resource_method)]
pub fn increment_statistic(
    player: &Player,
    category: StatisticCategory,
    stat_id: i32,
    amount: i32,
) {
    player.increment_stat(category, stat_id, amount);
}

/// Reads a named statistic such as deaths or play time.
#[api(resource_method)]
#[must_use]
pub fn custom_statistic_value(player: &Player, stat: CustomStatistic) -> i32 {
    player.get_custom_stat(stat)
}

/// Replaces a named counter without firing an increment event.
#[api(resource_method)]
pub fn set_custom_statistic(player: &Player, stat: CustomStatistic, value: i32) {
    player.set_custom_stat(stat, value);
}

/// Adds to a named counter through the same increment event as a registry statistic.
#[api(blocking, resource_method)]
pub fn increment_custom_statistic(player: &Player, stat: CustomStatistic, amount: i32) {
    player.increment_custom_stat(stat, amount);
}

/// Sends the current statistics to the Java client.
#[api(resource_method)]
pub fn send_stats(player: &Player) {
    player.send_stats();
}

#[api(import = "world", name = "ray-trace-block-result")]
pub type BlockHit = crate::world_queries::BlockHit;
#[api(import = "world", mapped)]
pub type RayTraceEntityResult = crate::world_queries::RayTraceEntityResult;

/// Lists the player's active post-processing shaders in application order.
#[api(resource_method)]
#[must_use]
pub fn post_effects(player: &Player) -> Vec<String> {
    player.get_post_effects()
}

/// Checks for an exact shader identifier.
#[api(resource_method)]
#[must_use]
pub fn has_post_effect(player: &Player, effect: &str) -> bool {
    player.has_post_effect(effect)
}

/// Appends a shader and synchronizes the list. Returns false for duplicates.
#[api(blocking, resource_method)]
pub fn add_post_effect(player: &Player, effect: String) -> bool {
    player.add_post_effect(effect)
}

/// Removes a shader and synchronizes the list if it was present.
#[api(blocking, resource_method)]
pub fn remove_post_effect(player: &Player, effect: &str) -> bool {
    player.remove_post_effect(effect)
}

/// Clears the shader list and returns the number removed.
#[api(blocking, resource_method)]
pub fn clear_post_effects(player: &Player) -> u32 {
    player.clear_post_effects() as u32
}

/// Resends the current shaders without changing them.
#[api(blocking, resource_method)]
pub fn send_post_effects(player: &Player) {
    player.send_post_effects();
}

/// Attempts an immediate block break with events. Reach and mining progress are not checked.
#[api(blocking, resource_method)]
pub fn break_block(player: &Player, pos: BlockPos) -> bool {
    player.break_block(&player.world(), &pos)
}

/// Checks whether the current tool can harvest the block at this position.
#[api(resource_method)]
#[must_use]
pub fn can_harvest_block(player: &Player, pos: BlockPos) -> bool {
    let (block, state) = player.world().get_block_and_state(&pos);
    player.can_harvest(state, block)
}

/// Computes the player's mining speed for the block at this position.
#[api(resource_method)]
#[must_use]
pub fn mining_speed(player: &Player, pos: BlockPos) -> f32 {
    player.get_mining_speed(player.world().get_block(&pos))
}

fn sight_line(player: &Player, distance: f64) -> (Position, Position) {
    let entity = &player.living_entity.entity;
    let start = entity.get_eye_pos();
    (start, start + entity.get_looking_vector() * distance)
}

/// Traces from eye level up to the given distance in blocks, optionally including fluids.
#[api(resource_method)]
#[must_use]
pub fn trace_block(player: &Player, max_distance: f64, include_fluids: bool) -> Option<BlockHit> {
    let (start, end) = sight_line(player, max_distance);
    crate::world_queries::trace_block(&player.world(), start, end, include_fluids)
}

/// Returns the nearest other entity along the sight line, ignoring block occlusion.
/// The caller owns the entity handle in the result.
#[api(resource_method)]
#[must_use]
pub fn trace_entity(player: &Player, max_distance: f64) -> Option<RayTraceEntityResult> {
    let (start, end) = sight_line(player, max_distance);
    crate::world_queries::trace_entities(&player.world(), start, end)
        .into_iter()
        .find(|(other, _, _)| other.get_entity().entity_id != player.living_entity.entity.entity_id)
}

#[api(resource = "inventory")]
pub type PlayerInventory = Player;
#[api(resource = "inventory")]
pub type Inventory = crate::inventory::InventoryProvider;
#[api(resource = "item-stack")]
pub type ItemStack = crate::item_stack::SharedStack;
#[api(import = "world", name = "equipment-slot")]
pub type EquipmentSlot = crate::living::EquipmentSlot;

/// Opens a live inventory handle covering the hotbar, storage, equipment and cursor.
/// Dropping the handle leaves the player's items intact.
#[api(resource_method)]
#[must_use]
pub fn storage(player: &Player) -> PlayerInventory {
    player.clone()
}

/// Returns the player's persistent ender chest without opening a screen.
#[api(resource_method)]
#[must_use]
pub fn ender_chest(player: &Player) -> Inventory {
    Inventory::PlayerEnderChest(player.clone())
}

/// Opens the player's own ender chest screen.
#[api(blocking, resource_method)]
pub fn open_ender_chest(player: &Player) {
    player.open_ender_chest();
}

/// Closes the active container or plugin screen.
#[api(blocking, resource_method)]
pub fn close_inventory(player: &Player) {
    player.close_handled_screen();
}

/// Drops one item from the selected slot, or the entire stack when requested.
#[api(blocking, resource_method)]
pub fn drop_held_item(player: &Player, drop_all: bool) {
    player.drop_held_item(drop_all);
}

/// Drops a copy of the borrowed stack just below the player's eyes.
#[api(blocking, resource_method)]
pub fn drop_item(player: &Player, item: &ItemStack) {
    let stack = item.blocking_lock().clone();
    if !stack.is_empty() {
        player.drop_item(stack);
    }
}

/// Applies durability damage through player events and returns whether the slot became empty.
#[api(blocking, resource_method)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "The generated binding passes a converted equipment slot by value"
)]
pub fn damage_equipment(player: &Player, slot: EquipmentSlot, amount: i32) -> bool {
    let Some(index) = player.inventory().equipment_slot_index(&slot) else {
        return false;
    };
    if player.inventory().get_slot(index).is_empty() {
        return false;
    }
    player.damage_item_in_slot(&slot, amount);
    player.inventory().get_slot(index).is_empty()
}

/// Applies player durability rules to a borrowed stack. Returns true if it broke.
///
/// Changes are visible through the same handle and do not modify an inventory slot.
/// Returns an error if the stack changed while damage events ran.
#[api(blocking, resource_method)]
pub fn damage_stack(player: &Player, item: &ItemStack, amount: i32) -> Result<bool, String> {
    use pumpkin_data::item_stack::DamageResult;
    let original = item.blocking_lock().clone();
    let mut stack = original.clone();
    let result = player.damage_item_stack(&mut stack, amount);
    if result != DamageResult::Untouched {
        let mut current = item.blocking_lock();
        if !current.are_equal(&original) {
            return Err("Stack changed during damage events".into());
        }
        *current = stack;
    }
    Ok(result == DamageResult::Broken)
}

#[api(resource = "world")]
pub type LivingEntity = crate::living::LivingEntity;
#[api(import = "status-effect", name = "status-effect-type")]
pub type EffectType = crate::living::StatusEffectType;

/// Returns an independent handle for health, damage, healing and status effects.
/// Dropping either handle leaves the other valid.
#[api(resource_method)]
#[must_use]
pub fn as_living(player: &Player) -> LivingEntity {
    player.clone()
}

/// Resets mining progress and applies out-of-world damage through the normal damage pipeline.
#[api(blocking, resource_method)]
pub fn kill(player: &Player) {
    player.kill();
}

/// Sends a removal to the player even if the effect is only visible on the client.
#[api(resource_method)]
pub fn remove_effect(player: &Player, effect: EffectType) {
    if let Some(kind) = pumpkin_data::effect::StatusEffect::from_name(effect.to_name()) {
        player.remove_effect(kind);
    }
}

/// Notifies the player of each active effect before removing them.
#[api(resource_method)]
pub fn clear_effects(player: &Player) {
    player.remove_all_effects();
}

#[api(import = "player", name = "player-abilities", structural)]
pub type PlayerAbilities = pumpkin_core::entity::player::Abilities;
#[api(import = "player", name = "player-skin", structural)]
pub type PlayerSkin = Textures;
#[api(import = "player", name = "skin-parts")]
pub type SkinParts = u8;

pub struct Textures {
    pub value: String,
    pub signature: Option<String>,
}

/// Reads a consistent snapshot of flight, damage immunity and building abilities.
#[api(resource_method)]
#[must_use]
pub fn abilities(player: &Player) -> PlayerAbilities {
    *player
        .abilities
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Replaces all abilities and sends the update without changing the game mode.
#[api(resource_method)]
pub fn set_abilities(player: &Player, abilities: PlayerAbilities) {
    *player
        .abilities
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = abilities;
    player.send_abilities_update();
}

/// Returns the profile's encoded textures and optional signature, if present.
#[api(resource_method)]
#[must_use]
pub fn skin(player: &Player) -> Option<PlayerSkin> {
    player
        .gameprofile
        .properties
        .load()
        .iter()
        .find(|p| p.name.as_ref() == "textures")
        .map(|p| Textures {
            value: p.value.to_string(),
            signature: p.signature.as_deref().map(str::to_owned),
        })
}

/// Replaces the profile's texture property. Connected clients do not reload it automatically.
#[api(resource_method)]
pub fn set_skin(player: &Player, skin: PlayerSkin) {
    let property = pumpkin_protocol::Property {
        name: "textures".into(),
        value: skin.value.into(),
        signature: skin.signature.map(Into::into),
    };
    player.gameprofile.properties.rcu(|current| {
        let mut next = (**current).clone();
        next.retain(|p| p.name.as_ref() != "textures");
        next.push(property.clone());
        next
    });
}

/// Reads the visible outer skin layers selected in client settings.
#[api(resource_method)]
#[must_use]
pub fn visible_skin_parts(player: &Player) -> SkinParts {
    player.config.load().skin_parts
}

/// Synchronizes outer skin layers until the client next updates its settings.
#[api(resource_method)]
pub fn set_skin_parts(player: &Player, parts: SkinParts) {
    player.config.rcu(|current| {
        let mut next = (**current).clone();
        next.skin_parts = parts;
        next
    });
    player.send_client_information();
}

#[api(resource = "player")]
pub type JavaPlayer = Player;
#[api(resource = "player")]
pub type BedrockPlayer = Player;

/// Opens an independent Java client handle. Other editions and simulated players return none.
#[api(resource_method)]
#[must_use]
pub fn as_java(player: &Player) -> Option<JavaPlayer> {
    player.client.java().map(|_| player.clone())
}

/// Opens an independent Bedrock client handle. Other editions and simulated players return none.
#[api(resource_method)]
#[must_use]
pub fn as_bedrock(player: &Player) -> Option<BedrockPlayer> {
    player.client.bedrock().map(|_| player.clone())
}

#[api(import = "player", mapped)]
pub type ServerLink = crate::server_control::ServerLink;

/// Replaces this player's pause menu links. Custom labels transfer ownership of their text.
#[api(resource_method)]
pub fn set_server_links(player: &Player, links: Vec<ServerLink>) {
    crate::server_control::with_protocol_links(links, |view| player.set_server_links(view));
}

/// Queues a server transfer. Success does not imply that the destination accepted the player.
#[api(blocking, resource_method)]
pub fn transfer(player: &Player, host: &str, port: u16) -> bool {
    player.transfer(host, port).is_some()
}

/// Dispatches a command using the player's permissions. A leading slash is optional.
/// Parse errors and command feedback go to the player.
#[api(blocking, resource_method)]
pub fn execute_command(ctx: &HostContext<'_>, player: &Player, command: &str) -> HostResult<()> {
    let server = ctx.require_server()?;
    let source = player.get_command_source(server);
    server
        .command_dispatcher
        .load()
        .handle_command(&source, command.strip_prefix('/').unwrap_or(command));
    Ok(())
}

/// Broadcasts decorated chat as the player. A leading slash dispatches a command instead.
#[api(blocking, resource_method)]
pub fn chat(ctx: &HostContext<'_>, player: &Player, message: &str) -> HostResult<()> {
    if message.starts_with('/') {
        return execute_command(ctx, player, message);
    }
    let server = ctx.require_server()?;
    let name = &player.gameprofile.name;
    let decorated =
        TextComponent::chat_decorated(&server.advanced_config.chat.format, name, message);
    server.broadcast_message(&decorated, &TextComponent::text(name.clone()), 0, None);
    Ok(())
}

pub(crate) async fn kick_cancelled(player: &Player, reason: String) -> bool {
    use pumpkin_core::plugin::api::events::player::player_kick::PlayerKickEvent;

    let world = player.world();
    let Some(server) = world.server.upgrade() else {
        return false;
    };
    let Some(target) = world.get_player_by_uuid(player.gameprofile.id) else {
        return false;
    };
    // The event can cancel the disconnect. Keep the original platform-specific payload.
    let event = PlayerKickEvent::new(target, reason);
    server.plugin_manager.fire(&server, event).await.cancelled
}
