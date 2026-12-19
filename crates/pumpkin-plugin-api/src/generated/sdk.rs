#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::player::BedrockPlayer {
    ///Returns settings reported at login. Client-supplied device identifiers are not proof of identity.
    #[inline]
    pub fn settings(&self) -> crate::host::bedrock_clients::BedrockPlayerSettings {
        crate::host::bedrock_clients::settings(self)
    }
    ///Returns the Minecraft version negotiated for this Bedrock connection.
    #[inline]
    pub fn version(&self) -> crate::host::bedrock_clients::BedrockMinecraftVersion {
        crate::host::bedrock_clients::version(self)
    }
    ///Returns the Bedrock wire protocol number.
    #[inline]
    pub fn protocol_version(&self) -> u32 {
        crate::host::bedrock_clients::protocol_version(self)
    }
    ///Identifies this connection until the player disconnects.
    #[inline]
    pub fn connection_id(&self) -> u64 {
        crate::host::bedrock_clients::connection_id(self)
    }
    ///Opens the player's private Bedrock scoreboard view.
    #[inline]
    pub fn private_scoreboard(&self) -> crate::host::bedrock_clients::BedrockScoreboard {
        crate::host::bedrock_clients::private_scoreboard(self)
    }
    ///Restores the world scoreboard for this player.
    #[inline]
    pub fn reset_scoreboard(&self) {
        crate::host::bedrock_clients::reset_scoreboard(self)
    }
    ///Reads a Bedrock actor metadata flag without changing the underlying gameplay state.
    #[inline]
    pub fn status_flag(
        &self,
        flag: crate::host::bedrock_clients::BedrockStatusFlag,
    ) -> bool {
        crate::host::bedrock_clients::status_flag(self, flag)
    }
    ///Updates the actor flag and sends the two flag words only to this player.
    #[inline]
    pub async fn set_status_flag(
        &self,
        flag: crate::host::bedrock_clients::BedrockStatusFlag,
        value: bool,
    ) {
        crate::host::bedrock_clients::set_status_flag(self, flag, value).await
    }
    /**Advertises the available packs and world template to this connection.
Completion does not imply that the client accepted or downloaded the packs.*/
    #[inline]
    pub async fn send_resource_packs_info(
        &self,
        info: crate::host::bedrock_clients::BedrockResourcePacksInfo,
    ) {
        crate::host::bedrock_clients::send_resource_packs_info(self, info).await
    }
    /**Requests a disconnect through the cancellable player kick event.
Listeners receive the original message even if the client message is suppressed.*/
    #[inline]
    pub async fn kick(&self, options: crate::host::bedrock_clients::BedrockKickOptions) {
        crate::host::bedrock_clients::kick(self, options).await
    }
    /**Sends a form localized for the receiving player and returns its response ID.
All text handles in the form transfer to the host.*/
    #[inline]
    pub async fn open_form(&self, form: crate::host::bedrock_clients::Form) -> u32 {
        crate::host::bedrock_clients::open_form(self, form).await
    }
    /**Sends a typed game packet through the normal translation and event path.
Reports encoding errors. Event handlers can still cancel delivery.*/
    #[inline]
    pub async fn send_packet(
        &self,
        packet: crate::host::bedrock_clients::ClientboundPacket,
    ) -> ::core::result::Result<(), String> {
        crate::host::bedrock_clients::send_packet(self, packet).await
    }
    /**Queues a client-version game packet directly, bypassing observation and translation.
The payload excludes the packet ID and length. Returns whether it was queued.*/
    #[inline]
    pub fn send_raw_packet(&self, packet_id: u16, payload: &[u8]) -> bool {
        crate::host::bedrock_clients::send_raw_packet(self, packet_id, payload)
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::player::JavaPlayer {
    ///Returns a consistent snapshot of the latest client preferences.
    #[inline]
    pub fn settings(&self) -> crate::host::java_clients::JavaPlayerSettings {
        crate::host::java_clients::settings(self)
    }
    ///Returns the Minecraft version negotiated for this Java connection.
    #[inline]
    pub fn version(&self) -> crate::host::java_clients::JavaMinecraftVersion {
        crate::host::java_clients::version(self)
    }
    ///Identifies this connection until the player disconnects.
    #[inline]
    pub fn connection_id(&self) -> u64 {
        crate::host::java_clients::connection_id(self)
    }
    ///Returns the client-reported brand or an empty string before it arrives.
    #[inline]
    pub fn brand(&self) -> String {
        crate::host::java_clients::brand(self)
    }
    ///Returns the server address supplied by the client during the handshake.
    #[inline]
    pub fn server_address(&self) -> String {
        crate::host::java_clients::server_address(self)
    }
    ///Opens the player's scoreboard view. Reading it does not replace the world scoreboard.
    #[inline]
    pub fn private_scoreboard(&self) -> crate::host::java_clients::Scoreboard {
        crate::host::java_clients::private_scoreboard(self)
    }
    ///Restores the world scoreboard for this player.
    #[inline]
    pub fn reset_scoreboard(&self) {
        crate::host::java_clients::reset_scoreboard(self)
    }
    ///Requests deletion for this connection using a full 256-byte message signature.
    #[inline]
    pub fn delete_message(
        &self,
        signature: &[u8],
    ) -> ::core::result::Result<(), String> {
        crate::host::java_clients::delete_message(self, signature)
    }
    ///Requests deletion by a zero-based index in this client's signature cache.
    #[inline]
    pub fn delete_cached_message(
        &self,
        index: i32,
    ) -> ::core::result::Result<(), String> {
        crate::host::java_clients::delete_cached_message(self, index)
    }
    ///Sends a game event to this client only. The event determines how the client interprets the value.
    #[inline]
    pub fn send_game_event(
        &self,
        event: crate::host::java_clients::ClientGameEvent,
        value: f32,
    ) {
        crate::host::java_clients::send_game_event(self, event, value)
    }
    ///Triggers a status or animation for an entity known to this client, without changing server state.
    #[inline]
    pub fn send_entity_status(
        &self,
        entity_id: i32,
        status: crate::host::java_clients::EntityStatus,
    ) {
        crate::host::java_clients::send_entity_status(self, entity_id, status)
    }
    ///Sends a plugin message on a namespaced channel. Supply the payload without packet framing.
    #[inline]
    pub async fn send_custom_payload(&self, channel: String, data: ::std::vec::Vec<u8>) {
        crate::host::java_clients::send_custom_payload(self, channel, data).await
    }
    /**Requests a resource pack and consumes the optional prompt text.
Returning from this call does not mean the client accepted or loaded the pack.*/
    #[inline]
    pub async fn send_resource_pack(
        &self,
        pack: crate::host::java_clients::JavaResourcePack,
    ) {
        crate::host::java_clients::send_resource_pack(self, pack).await
    }
    ///Requests removal of the server pack with the given UUID, leaving other packs active.
    #[inline]
    pub async fn remove_resource_pack(&self, id: crate::host::java_clients::Uuid) {
        crate::host::java_clients::remove_resource_pack(self, id).await
    }
    ///Requests removal of all server resource packs for this connection.
    #[inline]
    pub async fn clear_resource_packs(&self) {
        crate::host::java_clients::clear_resource_packs(self).await
    }
    /**Requests a disconnect through the cancellable player kick event.
The reason text is consumed even when a listener cancels the kick.*/
    #[inline]
    pub async fn kick(&self, options: crate::host::java_clients::JavaKickOptions) {
        crate::host::java_clients::kick(self, options).await
    }
    /**Consumes the dialog and its nested resources, even when a show event cancels delivery.
The client must be in the configuration or play phase to receive it.*/
    #[inline]
    pub async fn show_dialog(&self, dialog: crate::host::java_clients::Dialog) {
        crate::host::java_clients::show_dialog(self, dialog).await
    }
    ///Requests dismissal of the current dialog unless the clear event is cancelled.
    #[inline]
    pub async fn clear_dialog(&self) {
        crate::host::java_clients::clear_dialog(self).await
    }
    /**Queues a typed packet for normal observation and version translation.
Returns false if encoding or queueing failed. A later event can still cancel delivery.*/
    #[inline]
    pub fn send_packet(
        &self,
        packet: &crate::host::java_clients::ClientboundPacket,
    ) -> bool {
        crate::host::java_clients::send_packet(self, packet)
    }
    /**Queues a client-version packet directly, bypassing observation and translation.
The payload excludes the packet ID and length. Returns whether it was queued.*/
    #[inline]
    pub fn send_raw_packet(&self, packet_id: i32, payload: &[u8]) -> bool {
        crate::host::java_clients::send_raw_packet(self, packet_id, payload)
    }
    /**Queues a server-version `VarInt` packet ID and payload without a length prefix.
Skips ordinary packet observation but still translates for older clients.
Returns whether the packet was queued.*/
    #[inline]
    pub fn send_unobserved(&self, data: &[u8]) -> bool {
        crate::host::java_clients::send_unobserved(self, data)
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::player::Player {
    ///Returns none for an unknown advancement. An unstarted one lists all criteria as remaining.
    #[inline]
    pub fn advancement_progress(
        &self,
        advancement_id: &str,
    ) -> ::core::option::Option<crate::host::advancement::AdvancementProgress> {
        crate::host::advancement::progress(self, advancement_id)
    }
    ///Returns false for unknown or incomplete advancements.
    #[inline]
    pub fn is_advancement_complete(&self, advancement_id: &str) -> bool {
        crate::host::advancement::is_complete(self, advancement_id)
    }
    ///Lists the identifiers of completed advancements in no particular order.
    #[inline]
    pub fn completed_advancement_ids(&self) -> ::std::vec::Vec<String> {
        crate::host::advancement::completed_ids(self)
    }
    ///Returns the selected root advancement, if any.
    #[inline]
    pub fn selected_advancement_tab(&self) -> ::core::option::Option<String> {
        crate::host::advancement::selected_tab(self)
    }
    ///Selects a root advancement with display data. Missing or invalid identifiers clear the selection.
    #[inline]
    pub fn set_selected_advancement_tab(&self, tab_id: ::core::option::Option<&str>) {
        crate::host::advancement::set_selected_tab(self, tab_id)
    }
    ///Grants a criterion and returns whether the player's progress changed.
    #[inline]
    pub async fn award_advancement_criterion(
        &self,
        advancement_id: String,
        criterion: String,
    ) -> bool {
        crate::host::advancement::award_criterion(self, advancement_id, criterion).await
    }
    ///Grants the remaining criteria of an incomplete advancement and applies its rewards once.
    #[inline]
    pub async fn award_advancement(&self, advancement_id: String) -> bool {
        crate::host::advancement::award(self, advancement_id).await
    }
    ///Revokes a criterion and returns whether the player's progress changed.
    #[inline]
    pub fn revoke_advancement_criterion(
        &self,
        advancement_id: &str,
        criterion: &str,
    ) -> bool {
        crate::host::advancement::revoke_criterion(self, advancement_id, criterion)
    }
    ///Removes all awarded criteria, including partial progress, without reclaiming rewards.
    #[inline]
    pub fn revoke_advancement(&self, advancement_id: &str) -> bool {
        crate::host::advancement::revoke(self, advancement_id)
    }
    /**Bans a player's profile or current IP without requiring the guest to look up either.
An IP ban can disconnect all players sharing the address. Simulated players have no IP.*/
    #[inline]
    pub async fn ban(
        &self,
        target: crate::host::bans::BanTarget,
        options: crate::host::bans::BanOptions,
    ) {
        crate::host::bans::ban_connected(self, target, options).await
    }
    /**Overrides one equipment slot for this viewer without changing the entity's inventory.
A missing stack clears the displayed slot. The caller keeps the supplied stack.*/
    #[inline]
    pub async fn show_equipment(
        &self,
        entity_id: i32,
        slot: crate::host::player_effects::EquipmentSlot,
        item: ::core::option::Option<&crate::host::player_effects::ItemStack>,
    ) {
        crate::host::player_effects::show_equipment(self, entity_id, slot, item).await
    }
    ///Sends a system message to chat, or to the action bar when overlay is true.
    #[inline]
    pub fn send_system_message(
        &self,
        text: &crate::host::player_effects::TextComponent,
        overlay: bool,
    ) {
        crate::host::player_effects::send_system_message(self, text, overlay)
    }
    ///Updates both ends of the player list. The same text handle may be used twice.
    #[inline]
    pub fn set_tab_list_header_footer(
        &self,
        header: &crate::host::player_effects::TextComponent,
        footer: &crate::host::player_effects::TextComponent,
    ) {
        crate::host::player_effects::set_tab_list_header_footer(self, header, footer)
    }
    ///Displays the main title using the current animation timings.
    #[inline]
    pub fn show_title(&self, text: &crate::host::player_effects::TextComponent) {
        crate::host::player_effects::show_title(self, text)
    }
    ///Sets the subtitle displayed with the main title.
    #[inline]
    pub fn show_subtitle(&self, text: &crate::host::player_effects::TextComponent) {
        crate::host::player_effects::show_subtitle(self, text)
    }
    ///Shows a short message above the hotbar.
    #[inline]
    pub fn show_action_bar(&self, text: &crate::host::player_effects::TextComponent) {
        crate::host::player_effects::show_action_bar(self, text)
    }
    ///Sets title fade-in, display and fade-out durations in ticks.
    #[inline]
    pub fn set_title_times(&self, fade_in: i32, stay: i32, fade_out: i32) {
        crate::host::player_effects::set_title_times(self, fade_in, stay, fade_out)
    }
    ///Clears the current title and restores the default timings.
    #[inline]
    pub fn reset_title(&self) {
        crate::host::player_effects::reset_title(self)
    }
    ///Attaches the camera to an entity. Omit the target to return to the player's perspective.
    #[inline]
    pub fn set_camera(
        &self,
        target: ::core::option::Option<&crate::host::player_effects::Entity>,
    ) {
        crate::host::player_effects::set_camera(self, target)
    }
    ///Returns the camera target's network ID, or the player's own ID when detached.
    #[inline]
    pub fn camera_entity_id(&self) -> i32 {
        crate::host::player_effects::camera_entity_id(self)
    }
    ///Rotates the Java client's view toward a world position from the player's eyes.
    #[inline]
    pub fn look_at(&self, target: crate::host::player_effects::Position) {
        crate::host::player_effects::look_at(self, target)
    }
    ///Updates the Java client's chat suggestions. Replace with an empty list to clear them.
    #[inline]
    pub fn update_chat_completions(
        &self,
        action: crate::host::player_effects::CompletionAction,
        completions: &[String],
    ) {
        crate::host::player_effects::update_chat_completions(self, action, completions)
    }
    ///Plays a built-in sound at a position or at the player's feet. Omit the seed for a random variant.
    #[inline]
    pub fn play_sound(
        &self,
        sound: crate::host::player_effects::Sound,
        category: crate::host::player_effects::SoundCategory,
        pos: ::core::option::Option<crate::host::player_effects::Position>,
        volume: f32,
        pitch: f32,
        seed: ::core::option::Option<i64>,
    ) {
        crate::host::player_effects::play_sound(
            self,
            sound,
            category,
            pos,
            volume,
            pitch,
            seed,
        )
    }
    ///Plays a named resource pack sound. Omit the position to use the player's feet.
    #[inline]
    pub fn play_custom_sound(
        &self,
        sound_name: &str,
        category: crate::host::player_effects::SoundCategory,
        pos: ::core::option::Option<crate::host::player_effects::Position>,
        volume: f32,
        pitch: f32,
    ) {
        crate::host::player_effects::play_custom_sound(
            self,
            sound_name,
            category,
            pos,
            volume,
            pitch,
        )
    }
    ///Plays a Java sound that follows the entity with the specified network ID.
    #[inline]
    pub fn play_entity_sound(
        &self,
        entity_id: i32,
        sound: crate::host::player_effects::Sound,
        category: crate::host::player_effects::SoundCategory,
        volume: f32,
        pitch: f32,
        seed: i64,
    ) {
        crate::host::player_effects::play_entity_sound(
            self,
            entity_id,
            sound,
            category,
            volume,
            pitch,
            seed,
        )
    }
    ///Stops matching built-in sounds. Omit both filters to stop all sounds.
    #[inline]
    pub fn stop_sound(
        &self,
        sound: ::core::option::Option<crate::host::player_effects::Sound>,
        category: ::core::option::Option<crate::host::player_effects::SoundCategory>,
    ) {
        crate::host::player_effects::stop_sound(self, sound, category)
    }
    ///Stops a named sound in one category or in all categories when omitted.
    #[inline]
    pub fn stop_custom_sound(
        &self,
        sound_name: &str,
        category: ::core::option::Option<crate::host::player_effects::SoundCategory>,
    ) {
        crate::host::player_effects::stop_custom_sound(self, sound_name, category)
    }
    ///Sends a Java particle with no additional data to this player only.
    #[inline]
    pub fn spawn_particle(
        &self,
        particle: crate::host::player_effects::Particle,
        pos: crate::host::player_effects::Position,
        offset: crate::host::player_effects::Position,
        max_speed: f32,
        count: i32,
    ) {
        crate::host::player_effects::spawn_particle(
            self,
            particle,
            pos,
            offset,
            max_speed,
            count,
        )
    }
    ///Sends a Java particle with type-specific payload bytes to this player only.
    #[inline]
    pub fn spawn_particle_raw(
        &self,
        particle: crate::host::player_effects::Particle,
        force: bool,
        pos: crate::host::player_effects::Position,
        offset: crate::host::player_effects::Position,
        max_speed: f32,
        count: i32,
        data: &[u8],
    ) {
        crate::host::player_effects::spawn_particle_raw(
            self,
            particle,
            force,
            pos,
            offset,
            max_speed,
            count,
            data,
        )
    }
    ///Opens an independent entity handle for this player.
    #[inline]
    pub fn as_entity(&self) -> crate::host::players::Entity {
        crate::host::players::as_entity(self)
    }
    ///Returns the profile UUID, which persists across sessions.
    #[inline]
    pub fn profile_uuid(&self) -> crate::host::players::Uuid {
        crate::host::players::profile_uuid(self)
    }
    ///Returns the profile name without display formatting.
    #[inline]
    pub fn name(&self) -> String {
        crate::host::players::name(self)
    }
    ///Returns the player's feet position in the current world.
    #[inline]
    pub fn feet_position(&self) -> crate::host::players::Position {
        crate::host::players::feet_position(self)
    }
    ///Returns the horizontal rotation in degrees.
    #[inline]
    pub fn yaw(&self) -> f32 {
        crate::host::players::yaw(self)
    }
    ///Returns the vertical rotation in degrees.
    #[inline]
    pub fn pitch(&self) -> f32 {
        crate::host::players::pitch(self)
    }
    ///Opens a handle to the world the player currently occupies.
    #[inline]
    pub fn current_world(&self) -> crate::host::players::World {
        crate::host::players::current_world(self)
    }
    ///Returns the player's current game mode.
    #[inline]
    pub fn current_game_mode(&self) -> crate::host::players::GameMode {
        crate::host::players::current_game_mode(self)
    }
    ///Requests a game mode change. Returns false if unchanged or cancelled.
    #[inline]
    pub async fn set_game_mode(&self, mode: crate::host::players::GameMode) -> bool {
        crate::host::players::set_game_mode(self, mode).await
    }
    ///Returns the language code reported by the client.
    #[inline]
    pub fn locale(&self) -> String {
        crate::host::players::locale(self)
    }
    ///Returns the latest measured round trip time in milliseconds.
    #[inline]
    pub fn ping_ms(&self) -> u32 {
        crate::host::players::ping_ms(self)
    }
    ///Returns the player's current command permission level.
    #[inline]
    pub fn command_level(&self) -> crate::host::players::PermissionLevel {
        crate::host::players::command_level(self)
    }
    ///Changes the player's permission level and refreshes available commands.
    #[inline]
    pub async fn set_permission_level(
        &self,
        level: crate::host::players::PermissionLevel,
    ) {
        crate::host::players::set_permission_level(self, level).await
    }
    ///Grants or denies a permission node explicitly for this player.
    #[inline]
    pub fn set_permission(&self, node: &str, value: bool) {
        crate::host::players::set_permission(self, node, value)
    }
    ///Removes an explicit grant or denial so normal permission resolution applies.
    #[inline]
    pub fn unset_permission(&self, node: &str) {
        crate::host::players::unset_permission(self, node)
    }
    ///Returns the explicit grant or denial, or none if the node has no override.
    #[inline]
    pub fn permission_override(&self, node: &str) -> ::core::option::Option<bool> {
        crate::host::players::permission_override(self, node)
    }
    ///Evaluates the effective permission, including defaults.
    #[inline]
    pub async fn has_permission(&self, node: String) -> bool {
        crate::host::players::has_permission(self, node).await
    }
    ///Returns the formatted display name, including the fallback when unset.
    #[inline]
    pub fn display_name(&self) -> crate::host::players::TextComponent {
        crate::host::players::display_name(self)
    }
    ///Sets the display name or clears the override. The caller retains the text handle.
    #[inline]
    pub fn set_display_name(
        &self,
        name: ::core::option::Option<&crate::host::players::TextComponent>,
    ) {
        crate::host::players::set_display_name(self, name)
    }
    ///Returns the custom player list name, if present.
    #[inline]
    pub fn tab_list_name(
        &self,
    ) -> ::core::option::Option<crate::host::players::TextComponent> {
        crate::host::players::tab_list_name(self)
    }
    ///Sets or clears the player list name. The caller retains the text handle.
    #[inline]
    pub fn set_tab_list_name(
        &self,
        name: ::core::option::Option<&crate::host::players::TextComponent>,
    ) {
        crate::host::players::set_tab_list_name(self, name)
    }
    ///Returns the name of the player's current scoreboard team, if any.
    #[inline]
    pub fn team_name(&self) -> ::core::option::Option<String> {
        crate::host::players::team_name(self)
    }
    ///Starts or replaces a cooldown for a group and updates the client overlay.
    #[inline]
    pub fn start_cooldown(&self, group: &str, duration_ticks: i32) {
        crate::host::players::start_cooldown(self, group, duration_ticks)
    }
    ///Returns the fraction remaining, from one at the start to zero when inactive.
    #[inline]
    pub fn cooldown_fraction(&self, group: &str) -> f32 {
        crate::host::players::cooldown_fraction(self, group)
    }
    ///Returns the remaining ticks, or none if the group is inactive.
    #[inline]
    pub fn cooldown_ticks(&self, item_id: &str) -> ::core::option::Option<i32> {
        crate::host::players::cooldown_ticks(self, item_id)
    }
    ///Checks whether a cooldown is active for the group.
    #[inline]
    pub fn is_on_cooldown(&self, group: &str) -> bool {
        crate::host::players::is_on_cooldown(self, group)
    }
    ///Allows or disallows flight without changing the player's game mode.
    #[inline]
    pub fn set_flight_allowed(&self, allowed: bool) {
        crate::host::players::set_flight_allowed(self, allowed)
    }
    ///Changes the flying speed sent in the player's abilities.
    #[inline]
    pub fn set_fly_speed(&self, speed: f32) {
        crate::host::players::set_fly_speed(self, speed)
    }
    ///Changes the walking speed sent in the player's abilities.
    #[inline]
    pub fn set_walk_speed(&self, speed: f32) {
        crate::host::players::set_walk_speed(self, speed)
    }
    ///Changes the player's invulnerability ability.
    #[inline]
    pub fn set_invulnerable(&self, invulnerable: bool) {
        crate::host::players::set_invulnerable(self, invulnerable)
    }
    ///Overrides this player's clock with a fixed time or an offset from world time.
    #[inline]
    pub fn set_time(&self, time: u64, relative: bool) {
        crate::host::players::set_time(self, time, relative)
    }
    ///Resumes displaying the world's time.
    #[inline]
    pub fn reset_time(&self) {
        crate::host::players::reset_time(self)
    }
    ///Returns the configured fixed time or offset in ticks, if set.
    #[inline]
    pub fn time_override(&self) -> ::core::option::Option<u64> {
        crate::host::players::time_override(self)
    }
    ///Returns true for relative offsets and when no clock override exists.
    #[inline]
    pub fn is_time_relative(&self) -> bool {
        crate::host::players::is_time_relative(self)
    }
    ///Returns the view distance requested by the client in chunks.
    #[inline]
    pub fn client_view_distance(&self) -> u8 {
        crate::host::players::client_view_distance(self)
    }
    ///Adds the other profile to this viewer's hidden player set.
    #[inline]
    pub fn hide(&self, other: &Self) {
        crate::host::players::hide(self, other)
    }
    ///Removes the other profile from this viewer's hidden player set.
    #[inline]
    pub fn show(&self, other: &Self) {
        crate::host::players::show(self, other)
    }
    ///Checks the viewer's hidden player set. This does not test line of sight.
    #[inline]
    pub fn can_see(&self, other: &Self) -> bool {
        crate::host::players::can_see(self, other)
    }
    ///Changes the player's sort order in the player list.
    #[inline]
    pub fn set_tab_list_order(&self, order: i32) {
        crate::host::players::set_tab_list_order(self, order)
    }
    ///Changes the latency shown in the player list without changing measured ping.
    #[inline]
    pub fn set_tab_list_latency(&self, latency_ms: i32) {
        crate::host::players::set_tab_list_latency(self, latency_ms)
    }
    ///Controls whether the player appears in the player list.
    #[inline]
    pub fn set_listed(&self, listed: bool) {
        crate::host::players::set_listed(self, listed)
    }
    ///Returns whether the player is sleeping.
    #[inline]
    pub fn is_sleeping(&self) -> bool {
        crate::host::players::is_sleeping(self)
    }
    ///Returns whether this player is excluded from the sleep requirement.
    #[inline]
    pub fn is_sleeping_ignored(&self) -> bool {
        crate::host::players::is_sleeping_ignored(self)
    }
    ///Controls whether to count this player toward the sleep requirement.
    #[inline]
    pub fn set_sleeping_ignored(&self, ignored: bool) {
        crate::host::players::set_sleeping_ignored(self, ignored)
    }
    ///Returns whether the player's movement is locked.
    #[inline]
    pub fn is_movement_locked(&self) -> bool {
        crate::host::players::is_movement_locked(self)
    }
    ///Locks or unlocks player movement.
    #[inline]
    pub fn set_movement_locked(&self, locked: bool) {
        crate::host::players::set_movement_locked(self, locked)
    }
    ///Returns the current food level in hunger points.
    #[inline]
    pub fn food_level(&self) -> u8 {
        crate::host::players::food_level(self)
    }
    ///Requests a food level change. Event handlers can cancel or adjust the request.
    #[inline]
    pub async fn set_food_level(&self, food_level: u8) {
        crate::host::players::set_food_level(self, food_level).await
    }
    ///Returns the saturation available before food starts decreasing.
    #[inline]
    pub fn saturation(&self) -> f32 {
        crate::host::players::saturation(self)
    }
    ///Sets saturation and synchronizes the hunger display.
    #[inline]
    pub fn set_saturation(&self, saturation: f32) {
        crate::host::players::set_saturation(self, saturation)
    }
    ///Returns the exhaustion accumulated since the last hunger adjustment.
    #[inline]
    pub fn exhaustion(&self) -> f32 {
        crate::host::players::exhaustion(self)
    }
    ///Sets accumulated exhaustion.
    #[inline]
    pub fn set_exhaustion(&self, exhaustion: f32) {
        crate::host::players::set_exhaustion(self, exhaustion)
    }
    ///Resends health, food level and saturation to the client.
    #[inline]
    pub fn sync_health(&self) {
        crate::host::players::sync_health(self)
    }
    ///Plays a damage animation without applying damage.
    #[inline]
    pub fn send_hurt_animation(&self, yaw: f32) {
        crate::host::players::send_hurt_animation(self, yaw)
    }
    ///Returns the player's experience level.
    #[inline]
    pub fn experience_level(&self) -> i32 {
        crate::host::players::experience_level(self)
    }
    ///Returns the filled fraction of the current level's experience bar.
    #[inline]
    pub fn experience_progress(&self) -> f32 {
        crate::host::players::experience_progress(self)
    }
    ///Returns points earned within the current level.
    #[inline]
    pub fn experience_points(&self) -> i32 {
        crate::host::players::experience_points(self)
    }
    ///Returns the full cost of the current level, including points already earned.
    #[inline]
    pub fn points_per_level(&self) -> i32 {
        crate::host::players::points_per_level(self)
    }
    ///Changes the level while retaining fractional progress.
    #[inline]
    pub async fn set_experience_level(&self, level: i32) {
        crate::host::players::set_experience_level(self, level).await
    }
    /**Changes points within the current level and updates the bar.
An unchanged point count succeeds without adjusting the bar. Other out-of-range values fail.*/
    #[inline]
    pub async fn set_experience_points(&self, points: i32) -> bool {
        crate::host::players::set_experience_points(self, points).await
    }
    ///Adds or subtracts levels, resetting progress if the result would be negative.
    #[inline]
    pub async fn add_experience_levels(&self, levels: i32) {
        crate::host::players::add_experience_levels(self, levels).await
    }
    ///Adds or subtracts points across level boundaries and fires the experience change event.
    #[inline]
    pub async fn add_experience_points(&self, points: i32) {
        crate::host::players::add_experience_points(self, points).await
    }
    ///Returns whether the player is currently flying.
    #[inline]
    pub fn is_flying(&self) -> bool {
        crate::host::players::is_flying(self)
    }
    ///Changes flight state and clears accumulated fall distance when starting flight.
    #[inline]
    pub fn set_flying(&self, flying: bool) {
        crate::host::players::set_flying(self, flying)
    }
    ///Returns the client's socket address, including its port.
    #[inline]
    pub fn socket_address(&self) -> String {
        crate::host::players::socket_address(self)
    }
    ///Returns the client port of the connection.
    #[inline]
    pub fn port(&self) -> u16 {
        crate::host::players::port(self)
    }
    ///Wakes the player and ends the current sleep session.
    #[inline]
    pub async fn wake_up(&self) {
        crate::host::players::wake_up(self).await
    }
    ///Respawns the player using the server's normal respawn path.
    #[inline]
    pub async fn respawn(&self) {
        crate::host::players::respawn(self).await
    }
    ///Returns the stored respawn point with its orientation and force flag.
    #[inline]
    pub fn respawn_point(
        &self,
    ) -> ::core::option::Option<crate::host::players::SpawnPoint> {
        crate::host::players::respawn_point(self)
    }
    ///Requests a new respawn point. Returns false for cancellation or an unchanged non-forced location.
    #[inline]
    pub async fn set_respawn_point(
        &self,
        world: &crate::host::players::World,
        pos: crate::host::players::BlockPos,
        yaw: f32,
        pitch: f32,
        forced: bool,
    ) -> bool {
        crate::host::players::set_respawn_point(self, world, pos, yaw, pitch, forced)
            .await
    }
    ///Removes this player's stored respawn point.
    #[inline]
    pub fn clear_respawn_point(&self) {
        crate::host::players::clear_respawn_point(self)
    }
    ///Returns the dimension and block position of the player's last death, if recorded.
    #[inline]
    pub fn last_death_location(
        &self,
    ) -> ::core::option::Option<(String, crate::host::players::BlockPos)> {
        crate::host::players::last_death_location(self)
    }
    ///Puts the player to sleep at the head of a bed without checking normal sleep conditions.
    #[inline]
    pub fn sleep(&self, pos: crate::host::players::BlockPos) {
        crate::host::players::sleep(self, pos)
    }
    ///Sets this player's weather override without changing the world.
    #[inline]
    pub fn set_weather(&self, weather: crate::host::players::PlayerWeather) {
        crate::host::players::set_weather(self, weather)
    }
    ///Clears this player's weather override.
    #[inline]
    pub fn reset_weather(&self) {
        crate::host::players::reset_weather(self)
    }
    ///Returns none when this player follows world weather.
    #[inline]
    pub fn weather_override(
        &self,
    ) -> ::core::option::Option<crate::host::players::PlayerWeather> {
        crate::host::players::weather_override(self)
    }
    ///Sets the compass target without changing where the player respawns.
    #[inline]
    pub fn set_compass_target(&self, pos: crate::host::players::BlockPos) {
        crate::host::players::set_compass_target(self, pos)
    }
    ///Returns none for an unset target. The origin is a valid target.
    #[inline]
    pub fn compass_target(
        &self,
    ) -> ::core::option::Option<crate::host::players::BlockPos> {
        crate::host::players::compass_target(self)
    }
    ///Shows this player a block state without changing the world. Rejects unknown registry IDs.
    #[inline]
    pub fn send_block_change(
        &self,
        pos: crate::host::players::BlockPos,
        state_id: u16,
    ) -> ::core::result::Result<(), String> {
        crate::host::players::send_block_change(self, pos, state_id)
    }
    ///Restores the world block for this player. Unloaded positions appear as air.
    #[inline]
    pub fn reset_block_change(&self, pos: crate::host::players::BlockPos) {
        crate::host::players::reset_block_change(self, pos)
    }
    ///Shows block breaking progress to the Java client. Values outside zero to one clear the cracks.
    #[inline]
    pub fn send_block_damage(&self, pos: crate::host::players::BlockPos, progress: f32) {
        crate::host::players::send_block_damage(self, pos, progress)
    }
    ///Opens the book held in the selected hand.
    #[inline]
    pub fn open_book(&self, hand: crate::host::players::Hand) {
        crate::host::players::open_book(self, hand)
    }
    ///Requests the editor for one side of a sign. The open event can cancel the request.
    #[inline]
    pub async fn open_sign_editor(
        &self,
        pos: crate::host::players::BlockPos,
        is_front_text: bool,
    ) {
        crate::host::players::open_sign_editor(self, pos, is_front_text).await
    }
    ///Broadcasts a swing of the specified hand.
    #[inline]
    pub async fn swing_hand(&self, hand: crate::host::players::Hand) {
        crate::host::players::swing_hand(self, hand).await
    }
    ///Returns the zero-based index of the selected hotbar slot.
    #[inline]
    pub fn selected_slot(&self) -> u8 {
        crate::host::players::selected_slot(self)
    }
    ///Returns whether a screen other than the player's own inventory is open.
    #[inline]
    pub fn has_open_inventory(&self) -> bool {
        crate::host::players::has_open_inventory(self)
    }
    ///Requests a velocity change through the cancellable player event and updates the client.
    #[inline]
    pub async fn set_velocity(&self, velocity: crate::host::players::Position) {
        crate::host::players::set_velocity(self, velocity).await
    }
    ///Applies horizontal knockback through the entity events and marks velocity for synchronization.
    #[inline]
    pub async fn apply_knockback(&self, strength: f64, x: f64, z: f64) {
        crate::host::players::apply_knockback(self, strength, x, z).await
    }
    ///Updates sprinting and its movement speed modifier together.
    #[inline]
    pub fn set_sprinting(&self, sprinting: bool) {
        crate::host::players::set_sprinting(self, sprinting)
    }
    /**Runs the world change event and waits for the transfer. Omitted angles use the destination spawn.
For a normal teleport within the same world use entity-movement.teleport instead.*/
    #[inline]
    pub async fn change_world(
        &self,
        world: &crate::host::players::World,
        position: crate::host::players::Position,
        yaw: ::core::option::Option<f32>,
        pitch: ::core::option::Option<f32>,
    ) {
        crate::host::players::change_world(self, world, position, yaw, pitch).await
    }
    ///Reads a statistic by its category and registry ID. Missing entries return zero.
    #[inline]
    pub fn statistic(
        &self,
        category: crate::host::players::StatisticCategory,
        stat_id: i32,
    ) -> i32 {
        crate::host::players::statistic(self, category, stat_id)
    }
    ///Replaces the counter directly without firing an increment event.
    #[inline]
    pub fn set_statistic(
        &self,
        category: crate::host::players::StatisticCategory,
        stat_id: i32,
        value: i32,
    ) {
        crate::host::players::set_statistic(self, category, stat_id, value)
    }
    ///Adds a signed amount. A statistic increment event can adjust or cancel the change.
    #[inline]
    pub async fn increment_statistic(
        &self,
        category: crate::host::players::StatisticCategory,
        stat_id: i32,
        amount: i32,
    ) {
        crate::host::players::increment_statistic(self, category, stat_id, amount).await
    }
    ///Reads a named statistic such as deaths or play time.
    #[inline]
    pub fn custom_statistic_value(
        &self,
        stat: crate::host::players::CustomStatistic,
    ) -> i32 {
        crate::host::players::custom_statistic_value(self, stat)
    }
    ///Replaces a named counter without firing an increment event.
    #[inline]
    pub fn set_custom_statistic(
        &self,
        stat: crate::host::players::CustomStatistic,
        value: i32,
    ) {
        crate::host::players::set_custom_statistic(self, stat, value)
    }
    ///Adds to a named counter through the same increment event as a registry statistic.
    #[inline]
    pub async fn increment_custom_statistic(
        &self,
        stat: crate::host::players::CustomStatistic,
        amount: i32,
    ) {
        crate::host::players::increment_custom_statistic(self, stat, amount).await
    }
    ///Sends the current statistics to the Java client.
    #[inline]
    pub fn send_stats(&self) {
        crate::host::players::send_stats(self)
    }
    ///Lists the player's active post-processing shaders in application order.
    #[inline]
    pub fn post_effects(&self) -> ::std::vec::Vec<String> {
        crate::host::players::post_effects(self)
    }
    ///Checks for an exact shader identifier.
    #[inline]
    pub fn has_post_effect(&self, effect: &str) -> bool {
        crate::host::players::has_post_effect(self, effect)
    }
    ///Appends a shader and synchronizes the list. Returns false for duplicates.
    #[inline]
    pub async fn add_post_effect(&self, effect: String) -> bool {
        crate::host::players::add_post_effect(self, effect).await
    }
    ///Removes a shader and synchronizes the list if it was present.
    #[inline]
    pub async fn remove_post_effect(&self, effect: String) -> bool {
        crate::host::players::remove_post_effect(self, effect).await
    }
    ///Clears the shader list and returns the number removed.
    #[inline]
    pub async fn clear_post_effects(&self) -> u32 {
        crate::host::players::clear_post_effects(self).await
    }
    ///Resends the current shaders without changing them.
    #[inline]
    pub async fn send_post_effects(&self) {
        crate::host::players::send_post_effects(self).await
    }
    ///Attempts an immediate block break with events. Reach and mining progress are not checked.
    #[inline]
    pub async fn break_block(&self, pos: crate::host::players::BlockPos) -> bool {
        crate::host::players::break_block(self, pos).await
    }
    ///Checks whether the current tool can harvest the block at this position.
    #[inline]
    pub fn can_harvest_block(&self, pos: crate::host::players::BlockPos) -> bool {
        crate::host::players::can_harvest_block(self, pos)
    }
    ///Computes the player's mining speed for the block at this position.
    #[inline]
    pub fn mining_speed(&self, pos: crate::host::players::BlockPos) -> f32 {
        crate::host::players::mining_speed(self, pos)
    }
    ///Traces from eye level up to the given distance in blocks, optionally including fluids.
    #[inline]
    pub fn trace_block(
        &self,
        max_distance: f64,
        include_fluids: bool,
    ) -> ::core::option::Option<crate::host::players::RayTraceBlockResult> {
        crate::host::players::trace_block(self, max_distance, include_fluids)
    }
    /**Returns the nearest other entity along the sight line, ignoring block occlusion.
The caller owns the entity handle in the result.*/
    #[inline]
    pub fn trace_entity(
        &self,
        max_distance: f64,
    ) -> ::core::option::Option<crate::host::players::RayTraceEntityResult> {
        crate::host::players::trace_entity(self, max_distance)
    }
    /**Opens a live inventory handle covering the hotbar, storage, equipment and cursor.
Dropping the handle leaves the player's items intact.*/
    #[inline]
    pub fn storage(&self) -> crate::host::players::PlayerInventory {
        crate::host::players::storage(self)
    }
    ///Returns the player's persistent ender chest without opening a screen.
    #[inline]
    pub fn ender_chest(&self) -> crate::host::players::Inventory {
        crate::host::players::ender_chest(self)
    }
    ///Opens the player's own ender chest screen.
    #[inline]
    pub async fn open_ender_chest(&self) {
        crate::host::players::open_ender_chest(self).await
    }
    ///Closes the active container or plugin screen.
    #[inline]
    pub async fn close_inventory(&self) {
        crate::host::players::close_inventory(self).await
    }
    ///Drops one item from the selected slot, or the entire stack when requested.
    #[inline]
    pub async fn drop_held_item(&self, drop_all: bool) {
        crate::host::players::drop_held_item(self, drop_all).await
    }
    ///Drops a copy of the borrowed stack just below the player's eyes.
    #[inline]
    pub async fn drop_item(&self, item: &crate::host::players::ItemStack) {
        crate::host::players::drop_item(self, item).await
    }
    ///Applies durability damage through player events and returns whether the slot became empty.
    #[inline]
    pub async fn damage_equipment(
        &self,
        slot: crate::host::players::EquipmentSlot,
        amount: i32,
    ) -> bool {
        crate::host::players::damage_equipment(self, slot, amount).await
    }
    /**Applies player durability rules to a borrowed stack. Returns true if it broke.

Changes are visible through the same handle and do not modify an inventory slot.
Returns an error if the stack changed while damage events ran.*/
    #[inline]
    pub async fn damage_stack(
        &self,
        item: &crate::host::players::ItemStack,
        amount: i32,
    ) -> ::core::result::Result<bool, String> {
        crate::host::players::damage_stack(self, item, amount).await
    }
    /**Returns an independent handle for health, damage, healing and status effects.
Dropping either handle leaves the other valid.*/
    #[inline]
    pub fn as_living(&self) -> crate::host::players::LivingEntity {
        crate::host::players::as_living(self)
    }
    ///Resets mining progress and applies out-of-world damage through the normal damage pipeline.
    #[inline]
    pub async fn kill(&self) {
        crate::host::players::kill(self).await
    }
    ///Sends a removal to the player even if the effect is only visible on the client.
    #[inline]
    pub fn remove_effect(&self, effect: crate::host::players::StatusEffectType) {
        crate::host::players::remove_effect(self, effect)
    }
    ///Notifies the player of each active effect before removing them.
    #[inline]
    pub fn clear_effects(&self) {
        crate::host::players::clear_effects(self)
    }
    ///Reads a consistent snapshot of flight, damage immunity and building abilities.
    #[inline]
    pub fn abilities(&self) -> crate::host::players::PlayerAbilities {
        crate::host::players::abilities(self)
    }
    ///Replaces all abilities and sends the update without changing the game mode.
    #[inline]
    pub fn set_abilities(&self, abilities: crate::host::players::PlayerAbilities) {
        crate::host::players::set_abilities(self, abilities)
    }
    ///Returns the profile's encoded textures and optional signature, if present.
    #[inline]
    pub fn skin(&self) -> ::core::option::Option<crate::host::players::PlayerSkin> {
        crate::host::players::skin(self)
    }
    ///Replaces the profile's texture property. Connected clients do not reload it automatically.
    #[inline]
    pub fn set_skin(&self, skin: &crate::host::players::PlayerSkin) {
        crate::host::players::set_skin(self, skin)
    }
    ///Reads the visible outer skin layers selected in client settings.
    #[inline]
    pub fn visible_skin_parts(&self) -> crate::host::players::SkinParts {
        crate::host::players::visible_skin_parts(self)
    }
    ///Synchronizes outer skin layers until the client next updates its settings.
    #[inline]
    pub fn set_skin_parts(&self, parts: crate::host::players::SkinParts) {
        crate::host::players::set_skin_parts(self, parts)
    }
    ///Opens an independent Java client handle. Other editions and simulated players return none.
    #[inline]
    pub fn as_java(&self) -> ::core::option::Option<crate::host::players::JavaPlayer> {
        crate::host::players::as_java(self)
    }
    ///Opens an independent Bedrock client handle. Other editions and simulated players return none.
    #[inline]
    pub fn as_bedrock(
        &self,
    ) -> ::core::option::Option<crate::host::players::BedrockPlayer> {
        crate::host::players::as_bedrock(self)
    }
    ///Replaces this player's pause menu links. Custom labels transfer ownership of their text.
    #[inline]
    pub fn set_server_links(
        &self,
        links: ::std::vec::Vec<crate::host::players::ServerLink>,
    ) {
        crate::host::players::set_server_links(self, links)
    }
    ///Queues a server transfer. Success does not imply that the destination accepted the player.
    #[inline]
    pub async fn transfer(&self, host: String, port: u16) -> bool {
        crate::host::players::transfer(self, host, port).await
    }
    /**Dispatches a command using the player's permissions. A leading slash is optional.
Parse errors and command feedback go to the player.*/
    #[inline]
    pub async fn execute_command(&self, command: String) {
        crate::host::players::execute_command(self, command).await
    }
    ///Broadcasts decorated chat as the player. A leading slash dispatches a command instead.
    #[inline]
    pub async fn chat(&self, message: String) {
        crate::host::players::chat(self, message).await
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::world::Entity {
    ///Borrows an entity and returns a new handle only for block, item or text displays.
    #[inline]
    pub fn as_display(
        &self,
    ) -> ::core::option::Option<crate::host::display::DisplayEntity> {
        crate::host::display::DisplayEntity::from_entity(self)
    }
    ///Returns a typed handle if the borrowed entity is a block display entity.
    #[inline]
    pub fn as_block_display(
        &self,
    ) -> ::core::option::Option<crate::host::display::BlockDisplayEntity> {
        crate::host::display::BlockDisplayEntity::from_entity(self)
    }
    ///Returns a typed handle if the borrowed entity is an item display entity.
    #[inline]
    pub fn as_item_display(
        &self,
    ) -> ::core::option::Option<crate::host::display::ItemDisplayEntity> {
        crate::host::display::ItemDisplayEntity::from_entity(self)
    }
    ///Returns a typed handle if the borrowed entity is a text display entity.
    #[inline]
    pub fn as_text_display(
        &self,
    ) -> ::core::option::Option<crate::host::display::TextDisplayEntity> {
        crate::host::display::TextDisplayEntity::from_entity(self)
    }
    ///Returns a typed handle if the borrowed entity is an interaction entity.
    #[inline]
    pub fn as_interaction(
        &self,
    ) -> ::core::option::Option<crate::host::display::InteractionEntity> {
        crate::host::display::InteractionEntity::from_entity(self)
    }
    /**Moves the entity. Omitted angles keep the current rotation.
Only players can move between worlds. Both handles remain usable.*/
    #[inline]
    pub async fn teleport(
        &self,
        world: &crate::host::entity_movement::World,
        pos: crate::host::entity_movement::Position,
        yaw: ::core::option::Option<f32>,
        pitch: ::core::option::Option<f32>,
    ) -> ::core::result::Result<(), String> {
        crate::host::entity_movement::teleport(self, world, pos, yaw, pitch).await
    }
    ///Opens the current vehicle, if mounted.
    #[inline]
    pub fn vehicle(&self) -> ::core::option::Option<Self> {
        crate::host::entity_movement::vehicle(self)
    }
    ///Returns a snapshot of the direct passengers. Each handle is independently owned.
    #[inline]
    pub fn passengers(&self) -> ::std::vec::Vec<Self> {
        crate::host::entity_movement::passengers(self)
    }
    /**Attempts to seat a passenger, respecting the vehicle's admission rules.
Returns false when the mount is rejected. Both handles remain usable.*/
    #[inline]
    pub async fn mount(&self, passenger: &Self) -> bool {
        crate::host::entity_movement::mount(self, passenger).await
    }
    ///Removes one direct passenger and reports whether it was removed.
    #[inline]
    pub async fn dismount(&self, passenger: &Self) -> bool {
        crate::host::entity_movement::dismount(self, passenger).await
    }
    ///Dismounts the passengers present when the call begins.
    #[inline]
    pub async fn eject_passengers(&self) {
        crate::host::entity_movement::eject_passengers(self).await
    }
    ///Returns the current animation pose.
    #[inline]
    pub fn pose(&self) -> crate::host::entity_queries::EntityPose {
        crate::host::entity_queries::pose(self)
    }
    ///Updates the pose and its dimensions.
    #[inline]
    pub async fn set_pose(&self, pose: crate::host::entity_queries::EntityPose) {
        crate::host::entity_queries::set_pose(self, pose).await
    }
    ///Updates swimming state and synchronizes the flag with tracking clients.
    #[inline]
    pub async fn set_swimming(&self, swimming: bool) {
        crate::host::entity_queries::set_swimming(self, swimming).await
    }
    ///Returns the effective name, including the default name when no override exists.
    #[inline]
    pub fn name(&self) -> crate::host::entity_queries::TextComponent {
        crate::host::entity_queries::name(self)
    }
    ///Copies the name. The caller keeps the text handle.
    #[inline]
    pub fn set_custom_name(&self, name: &crate::host::entity_queries::TextComponent) {
        crate::host::entity_queries::set_custom_name(self, name)
    }
    ///Restores the default name.
    #[inline]
    pub fn clear_custom_name(&self) {
        crate::host::entity_queries::clear_custom_name(self)
    }
    ///Returns an independent copy of the name override, if set.
    #[inline]
    pub fn custom_name(
        &self,
    ) -> ::core::option::Option<crate::host::entity_queries::TextComponent> {
        crate::host::entity_queries::custom_name(self)
    }
    ///Returns the current world-space bounds.
    #[inline]
    pub fn bounds(&self) -> crate::host::entity_queries::BoundingBox {
        crate::host::entity_queries::bounds(self)
    }
    /**Queries a box centered on the entity with half extents in blocks.
Includes players and excludes the calling entity.*/
    #[inline]
    pub fn nearby(&self, x: f64, y: f64, z: f64) -> ::std::vec::Vec<Self> {
        crate::host::entity_queries::nearby(self, x, y, z)
    }
    ///Finds the first block along the entity's line of sight. The distance is measured from the eyes.
    #[inline]
    pub fn trace_block(
        &self,
        max_distance: f64,
        include_fluids: bool,
    ) -> ::core::option::Option<crate::host::entity_queries::RayTraceBlockResult> {
        crate::host::entity_queries::trace_block(self, max_distance, include_fluids)
    }
    ///Finds the nearest other entity along the view ray. Blocks do not stop this query.
    #[inline]
    pub fn trace_entity(
        &self,
        max_distance: f64,
    ) -> ::core::option::Option<crate::host::entity_queries::RayTraceEntityResult> {
        crate::host::entity_queries::trace_entity(self, max_distance)
    }
    ///Opens a living view on the same entity if it has health and attributes.
    #[inline]
    pub fn as_living(
        &self,
    ) -> ::core::option::Option<crate::host::entity_queries::LivingEntity> {
        crate::host::entity_queries::as_living(self)
    }
    ///Opens a mob view on the same entity if it is AI controlled.
    #[inline]
    pub fn as_mob(&self) -> ::core::option::Option<crate::host::entity_queries::Mob> {
        crate::host::entity_queries::as_mob(self)
    }
    ///Stores a namespaced NBT value. Malformed trees fail before modifying the entity.
    #[inline]
    pub fn set_custom_data_sync(
        &self,
        namespace: &str,
        key: &str,
        value: &crate::host::entity_queries::NbtTree,
    ) {
        crate::host::entity_queries::set_custom_data(self, namespace, key, value)
    }
    ///Returns a snapshot of the stored value, if present.
    #[inline]
    pub fn custom_data(
        &self,
        namespace: &str,
        key: &str,
    ) -> ::core::option::Option<crate::host::entity_queries::NbtTree> {
        crate::host::entity_queries::custom_data(self, namespace, key)
    }
    ///Removes a namespaced value if present.
    #[inline]
    pub fn remove_custom_data_sync(&self, namespace: &str, key: &str) {
        crate::host::entity_queries::remove_custom_data(self, namespace, key)
    }
    ///Tests for a key without copying the stored value.
    #[inline]
    pub fn has_custom_data_sync(&self, namespace: &str, key: &str) -> bool {
        crate::host::entity_queries::has_custom_data(self, namespace, key)
    }
    ///Returns the registered type of this entity.
    #[inline]
    pub fn kind(&self) -> crate::host::entity_queries::EntityType {
        crate::host::entity_queries::kind(self)
    }
    ///Returns the air supply for players. Other entities have no player breath manager.
    #[inline]
    pub fn remaining_air(&self) -> ::core::option::Option<i32> {
        crate::host::entity_queries::remaining_air(self)
    }
    ///Updates the player's air supply and notifies the client. Returns false for non-players.
    #[inline]
    pub fn set_remaining_air(&self, air: i32) -> bool {
        crate::host::entity_queries::set_remaining_air(self, air)
    }
    ///Copies a dropped item's nonempty stack into a new handle.
    #[inline]
    pub fn item_stack_copy(
        &self,
    ) -> ::core::option::Option<crate::host::entity_queries::ItemStack> {
        crate::host::entity_queries::item_stack_copy(self)
    }
    /**Copies a stack into a dropped item and synchronizes it with tracking clients.
Returns false for other entity types. The input stack remains usable.*/
    #[inline]
    pub async fn set_item_stack(
        &self,
        item: &crate::host::entity_queries::ItemStack,
    ) -> bool {
        crate::host::entity_queries::set_item_stack(self, item).await
    }
    ///Returns the pickup delay in ticks for dropped items.
    #[inline]
    pub fn pickup_delay(&self) -> ::core::option::Option<u8> {
        crate::host::entity_queries::pickup_delay(self)
    }
    ///Sets the pickup delay in ticks. Returns false for entities other than dropped items.
    #[inline]
    pub fn set_pickup_delay(&self, ticks: u8) -> bool {
        crate::host::entity_queries::set_pickup_delay(self, ticks)
    }
    ///Returns the runtime entity ID. Use the UUID for persistent references.
    #[inline]
    pub fn id(&self) -> i32 {
        crate::host::entity_state::id(self)
    }
    ///Returns the persistent identity of this entity.
    #[inline]
    pub fn get_uuid(&self) -> crate::host::entity_state::Uuid {
        crate::host::entity_state::get_uuid(self)
    }
    ///Returns an owned handle to the current world.
    #[inline]
    pub fn get_world(&self) -> crate::host::entity_state::World {
        crate::host::entity_state::get_world(self)
    }
    ///Returns the base position in world coordinates.
    #[inline]
    pub fn get_position(&self) -> crate::host::entity_state::Position {
        crate::host::entity_state::get_position(self)
    }
    ///Returns the current velocity in blocks per tick.
    #[inline]
    pub fn velocity(&self) -> crate::host::entity_state::Position {
        crate::host::entity_state::velocity(self)
    }
    ///Replaces the current velocity in blocks per tick.
    #[inline]
    pub fn set_velocity(&self, velocity: crate::host::entity_state::Position) {
        crate::host::entity_state::set_velocity(self, velocity)
    }
    ///Returns the yaw in degrees.
    #[inline]
    pub fn yaw(&self) -> f32 {
        crate::host::entity_state::yaw(self)
    }
    ///Returns the pitch in degrees.
    #[inline]
    pub fn pitch(&self) -> f32 {
        crate::host::entity_state::pitch(self)
    }
    ///Returns the head yaw in degrees.
    #[inline]
    pub fn head_yaw(&self) -> f32 {
        crate::host::entity_state::head_yaw(self)
    }
    /**Returns the body yaw in degrees, falling back to yaw for non-living entities.
Player body rotation is not tracked by the server.*/
    #[inline]
    pub fn body_yaw(&self) -> f32 {
        crate::host::entity_state::body_yaw(self)
    }
    ///Sets yaw and pitch in degrees.
    #[inline]
    pub fn set_rotation(&self, yaw: f32, pitch: f32) {
        crate::host::entity_state::set_rotation(self, yaw, pitch)
    }
    ///Returns the width in blocks for the current pose.
    #[inline]
    pub fn width(&self) -> f32 {
        crate::host::entity_state::width(self)
    }
    ///Returns the height in blocks for the current pose.
    #[inline]
    pub fn height(&self) -> f32 {
        crate::host::entity_state::height(self)
    }
    ///Returns the eye height in blocks for the current pose.
    #[inline]
    pub fn eye_height(&self) -> f32 {
        crate::host::entity_state::eye_height(self)
    }
    ///Returns the eye position in world coordinates.
    #[inline]
    pub fn eye_position(&self) -> crate::host::entity_state::Position {
        crate::host::entity_state::eye_position(self)
    }
    ///Returns whether the entity is on the ground.
    #[inline]
    pub fn is_on_ground(&self) -> bool {
        crate::host::entity_state::is_on_ground(self)
    }
    ///Returns whether the entity is sneaking.
    #[inline]
    pub fn is_sneaking(&self) -> bool {
        crate::host::entity_state::is_sneaking(self)
    }
    ///Returns whether the entity is sprinting.
    #[inline]
    pub fn is_sprinting(&self) -> bool {
        crate::host::entity_state::is_sprinting(self)
    }
    ///Returns whether the entity is swimming.
    #[inline]
    pub fn is_swimming(&self) -> bool {
        crate::host::entity_state::is_swimming(self)
    }
    ///Returns whether the entity is gliding.
    #[inline]
    pub fn is_fall_flying(&self) -> bool {
        crate::host::entity_state::is_fall_flying(self)
    }
    ///Returns whether the entity has the invisibility flag.
    #[inline]
    pub fn is_invisible(&self) -> bool {
        crate::host::entity_state::is_invisible(self)
    }
    ///Returns whether the entity has the glowing outline flag.
    #[inline]
    pub fn is_glowing(&self) -> bool {
        crate::host::entity_state::is_glowing(self)
    }
    ///Returns whether the entity has the invulnerability flag.
    #[inline]
    pub fn is_invulnerable(&self) -> bool {
        crate::host::entity_state::is_invulnerable(self)
    }
    ///Returns whether the entity always displays its custom name.
    #[inline]
    pub fn is_custom_name_visible(&self) -> bool {
        crate::host::entity_state::is_custom_name_visible(self)
    }
    ///Returns whether the entity is touching water.
    #[inline]
    pub fn is_in_water(&self) -> bool {
        crate::host::entity_state::is_in_water(self)
    }
    ///Returns whether the entity is touching lava.
    #[inline]
    pub fn is_in_lava(&self) -> bool {
        crate::host::entity_state::is_in_lava(self)
    }
    ///Returns whether the entity displays flames, independently of damage.
    #[inline]
    pub fn has_visual_fire(&self) -> bool {
        crate::host::entity_state::has_visual_fire(self)
    }
    ///Changes the sneaking flag.
    #[inline]
    pub fn set_sneaking(&self, sneaking: bool) {
        crate::host::entity_state::set_sneaking(self, sneaking)
    }
    ///Changes the sprinting flag.
    #[inline]
    pub fn set_sprinting(&self, sprinting: bool) {
        crate::host::entity_state::set_sprinting(self, sprinting)
    }
    ///Changes the gliding flag.
    #[inline]
    pub fn set_fall_flying(&self, fall_flying: bool) {
        crate::host::entity_state::set_fall_flying(self, fall_flying)
    }
    ///Changes the invisibility flag.
    #[inline]
    pub fn set_invisible(&self, invisible: bool) {
        crate::host::entity_state::set_invisible(self, invisible)
    }
    ///Changes the glowing outline flag.
    #[inline]
    pub fn set_glowing(&self, glowing: bool) {
        crate::host::entity_state::set_glowing(self, glowing)
    }
    ///Changes the always-visible name flag.
    #[inline]
    pub fn set_custom_name_visible(&self, visible: bool) {
        crate::host::entity_state::set_custom_name_visible(self, visible)
    }
    ///Changes the silent flag.
    #[inline]
    pub fn set_silent(&self, silent: bool) {
        crate::host::entity_state::set_silent(self, silent)
    }
    ///Changes the invulnerability flag.
    #[inline]
    pub fn set_invulnerable(&self, invulnerable: bool) {
        crate::host::entity_state::set_invulnerable(self, invulnerable)
    }
    ///Returns whether the entity suppresses sounds.
    #[inline]
    pub fn is_silent(&self) -> bool {
        crate::host::entity_state::is_silent(self)
    }
    ///Checks for contact with water or exposure to rain.
    #[inline]
    pub fn is_in_water_or_rain(&self) -> bool {
        crate::host::entity_state::is_in_water_or_rain(self)
    }
    ///Returns whether gravity is enabled.
    #[inline]
    pub fn has_gravity(&self) -> bool {
        crate::host::entity_state::has_gravity(self)
    }
    ///Enables or disables gravity.
    #[inline]
    pub fn set_gravity(&self, gravity: bool) {
        crate::host::entity_state::set_gravity(self, gravity)
    }
    ///Controls the flame effect without changing the burn timer. The next tick can recompute it.
    #[inline]
    pub fn set_visual_fire(&self, visual_fire: bool) {
        crate::host::entity_state::set_visual_fire(self, visual_fire)
    }
    ///Returns whether the burn timer is positive.
    #[inline]
    pub fn is_on_fire(&self) -> bool {
        crate::host::entity_state::is_on_fire(self)
    }
    ///Returns the burn timer in ticks.
    #[inline]
    pub fn fire_ticks(&self) -> i32 {
        crate::host::entity_state::fire_ticks(self)
    }
    ///Sets the burn timer in ticks.
    #[inline]
    pub fn set_fire_ticks(&self, ticks: i32) {
        crate::host::entity_state::set_fire_ticks(self, ticks)
    }
    ///Returns the age in ticks.
    #[inline]
    pub fn ticks_lived(&self) -> i32 {
        crate::host::entity_state::ticks_lived(self)
    }
    ///Sets the age in ticks.
    #[inline]
    pub fn set_ticks_lived(&self, ticks: i32) {
        crate::host::entity_state::set_ticks_lived(self, ticks)
    }
    ///Returns the portal cooldown in ticks.
    #[inline]
    pub fn portal_cooldown(&self) -> u32 {
        crate::host::entity_state::portal_cooldown(self)
    }
    ///Sets the portal cooldown in ticks.
    #[inline]
    pub fn set_portal_cooldown(&self, cooldown: u32) {
        crate::host::entity_state::set_portal_cooldown(self, cooldown)
    }
    ///Returns the accumulated fall distance in blocks.
    #[inline]
    pub fn fall_distance(&self) -> f32 {
        crate::host::entity_state::fall_distance(self)
    }
    ///Sets the accumulated fall distance in blocks.
    #[inline]
    pub fn set_fall_distance(&self, distance: f32) {
        crate::host::entity_state::set_fall_distance(self, distance)
    }
    ///Returns the accumulated freezing time in ticks.
    #[inline]
    pub fn freeze_ticks(&self) -> i32 {
        crate::host::entity_state::freeze_ticks(self)
    }
    ///Sets the accumulated freezing time in ticks.
    #[inline]
    pub fn set_freeze_ticks(&self, ticks: i32) {
        crate::host::entity_state::set_freeze_ticks(self, ticks)
    }
    ///Returns whether the entity has reached the freezing threshold.
    #[inline]
    pub fn is_frozen(&self) -> bool {
        crate::host::entity_state::is_frozen(self)
    }
    ///Returns false after removal or death, even while a plugin retains a handle.
    #[inline]
    pub fn is_alive(&self) -> bool {
        crate::host::entity_state::is_alive(self)
    }
    ///Marks the entity for removal. This does not consume the handle.
    #[inline]
    pub fn remove(&self) {
        crate::host::entity_state::remove(self)
    }
    ///Adds a tag. Returns false for duplicates or when the tag limit is reached.
    #[inline]
    pub fn add_scoreboard_tag(&self, tag: &str) -> bool {
        crate::host::entity_state::add_scoreboard_tag(self, tag)
    }
    ///Removes a tag and reports whether it existed.
    #[inline]
    pub fn remove_scoreboard_tag(&self, tag: &str) -> bool {
        crate::host::entity_state::remove_scoreboard_tag(self, tag)
    }
    ///Returns a snapshot of the scoreboard tags in unspecified order.
    #[inline]
    pub fn scoreboard_tags(&self) -> ::std::vec::Vec<String> {
        crate::host::entity_state::scoreboard_tags(self)
    }
    ///Tests for an exact scoreboard tag.
    #[inline]
    pub fn has_scoreboard_tag(&self, tag: &str) -> bool {
        crate::host::entity_state::has_scoreboard_tag(self, tag)
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::world::LivingEntity {
    ///Opens another handle to the same entity without consuming the living view.
    #[inline]
    pub fn as_entity(&self) -> crate::host::living::Entity {
        crate::host::living::as_entity(self)
    }
    ///Opens a mob view if the entity has AI.
    #[inline]
    pub fn as_mob(&self) -> ::core::option::Option<crate::host::living::Mob> {
        crate::host::living::as_mob(self)
    }
    ///Returns health in points, excluding absorption.
    #[inline]
    pub fn health(&self) -> f32 {
        crate::host::living::health(self)
    }
    ///Clamps health to the current maximum and updates clients. This does not simulate damage.
    #[inline]
    pub fn set_health(&self, health: f32) {
        crate::host::living::set_health(self, health)
    }
    ///Returns the effective maximum health including attribute modifiers.
    #[inline]
    pub fn max_health(&self) -> f32 {
        crate::host::living::max_health(self)
    }
    ///Sets the maximum health attribute and clamps current health if needed.
    #[inline]
    pub fn set_max_health(&self, max_health: f32) {
        crate::host::living::set_max_health(self, max_health)
    }
    ///Applies healing and updates the player's health display when applicable.
    #[inline]
    pub async fn heal(&self, amount: f32) {
        crate::host::living::heal(self, amount).await
    }
    ///Applies damage through the normal damage pipeline.
    #[inline]
    pub async fn damage(
        &self,
        amount: f32,
        damage_type: crate::host::living::DamageType,
    ) {
        crate::host::living::damage(self, amount, damage_type).await
    }
    ///Tests the death flag. An entity can be removed without dying.
    #[inline]
    pub fn is_dead(&self) -> bool {
        crate::host::living::is_dead(self)
    }
    ///Returns the remaining hurt cooldown in ticks.
    #[inline]
    pub fn hurt_cooldown(&self) -> i32 {
        crate::host::living::hurt_cooldown(self)
    }
    ///Sets the hurt cooldown in ticks.
    #[inline]
    pub fn set_hurt_cooldown(&self, ticks: i32) {
        crate::host::living::set_hurt_cooldown(self, ticks)
    }
    ///Returns the damage amount used for comparisons during the hurt cooldown.
    #[inline]
    pub fn last_damage(&self) -> f32 {
        crate::host::living::last_damage(self)
    }
    ///Changes the cooldown comparison amount without dealing damage.
    #[inline]
    pub fn set_last_damage(&self, damage: f32) {
        crate::host::living::set_last_damage(self, damage)
    }
    ///Returns the remaining absorption points.
    #[inline]
    pub fn absorption(&self) -> f32 {
        crate::host::living::absorption(self)
    }
    ///Clamps absorption to zero or higher and updates the extra hearts shown to players.
    #[inline]
    pub fn set_absorption(&self, amount: f32) {
        crate::host::living::set_absorption(self, amount)
    }
    ///Reads the attribute after applying modifiers.
    #[inline]
    pub fn attribute_value(&self, attr: crate::host::living::Attribute) -> f64 {
        crate::host::living::attribute_value(self, attr)
    }
    ///Reads the attribute before applying modifiers.
    #[inline]
    pub fn attribute_base(&self, attr: crate::host::living::Attribute) -> f64 {
        crate::host::living::attribute_base(self, attr)
    }
    ///Changes the base value and synchronizes the attribute with clients.
    #[inline]
    pub fn set_attribute_base(&self, attr: crate::host::living::Attribute, value: f64) {
        crate::host::living::set_attribute_base(self, attr, value)
    }
    ///Adds a modifier or replaces the modifier with the same ID.
    #[inline]
    pub fn put_attribute_modifier(
        &self,
        attr: crate::host::living::Attribute,
        modifier: &crate::host::living::AttributeModifier,
    ) {
        crate::host::living::put_attribute_modifier(self, attr, modifier)
    }
    ///Removes a modifier by its ID.
    #[inline]
    pub fn remove_attribute_modifier(
        &self,
        attr: crate::host::living::Attribute,
        id: &str,
    ) {
        crate::host::living::remove_attribute_modifier(self, attr, id)
    }
    ///Returns a snapshot of all modifiers for the requested attribute.
    #[inline]
    pub fn attribute_modifiers(
        &self,
        attr: crate::host::living::Attribute,
    ) -> ::std::vec::Vec<crate::host::living::AttributeModifier> {
        crate::host::living::attribute_modifiers(self, attr)
    }
    ///Restores one attribute to its default, removing its modifiers.
    #[inline]
    pub fn reset_attribute(&self, attr: crate::host::living::Attribute) {
        crate::host::living::reset_attribute(self, attr)
    }
    ///Reads a nonempty equipment slot into an independent stack.
    #[inline]
    pub fn equipment(
        &self,
        slot: crate::host::living::EquipmentSlot,
    ) -> ::core::option::Option<crate::host::living::ItemStack> {
        crate::host::living::equipment(self, slot)
    }
    ///Copies a stack into the requested slot. Omit the stack to clear the slot.
    #[inline]
    pub async fn set_equipment(
        &self,
        slot: crate::host::living::EquipmentSlot,
        stack: ::core::option::Option<&crate::host::living::ItemStack>,
    ) {
        crate::host::living::set_equipment(self, slot, stack).await
    }
    ///Clears all equipment and notifies tracking clients after releasing the inventory lock.
    #[inline]
    pub fn clear_equipment(&self) {
        crate::host::living::clear_equipment(self)
    }
    ///Tests whether the entity is climbing.
    #[inline]
    pub fn is_climbing(&self) -> bool {
        crate::host::living::is_climbing(self)
    }
    ///Tests whether the entity is performing a Riptide spin attack.
    #[inline]
    pub fn is_riptiding(&self) -> bool {
        crate::host::living::is_riptiding(self)
    }
    ///Tests for the sleeping pose.
    #[inline]
    pub fn is_sleeping(&self) -> bool {
        crate::host::living::is_sleeping(self)
    }
    ///Tests whether the entity is actively blocking.
    #[inline]
    pub fn is_blocking(&self) -> bool {
        crate::host::living::is_blocking(self)
    }
    ///Sends the arm swing animation to tracking clients.
    #[inline]
    pub async fn swing_hand(&self, hand: crate::host::living::Hand) {
        crate::host::living::swing_hand(self, hand).await
    }
    ///Returns the entity age counter in ticks.
    #[inline]
    pub fn age(&self) -> i32 {
        crate::host::living::age(self)
    }
    ///Sets the age counter without changing the ticks-lived counter.
    #[inline]
    pub fn set_age(&self, age: i32) {
        crate::host::living::set_age(self, age)
    }
    /**Applies an effect and reports whether the active effects changed.
Durations are ticks up to `i32::MAX`. Use `u32::MAX` for an infinite duration.*/
    #[inline]
    pub async fn add_effect(
        &self,
        effect: crate::host::living::StatusEffectInstance,
    ) -> bool {
        crate::host::living::add_effect(self, effect).await
    }
    ///Removes the specified effect and its modifiers.
    #[inline]
    pub fn remove_effect(&self, effect: crate::host::living::StatusEffectType) -> bool {
        crate::host::living::remove_effect(self, effect)
    }
    ///Tests whether an effect is active without copying its details.
    #[inline]
    pub fn has_effect(&self, effect: crate::host::living::StatusEffectType) -> bool {
        crate::host::living::has_effect(self, effect)
    }
    ///Returns a snapshot of an active effect if the type is supported.
    #[inline]
    pub fn effect(
        &self,
        effect: crate::host::living::StatusEffectType,
    ) -> ::core::option::Option<crate::host::living::StatusEffectInstance> {
        crate::host::living::effect(self, effect)
    }
    ///Returns all active effects representable by this API.
    #[inline]
    pub fn active_effects(
        &self,
    ) -> ::std::vec::Vec<crate::host::living::StatusEffectInstance> {
        crate::host::living::active_effects(self)
    }
    ///Removes active effects and their modifiers, preserving unrelated attributes.
    #[inline]
    pub async fn clear_effects(&self) {
        crate::host::living::clear_effects(self).await
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::world::Mob {
    ///Returns an independent handle to the base entity.
    #[inline]
    pub fn as_entity(&self) -> crate::host::mob_control::Entity {
        crate::host::mob_control::as_entity(self)
    }
    ///Returns an independent handle to this mob's living view.
    #[inline]
    pub fn as_living(&self) -> crate::host::mob_control::LivingEntity {
        crate::host::mob_control::as_living(self)
    }
    ///Adds a goal to the mob's selector. Lower priority numbers take precedence for conflicting controls.
    #[inline]
    pub fn add_ai_goal(
        &self,
        priority: u8,
        goal: crate::host::mob_control::BuiltinAiGoal,
    ) {
        crate::host::mob_control::add_ai_goal(self, priority, goal)
    }
    /**Attaches a goal registered by the calling plugin to this mob.
The mob waits for each callback during its tick. A callback must not wait
for a future tick to complete.*/
    #[inline]
    pub fn add_custom_ai_goal(&self, priority: u8, goal_id: u32) {
        crate::host::mob_control::add_custom_ai_goal(self, priority, goal_id)
    }
    ///Clears the registered goals, stopping any goals currently running.
    #[inline]
    pub async fn clear_ai_goals(&self) {
        crate::host::mob_control::clear_ai_goals(self).await
    }
    ///Changes the mob's no-AI flag without deleting its goals.
    #[inline]
    pub fn set_ai_disabled(&self, disabled: bool) {
        crate::host::mob_control::set_ai_disabled(self, disabled)
    }
    ///Returns whether AI is disabled for this mob.
    #[inline]
    pub fn is_ai_disabled(&self) -> bool {
        crate::host::mob_control::is_ai_disabled(self)
    }
    ///Assigns a combat target. Omit the target to clear it. Both handles remain usable.
    #[inline]
    pub fn set_target(
        &self,
        target: ::core::option::Option<&crate::host::mob_control::Entity>,
    ) {
        crate::host::mob_control::set_target(self, target)
    }
    ///Returns a new handle to the current target if it is still available.
    #[inline]
    pub fn target(&self) -> ::core::option::Option<crate::host::mob_control::Entity> {
        crate::host::mob_control::target(self)
    }
    ///Starts navigation to a fixed position. This does not guarantee a route exists.
    #[inline]
    pub fn navigate_to(&self, pos: crate::host::mob_control::Position, speed: f64) {
        crate::host::mob_control::navigate_to(self, pos, speed)
    }
    ///Faces the target and navigates to a snapshot of its position. This does not track later movement.
    #[inline]
    pub fn navigate_to_entity(
        &self,
        target: &crate::host::mob_control::Entity,
        speed: f64,
    ) {
        crate::host::mob_control::navigate_to_entity(self, target, speed)
    }
    ///Cancels the current navigation goal.
    #[inline]
    pub fn stop_navigation(&self) {
        crate::host::mob_control::stop_navigation(self)
    }
    ///Returns false when navigation is idle, including after cancellation.
    #[inline]
    pub fn is_navigating(&self) -> bool {
        crate::host::mob_control::is_navigating(self)
    }
    ///Changes the movement speed requested by the navigator.
    #[inline]
    pub fn set_navigation_speed(&self, speed: f64) {
        crate::host::mob_control::set_navigation_speed(self, speed)
    }
    ///Checks reachability within the supplied distance without starting navigation.
    #[inline]
    pub fn can_reach(
        &self,
        pos: crate::host::mob_control::Position,
        max_distance: f32,
    ) -> bool {
        crate::host::mob_control::can_reach(self, pos, max_distance)
    }
    ///Sets this mob's traversal penalty for one path node type.
    #[inline]
    pub fn set_pathfinding_malus(
        &self,
        node_type: crate::host::mob_control::PathNodeType,
        malus: f32,
    ) {
        crate::host::mob_control::set_pathfinding_malus(self, node_type, malus)
    }
    ///Reads the traversal penalty for a path node type.
    #[inline]
    pub fn pathfinding_malus(
        &self,
        node_type: crate::host::mob_control::PathNodeType,
    ) -> f32 {
        crate::host::mob_control::pathfinding_malus(self, node_type)
    }
    ///Directs the mob's look control toward a position without moving it.
    #[inline]
    pub fn look_at(&self, pos: crate::host::mob_control::Position) {
        crate::host::mob_control::look_at(self, pos)
    }
    ///Directs the mob's look control toward an entity without consuming its handle.
    #[inline]
    pub fn look_at_entity(&self, target: &crate::host::mob_control::Entity) {
        crate::host::mob_control::look_at_entity(self, target)
    }
    ///Reads specialized state, falling back to age data only for ageable mobs.
    #[inline]
    pub fn mob_data(&self) -> crate::host::mob_control::MobData {
        crate::host::mob_control::data(self)
    }
    /**Updates matching species data. Invalid block IDs and out-of-range experience
return false without changing the mob. Read-only fields are ignored.*/
    #[inline]
    pub fn set_mob_data(&self, data: crate::host::mob_control::MobData) -> bool {
        crate::host::mob_control::set_data(self, data)
    }
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::world::World {
    /**Returns a view of a loaded chunk without reading from disk or generating terrain.
All coordinates in this interface are chunk coordinates, not block coordinates.*/
    #[inline]
    pub fn find_chunk(
        &self,
        x: i32,
        z: i32,
    ) -> ::core::option::Option<crate::host::chunks::Chunk> {
        crate::host::chunks::find(self, x, z)
    }
    ///Returns a snapshot of loaded chunks. The handles do not prevent unloading.
    #[inline]
    pub fn loaded_chunks(&self) -> ::std::vec::Vec<crate::host::chunks::Chunk> {
        crate::host::chunks::loaded(self)
    }
    ///Counts loaded chunks without allocating handles.
    #[inline]
    pub fn loaded_chunk_count(&self) -> u32 {
        crate::host::chunks::loaded_count(self)
    }
    ///Checks memory without loading the chunk or allocating a handle.
    #[inline]
    pub fn is_chunk_loaded(&self, x: i32, z: i32) -> bool {
        crate::host::chunks::is_loaded(self, x, z)
    }
    ///Checks whether the chunk exists in memory or on disk.
    #[inline]
    pub async fn is_chunk_generated(&self, x: i32, z: i32) -> bool {
        crate::host::chunks::is_generated(self, x, z).await
    }
    /**Loads a chunk, generating missing terrain only when requested.
Returns none when the chunk is unavailable.*/
    #[inline]
    pub async fn load_chunk(
        &self,
        x: i32,
        z: i32,
        generate: bool,
    ) -> ::core::option::Option<crate::host::chunks::Chunk> {
        crate::host::chunks::load(self, x, z, generate).await
    }
    ///Deletes an unloaded chunk from storage. Returns false for loaded or missing chunks.
    #[inline]
    pub async fn delete_chunk(&self, x: i32, z: i32) -> bool {
        crate::host::chunks::delete(self, x, z).await
    }
    ///Checks whether the world has a force ticket at these coordinates.
    #[inline]
    pub fn is_chunk_force_loaded(&self, x: i32, z: i32) -> bool {
        crate::host::chunks::is_force_loaded(self, x, z)
    }
    ///Adds or removes a force ticket without first acquiring a chunk handle.
    #[inline]
    pub fn set_chunk_force_loaded(&self, x: i32, z: i32, forced: bool) {
        crate::host::chunks::set_force_loaded(self, x, z, forced)
    }
    ///Returns the (x, z) coordinates of force-loaded chunks.
    #[inline]
    pub fn force_loaded_chunks(&self) -> ::std::vec::Vec<(i32, i32)> {
        crate::host::chunks::force_loaded(self)
    }
    ///Returns the sea level in world coordinates.
    #[inline]
    pub fn sea_level(&self) -> i32 {
        crate::host::terrain::sea_level(self)
    }
    ///Returns the lowest buildable Y coordinate.
    #[inline]
    pub fn min_y(&self) -> i32 {
        crate::host::terrain::min_y(self)
    }
    ///Returns the first Y coordinate above the buildable range.
    #[inline]
    pub fn max_y_exclusive(&self) -> i32 {
        crate::host::terrain::max_y_exclusive(self)
    }
    ///Returns the vertical build span in blocks.
    #[inline]
    pub fn height(&self) -> u32 {
        crate::host::terrain::height(self)
    }
    ///Returns the dimension's logical height for portals and chorus fruit.
    #[inline]
    pub fn logical_height(&self) -> u32 {
        crate::host::terrain::logical_height(self)
    }
    /**Returns the surface Y at block coordinates, scanning the column if the
surface map is unavailable. An unloaded column returns the minimum Y.*/
    #[inline]
    pub fn surface_y(&self, x: i32, z: i32) -> i32 {
        crate::host::terrain::surface_y(self, x, z)
    }
    /**Reads a heightmap at block coordinates without loading the chunk.
Unloaded columns return the minimum Y.*/
    #[inline]
    pub fn height_at(
        &self,
        heightmap: crate::host::terrain::HeightmapType,
        x: i32,
        z: i32,
    ) -> i32 {
        crate::host::terrain::height_at(self, heightmap, x, z)
    }
    ///Returns the raw biome cell ID, including custom biomes, when loaded.
    #[inline]
    pub fn biome_id(
        &self,
        pos: crate::host::terrain::BlockPos,
    ) -> ::core::option::Option<u8> {
        crate::host::terrain::biome_id(self, pos)
    }
    ///Returns the sky light at an absolute block position.
    #[inline]
    pub fn sky_light(&self, pos: crate::host::terrain::BlockPos) -> u8 {
        crate::host::terrain::sky_light(self, pos)
    }
    ///Returns block light when the cell is available. A dark cell returns zero.
    #[inline]
    pub fn block_light(
        &self,
        pos: crate::host::terrain::BlockPos,
    ) -> ::core::option::Option<u8> {
        crate::host::terrain::block_light(self, pos)
    }
    ///Writes sky light in the range 0 to 15. Fails if the cell is unavailable.
    #[inline]
    pub fn set_sky_light(
        &self,
        pos: crate::host::terrain::BlockPos,
        level: u8,
    ) -> ::core::result::Result<(), String> {
        crate::host::terrain::set_sky_light(self, pos, level)
    }
    ///Writes block light in the range 0 to 15. Fails if the cell is unavailable.
    #[inline]
    pub fn set_block_light(
        &self,
        pos: crate::host::terrain::BlockPos,
        level: u8,
    ) -> ::core::result::Result<(), String> {
        crate::host::terrain::set_block_light(self, pos, level)
    }
    ///Reads a state ID without loading the chunk. Missing cells are distinct from air.
    #[inline]
    pub fn block_state_id(
        &self,
        pos: crate::host::terrain::BlockPos,
    ) -> ::core::option::Option<u16> {
        crate::host::terrain::block_state_id(self, pos)
    }
    /**Reads the state and collision shapes at this position, if loaded.
Use the state's block ID with the block registry for static block properties.*/
    #[inline]
    pub fn block_state_at(
        &self,
        pos: crate::host::terrain::BlockPos,
    ) -> ::core::option::Option<crate::host::terrain::BlockState> {
        crate::host::terrain::block_state_at(self, pos)
    }
    /**Returns the vanilla biome ID after biome blending. Missing chunks and
custom biomes return none. Use biome-id to read the unblended cell.*/
    #[inline]
    pub fn blended_biome_id(
        &self,
        pos: crate::host::terrain::BlockPos,
    ) -> ::core::option::Option<u8> {
        crate::host::terrain::blended_biome_id(self, pos)
    }
    /**Sets the vanilla biome of the 4 × 4 × 4 cell containing this position.
Returns false if the chunk is unloaded or the position is outside its height.*/
    #[inline]
    pub fn set_biome(
        &self,
        pos: crate::host::terrain::BlockPos,
        biome: crate::host::terrain::Biome,
    ) -> bool {
        crate::host::terrain::set_biome(self, pos, biome)
    }
    ///Returns whether precipitation is active. The local biome determines rain or snow.
    #[inline]
    pub fn is_raining(&self) -> bool {
        crate::host::weather::is_raining(self)
    }
    ///Requests a change in precipitation. A weather change handler can cancel it.
    #[inline]
    pub async fn set_raining(&self, raining: bool) {
        crate::host::weather::set_raining(self, raining).await
    }
    ///Returns whether a thunderstorm is active.
    #[inline]
    pub fn is_thundering(&self) -> bool {
        crate::host::weather::is_thundering(self)
    }
    ///Requests a change in thunder. A thunder change handler can cancel it.
    #[inline]
    pub async fn set_thundering(&self, thundering: bool) {
        crate::host::weather::set_thundering(self, thundering).await
    }
    ///Returns the remaining ticks on the rain cycle.
    #[inline]
    pub fn rain_ticks(&self) -> i32 {
        crate::host::weather::rain_ticks(self)
    }
    ///Sets the rain cycle timer in ticks without immediately changing the weather.
    #[inline]
    pub fn set_rain_ticks(&self, duration: i32) {
        crate::host::weather::set_rain_ticks(self, duration)
    }
    ///Returns the remaining ticks on the thunder cycle.
    #[inline]
    pub fn thunder_ticks(&self) -> i32 {
        crate::host::weather::thunder_ticks(self)
    }
    ///Sets the thunder cycle timer in ticks without immediately changing the weather.
    #[inline]
    pub fn set_thunder_ticks(&self, duration: i32) {
        crate::host::weather::set_thunder_ticks(self, duration)
    }
    ///Returns the remaining ticks on the clear weather override.
    #[inline]
    pub fn clear_ticks(&self) -> i32 {
        crate::host::weather::clear_ticks(self)
    }
    ///Sets the clear weather override timer in ticks without immediately changing the weather.
    #[inline]
    pub fn set_clear_ticks(&self, duration: i32) {
        crate::host::weather::set_clear_ticks(self, duration)
    }
    ///Opens a supported block entity, loading it from pending NBT when necessary.
    #[inline]
    pub fn find_block_entity(
        &self,
        pos: crate::host::world_block_entities::BlockPos,
    ) -> ::core::option::Option<crate::host::world_block_entities::BlockEntityType> {
        crate::host::world_block_entities::find(self, pos)
    }
    ///Reads unnamed Java NBT, including persistent custom data, from a live or pending block entity.
    #[inline]
    pub fn read_block_entity_nbt(
        &self,
        pos: crate::host::world_block_entities::BlockPos,
    ) -> ::core::option::Option<::std::vec::Vec<u8>> {
        crate::host::world_block_entities::read_nbt(self, pos)
    }
    /**Restores unnamed Java NBT at the destination, overriding the stored coordinates.
Replacing a live inventory closes its open screens. Malformed NBT traps the call.*/
    #[inline]
    pub fn write_block_entity_nbt(
        &self,
        pos: crate::host::world_block_entities::BlockPos,
        nbt_data: &[u8],
    ) -> ::core::result::Result<(), String> {
        crate::host::world_block_entities::write_nbt(self, pos, nbt_data)
    }
    ///Removes the block entity and closes screens backed by its inventory.
    #[inline]
    pub fn remove_block_entity(&self, pos: crate::host::world_block_entities::BlockPos) {
        crate::host::world_block_entities::remove(self, pos)
    }
    /**Places a registry state. Returns the previous state ID or an error for an unknown state.
Outside the build limits no block changes and the returned state is air.*/
    #[inline]
    pub async fn set_block_state(
        &self,
        pos: crate::host::world_blocks::BlockPos,
        state: u16,
        update_flags: crate::host::world_blocks::BlockFlags,
    ) -> ::core::result::Result<u16, String> {
        crate::host::world_blocks::set_state(self, pos, state, update_flags).await
    }
    /**Breaks a block on behalf of a player, or without a player when omitted.
Use the skip-drops flag to suppress drops.*/
    #[inline]
    pub async fn break_block(
        &self,
        pos: crate::host::world_blocks::BlockPos,
        cause: ::core::option::Option<&crate::host::world_blocks::Entity>,
        update_flags: crate::host::world_blocks::BlockFlags,
    ) -> bool {
        crate::host::world_blocks::break_block(self, pos, cause, update_flags).await
    }
    ///Uses a snapshot of the tool for loot and optionally plays the break effect.
    #[inline]
    pub async fn break_block_naturally(
        &self,
        pos: crate::host::world_blocks::BlockPos,
        tool: ::core::option::Option<&crate::host::world_blocks::ItemStack>,
        trigger_effect: bool,
        update_flags: crate::host::world_blocks::BlockFlags,
    ) -> bool {
        crate::host::world_blocks::break_naturally(
                self,
                pos,
                tool,
                trigger_effect,
                update_flags,
            )
            .await
    }
    ///Computes loot without breaking the block. The caller owns each returned stack.
    #[inline]
    pub async fn block_drops(
        &self,
        pos: crate::host::world_blocks::BlockPos,
        tool: ::core::option::Option<&crate::host::world_blocks::ItemStack>,
        entity: ::core::option::Option<&crate::host::world_blocks::Entity>,
    ) -> ::std::vec::Vec<crate::host::world_blocks::ItemStack> {
        crate::host::world_blocks::drops(self, pos, tool, entity).await
    }
    ///Checks whether the block needs a tool and whether this tool qualifies for drops.
    #[inline]
    pub async fn is_preferred_tool(
        &self,
        pos: crate::host::world_blocks::BlockPos,
        tool: ::core::option::Option<&crate::host::world_blocks::ItemStack>,
    ) -> bool {
        crate::host::world_blocks::is_preferred_tool(self, pos, tool).await
    }
    ///Sends a reusable text component to this world's players. Overlay targets the action bar.
    #[inline]
    pub fn broadcast(
        &self,
        message: &crate::host::world_effects::TextComponent,
        overlay: bool,
    ) {
        crate::host::world_effects::broadcast(self, message, overlay)
    }
    ///Plays a built-in sound. Supply a seed to synchronize the sound variant across listeners.
    #[inline]
    pub fn play_sound(
        &self,
        sound: crate::host::world_effects::Sound,
        category: crate::host::world_effects::SoundCategory,
        pos: crate::host::world_effects::Position,
        volume: f32,
        pitch: f32,
        seed: ::core::option::Option<i64>,
    ) {
        crate::host::world_effects::play_sound(
            self,
            sound,
            category,
            pos,
            volume,
            pitch,
            seed,
        )
    }
    ///Plays a named sound supplied by a client resource pack.
    #[inline]
    pub fn play_custom_sound(
        &self,
        sound_name: &str,
        category: crate::host::world_effects::SoundCategory,
        pos: crate::host::world_effects::Position,
        volume: f32,
        pitch: f32,
    ) {
        crate::host::world_effects::play_custom_sound(
            self,
            sound_name,
            category,
            pos,
            volume,
            pitch,
        )
    }
    ///Sends a particle without additional data to Java clients in this world.
    #[inline]
    pub fn spawn_particle(
        &self,
        particle: crate::host::world_effects::Particle,
        pos: crate::host::world_effects::Position,
        offset: crate::host::world_effects::Position,
        max_speed: f32,
        count: i32,
    ) {
        crate::host::world_effects::spawn_particle(
            self,
            particle,
            pos,
            offset,
            max_speed,
            count,
        )
    }
    ///Sends a Java particle to all players in the world. Data must match the particle's wire format.
    #[inline]
    pub fn spawn_particle_raw(
        &self,
        particle: crate::host::world_effects::Particle,
        force: bool,
        pos: crate::host::world_effects::Position,
        offset: crate::host::world_effects::Position,
        max_speed: f32,
        count: i32,
        data: &[u8],
    ) {
        crate::host::world_effects::spawn_particle_raw(
            self,
            particle,
            force,
            pos,
            offset,
            max_speed,
            count,
            data,
        )
    }
    ///Creates an explosion using the world's interaction rules.
    #[inline]
    pub async fn explode(
        &self,
        pos: crate::host::world_effects::Position,
        power: f32,
        interaction: crate::host::world_effects::ExplosionInteraction,
    ) {
        crate::host::world_effects::explode(self, pos, power, interaction).await
    }
    ///Strikes the given position. Effect-only lightning skips gameplay effects.
    #[inline]
    pub async fn strike_lightning(
        &self,
        pos: crate::host::world_effects::Position,
        effect_only: bool,
    ) {
        crate::host::world_effects::strike_lightning(self, pos, effect_only).await
    }
    ///Uses a generator registered by this plugin for future chunks.
    #[inline]
    pub fn set_generator_callback(&self, generator_id: u32) {
        crate::host::world_generation::set_callback(self, generator_id)
    }
    ///Replaces the base generator for future chunks while keeping existing overlays.
    #[inline]
    pub async fn set_generator_worker(
        &self,
        wasm_bytes: ::std::vec::Vec<u8>,
        config: ::std::vec::Vec<u8>,
        phases: crate::host::world_generation::GeneratorPhases,
    ) -> ::core::result::Result<(), String> {
        crate::host::world_generation::set_worker(self, wasm_bytes, config, phases).await
    }
    /**Adds a worker after the base generator. Lower priorities run first, then insertion order.

Overlays belong to the registering plugin and are removed on unload. Flat worlds reject them.
Only future chunks are affected. Structures follow the base terrain and overlays cannot run vanilla.*/
    #[inline]
    pub async fn add_generation_overlay(
        &self,
        priority: i32,
        wasm_bytes: ::std::vec::Vec<u8>,
        config: ::std::vec::Vec<u8>,
        phases: crate::host::world_generation::OverlayPhases,
    ) -> ::core::result::Result<u32, String> {
        crate::host::world_generation::add_overlay(
                self,
                priority,
                wasm_bytes,
                config,
                phases,
            )
            .await
    }
    ///Removes an overlay owned by the calling plugin. Existing chunks are unchanged.
    #[inline]
    pub async fn remove_generation_overlay(
        &self,
        id: u32,
    ) -> ::core::result::Result<(), String> {
        crate::host::world_generation::remove_overlay(self, id).await
    }
    ///Opens the shared scoreboard for this world.
    #[inline]
    pub fn shared_scoreboard(&self) -> crate::host::world_queries::Scoreboard {
        crate::host::world_queries::shared_scoreboard(self)
    }
    ///Returns a snapshot of players followed by other entities. Each handle is owned by the caller.
    #[inline]
    pub fn entities(&self) -> ::std::vec::Vec<crate::host::world_queries::Entity> {
        crate::host::world_queries::entities(self)
    }
    ///Finds a player or other entity by its runtime ID.
    #[inline]
    pub fn entity_by_id(
        &self,
        id: i32,
    ) -> ::core::option::Option<crate::host::world_queries::Entity> {
        crate::host::world_queries::by_id(self, id)
    }
    ///Looks up a UUID in this world only.
    #[inline]
    pub fn entity_by_uuid(
        &self,
        id: crate::host::world_queries::Uuid,
    ) -> ::core::option::Option<crate::host::world_queries::Entity> {
        crate::host::world_queries::by_uuid(self, id)
    }
    ///Finds entities intersecting the box between two corners, in either order.
    #[inline]
    pub fn entities_in_box(
        &self,
        min: crate::host::world_queries::Position,
        max: crate::host::world_queries::Position,
    ) -> ::std::vec::Vec<crate::host::world_queries::Entity> {
        crate::host::world_queries::in_box(self, min, max)
    }
    ///Returns the first non-air outline hit as block coordinates.
    #[inline]
    pub fn first_block_pos(
        &self,
        start: crate::host::world_queries::Position,
        end: crate::host::world_queries::Position,
    ) -> ::core::option::Option<crate::host::world_queries::Position> {
        crate::host::world_queries::first_block_pos(self, start, end)
    }
    ///Traces block outlines and optionally fluids, returning the face and exact hit position.
    #[inline]
    pub fn trace_block(
        &self,
        start: crate::host::world_queries::Position,
        end: crate::host::world_queries::Position,
        include_fluids: bool,
    ) -> ::core::option::Option<crate::host::world_queries::RayTraceBlockResult> {
        crate::host::world_queries::trace_block(self, start, end, include_fluids)
    }
    ///Returns the nearest entity hit on the segment, without testing block occlusion.
    #[inline]
    pub fn trace_entity(
        &self,
        start: crate::host::world_queries::Position,
        end: crate::host::world_queries::Position,
    ) -> ::core::option::Option<crate::host::world_queries::RayTraceEntityResult> {
        crate::host::world_queries::trace_entity(self, start, end)
    }
    ///Returns entity hits ordered by distance. Each hit owns its entity handle.
    #[inline]
    pub fn trace_entities(
        &self,
        start: crate::host::world_queries::Position,
        end: crate::host::world_queries::Position,
    ) -> ::std::vec::Vec<crate::host::world_queries::RayTraceEntityResult> {
        crate::host::world_queries::trace_entities(self, start, end)
    }
    ///Spawns a new entity with a random UUID. Returns none if the spawn is rejected.
    #[inline]
    pub async fn spawn_entity(
        &self,
        entity_type: crate::host::world_spawns::EntityType,
        pos: crate::host::world_spawns::Position,
    ) -> ::core::option::Option<crate::host::world_spawns::Entity> {
        crate::host::world_spawns::spawn(self, entity_type, pos).await
    }
    ///Spawns an entity with an explicit identity and rotation. Duplicate UUIDs can prevent registration.
    #[inline]
    pub async fn spawn_entity_with_uuid(
        &self,
        entity_type: crate::host::world_spawns::EntityType,
        pos: crate::host::world_spawns::Position,
        id: crate::host::world_spawns::Uuid,
        yaw: f32,
        pitch: f32,
    ) -> ::core::option::Option<crate::host::world_spawns::Entity> {
        crate::host::world_spawns::spawn_with_uuid(
                self,
                entity_type,
                pos,
                id,
                yaw,
                pitch,
            )
            .await
    }
    /**Spawns a copy of a stack.

Scatter uses natural block-drop offsets and velocity.
Otherwise the item starts at the exact position with no initial velocity.
This fires `EntitySpawnEvent` directly without the block loot `ItemSpawnEvent`.*/
    #[inline]
    pub async fn drop_item(
        &self,
        pos: crate::host::world_spawns::Position,
        item: &crate::host::world_spawns::ItemStack,
        scatter: bool,
    ) -> ::core::option::Option<crate::host::world_spawns::Entity> {
        crate::host::world_spawns::drop_item(self, pos, item, scatter).await
    }
    /**Drops a copy through the world's normal block loot path.
Empty stacks are ignored. `ItemSpawnEvent` runs before `EntitySpawnEvent`.*/
    #[inline]
    pub async fn drop_stack(
        &self,
        pos: crate::host::world_spawns::BlockPos,
        item: &crate::host::world_spawns::ItemStack,
    ) {
        crate::host::world_spawns::drop_stack(self, pos, item).await
    }
    /**Spawns an item with a caller-supplied UUID and rotation. The stack remains usable.
This fires `EntitySpawnEvent` directly without the block loot `ItemSpawnEvent`.*/
    #[inline]
    pub async fn spawn_item_with_uuid(
        &self,
        pos: crate::host::world_spawns::Position,
        item: &crate::host::world_spawns::ItemStack,
        id: crate::host::world_spawns::Uuid,
        yaw: f32,
        pitch: f32,
    ) -> ::core::option::Option<crate::host::world_spawns::Entity> {
        crate::host::world_spawns::spawn_item_with_uuid(self, pos, item, id, yaw, pitch)
            .await
    }
    ///Distributes a positive amount of experience across orbs. Zero does nothing.
    #[inline]
    pub async fn give_experience(
        &self,
        pos: crate::host::world_spawns::Position,
        amount: u32,
    ) {
        crate::host::world_spawns::give_experience(self, pos, amount).await
    }
    ///Spawns a single orb with a specific identity. Values above the signed integer limit are capped.
    #[inline]
    pub async fn spawn_orb_with_uuid(
        &self,
        pos: crate::host::world_spawns::Position,
        amount: u32,
        id: crate::host::world_spawns::Uuid,
        yaw: f32,
        pitch: f32,
    ) -> ::core::option::Option<crate::host::world_spawns::Entity> {
        crate::host::world_spawns::spawn_orb_with_uuid(self, pos, amount, id, yaw, pitch)
            .await
    }
    ///Returns a snapshot of the players in this world. The caller keeps the world handle.
    #[inline]
    pub fn players(&self) -> ::std::vec::Vec<crate::host::worlds::Player> {
        crate::host::worlds::players(self)
    }
    ///Counts the players in this world without allocating player handles.
    #[inline]
    pub fn player_count(&self) -> u32 {
        crate::host::worlds::player_count(self)
    }
    ///Returns the storage folder name.
    #[inline]
    pub fn name(&self) -> String {
        crate::host::worlds::name(self)
    }
    ///Identifies this loaded world instance. Reloading the world assigns a new UUID.
    #[inline]
    pub fn unique_id(&self) -> crate::host::worlds::Uuid {
        crate::host::worlds::unique_id(self)
    }
    ///Returns the world generation seed with its original signed bit pattern.
    #[inline]
    pub fn seed(&self) -> i64 {
        crate::host::worlds::seed(self)
    }
    ///Returns the dimension key, for example `minecraft:overworld`.
    #[inline]
    pub fn dimension_key(&self) -> String {
        crate::host::worlds::dimension_key(self)
    }
    ///Returns the daylight clock in ticks, without reducing it to a single day.
    #[inline]
    pub fn time_of_day(&self) -> i64 {
        crate::host::worlds::time_of_day(self)
    }
    ///Changes the daylight clock and synchronizes it with players.
    #[inline]
    pub fn set_time_of_day(&self, time: i64) {
        crate::host::worlds::set_time_of_day(self, time)
    }
    ///Returns the world's age in ticks, independently of the daylight clock.
    #[inline]
    pub fn age(&self) -> i64 {
        crate::host::worlds::age(self)
    }
    ///Changes the world age in ticks. Negative values are clamped to zero.
    #[inline]
    pub fn set_age(&self, age: i64) {
        crate::host::worlds::set_age(self, age)
    }
    ///Saves this world's loaded data without unloading the world.
    #[inline]
    pub async fn save(&self) {
        crate::host::worlds::save(self).await
    }
    ///Stores a namespaced NBT value. An invalid tree leaves the previous value intact.
    #[inline]
    pub fn set_custom_data_sync(
        &self,
        namespace: &str,
        key: &str,
        value: &crate::host::worlds::NbtTree,
    ) -> ::core::result::Result<(), String> {
        crate::host::worlds::set_custom_data(self, namespace, key, value)
    }
    ///Returns a copy of the stored NBT value, or none if the key is absent.
    #[inline]
    pub fn custom_data(
        &self,
        namespace: &str,
        key: &str,
    ) -> ::core::option::Option<crate::host::worlds::NbtTree> {
        crate::host::worlds::custom_data(self, namespace, key)
    }
    ///Removes the key if present, leaving other namespaces untouched.
    #[inline]
    pub fn remove_custom_data_sync(&self, namespace: &str, key: &str) {
        crate::host::worlds::remove_custom_data(self, namespace, key)
    }
    ///Returns whether the namespace contains the key.
    #[inline]
    pub fn has_custom_data_sync(&self, namespace: &str, key: &str) -> bool {
        crate::host::worlds::has_custom_data(self, namespace, key)
    }
    ///Returns the shared spawn position, yaw and pitch.
    #[inline]
    pub fn spawn_location(&self) -> crate::host::worlds::WorldSpawnLocation {
        crate::host::worlds::spawn_location(self)
    }
    ///Updates the shared spawn in this dimension without moving players.
    #[inline]
    pub fn set_spawn_location(&self, location: crate::host::worlds::WorldSpawnLocation) {
        crate::host::worlds::set_spawn_location(self, location)
    }
    ///Returns the configured difficulty of this world.
    #[inline]
    pub fn difficulty(&self) -> crate::host::worlds::WorldDifficulty {
        crate::host::worlds::difficulty(self)
    }
    ///Changes the difficulty for this world.
    #[inline]
    pub fn set_difficulty(&self, difficulty: crate::host::worlds::WorldDifficulty) {
        crate::host::worlds::set_difficulty(self, difficulty)
    }
    ///Reads the current boolean or integer value of a game rule.
    #[inline]
    pub fn game_rule(
        &self,
        rule: crate::host::worlds::GameRule,
    ) -> crate::host::worlds::GameRuleValue {
        crate::host::worlds::rule(self, rule)
    }
    ///Returns false if the rule is disabled, the type is wrong or the value is out of range.
    #[inline]
    pub fn set_game_rule(
        &self,
        rule: crate::host::worlds::GameRule,
        value: crate::host::worlds::GameRuleValue,
    ) -> bool {
        crate::host::worlds::set_rule(self, rule, value)
    }
}
macro_rules! sdk_exports {
    (types server) => {
        pub use $crate::host::server:: { Difficulty, Dimension };
    };
    (server) => {
        sdk_exports!(types server);
    };
    (types common) => {
        pub use $crate::host::common:: { InexpressibleHostType, RawTextComponent,
        NbtEntry, NbtTag, NbtTree, BlockPos, Position, Hand, GameMode, NamedColor,
        RgbColor, ArgbColor, ClickType, EntityPose, Locale };
    };
    (common) => {
        sdk_exports!(types common);
    };
    (types attributes) => {
        pub use $crate::host::attributes:: { Attribute, ModifierOperation,
        AttributeModifier };
    };
    (attributes) => {
        sdk_exports!(types attributes);
    };
    (types data_components) => {
        pub use $crate::host::data_components:: { DataComponent };
    };
    (data_components) => {
        sdk_exports!(types data_components);
    };
    (types text) => {
        pub use $crate::host::text:: { TextComponent };
    };
    (text) => {
        sdk_exports!(types text);
    };
    (types enchantments) => {
        pub use $crate::host::enchantments:: { AttributeModifierSlot, Enchantment,
        CustomEnchantment };
    };
    (enchantments) => {
        sdk_exports!(types enchantments); pub use $crate::host::enchantments:: {
        register_enchantment, get_enchantment, has_enchantment, get_all_enchantment_ids
        };
    };
    (types item_stack) => {
        pub use $crate::host::item_stack:: { EnchantmentValue, CustomEnchantmentValue,
        ItemAttributeModifier, DataComponentValue, ItemStack };
    };
    (item_stack) => {
        sdk_exports!(types item_stack); pub use $crate::host::item_stack:: {
        is_item_in_tag, get_items_in_tag, get_item_tags };
    };
    (types inventory) => {
        pub use $crate::host::inventory:: { Inventory, PlayerInventory };
    };
    (inventory) => {
        sdk_exports!(types inventory);
    };
    (types block_entity) => {
        pub use $crate::host::block_entity:: { DyeColor, SignText, BannerBlockEntity,
        BarrelBlockEntity, BeaconBlockEntity, BedBlockEntity, BeehiveBlockEntity,
        BellBlockEntity, BlastingFurnaceBlockEntity, BlockEntity,
        BrewingStandBlockEntity, BrushableBlockBlockEntity,
        CalibratedSculkSensorBlockEntity, CampfireBlockEntity, ChestBlockEntity,
        ChiseledBookshelfBlockEntity, CommandBlockEntity, ComparatorBlockEntity,
        ConduitBlockEntity, ContainerBlockEntity, CopperGolemStatueBlockEntity,
        CrafterBlockEntity, CreakingHeartBlockEntity, DaylightDetectorBlockEntity,
        DecoratedPotBlockEntity, DispenserBlockEntity, DropperBlockEntity,
        EnchantingTableBlockEntity, EndGatewayBlockEntity, EndPortalBlockEntity,
        EnderChestBlockEntity, FurnaceBlockEntity, HangingSignBlockEntity,
        HopperBlockEntity, JigsawBlockEntity, JukeboxBlockEntity, LecternBlockEntity,
        MapBlockEntity, MobSpawnerBlockEntity, PistonBlockEntity,
        PotentSulfurBlockEntity, SculkCatalystBlockEntity, SculkSensorBlockEntity,
        SculkShriekerBlockEntity, ShelfBlockEntity, ShulkerBoxBlockEntity,
        SignBlockEntity, SkullBlockEntity, SmokerBlockEntity, StructureBlockBlockEntity,
        TestBlockBlockEntity, TestInstanceBlockBlockEntity, TrappedChestBlockEntity,
        TrialSpawnerBlockEntity, VaultBlockEntity, BlockEntityType };
    };
    (block_entity) => {
        sdk_exports!(types block_entity);
    };
    (types entity_types) => {
        pub use $crate::host::entity_types:: { EntityType };
    };
    (entity_types) => {
        sdk_exports!(types entity_types);
    };
    (types biomes) => {
        pub use $crate::host::biomes:: { Biome };
    };
    (biomes) => {
        sdk_exports!(types biomes);
    };
    (types damage_types) => {
        pub use $crate::host::damage_types:: { DamageType };
    };
    (damage_types) => {
        sdk_exports!(types damage_types);
    };
    (types status_effect) => {
        pub use $crate::host::status_effect:: { StatusEffectType, StatusEffectInstance };
    };
    (status_effect) => {
        sdk_exports!(types status_effect);
    };
    (types world) => {
        pub use $crate::host::world:: { EquipmentSlot, PistonBehavior, PathNodeType,
        DyeColor, VillagerProfession, ExplosionInteraction, BlockFlags, Flammable,
        NoteblockInstrument, Block, BlockStateId, Entity, LivingEntity, Mob,
        RayTraceEntityResult, WorldDifficulty, HeightmapType, BoundingBox, BlockState,
        WorldSpawnLocation, BlockDirection, RayTraceBlockResult, World, PhaseMode,
        OverlayPhases, GeneratorPhases, GenerationPhase, BlockStateInfo, Chunk,
        ChunkBuffer, WorldBorder };
    };
    (world) => {
        sdk_exports!(types world);
    };
    (types uuid) => {
        pub use $crate::host::uuid:: { Uuid };
    };
    (uuid) => {
        sdk_exports!(types uuid); pub use $crate::host::uuid:: { generate, parse,
        to_string };
    };
    (types player) => {
        pub use $crate::host::player:: { PlayerWeather, ClientGameEvent, KnownServerLink,
        ServerLinkLabel, ServerLink, PlayerAbilities, PlayerSkin, SkinParts,
        BedrockStatusFlag, JavaMinecraftVersion, BedrockMinecraftVersion, ChatMode,
        JavaPlayerSettings, BedrockDeviceOs, BedrockInputMode, BedrockUiProfile,
        BedrockGraphicsMode, BedrockPlayerSettings, BedrockDisconnectReason,
        SocketTeardownPolicy, JavaKickOptions, BedrockKickOptions, Player,
        JavaResourcePack, BedrockResourcePackEntry, BedrockResourcePacksInfo, JavaPlayer,
        BedrockPlayer };
    };
    (player) => {
        sdk_exports!(types player);
    };
    (types command) => {
        pub use $crate::host::command:: { CommandError, SuggestionRequest,
        CommandSuggestion, CommandSuggestions, EntityArgument, CommandSenderType,
        PermissionLevel, SuggestionType, BossbarColor, BossbarStyle, SoundCategory,
        EntityAnchor, Number, NotInBounds, Arg, StringType, ArgumentType, Command,
        CommandNode, CommandSender, ConsumedArgs };
    };
    (command) => {
        sdk_exports!(types command);
    };
    (types mob_control) => {
        pub use $crate::host::mob_control:: { BuiltinAiGoal, SheepData, WolfData,
        CatData, VillagerData, CreeperData, SlimeData, EndermanData, IronGolemData,
        FoxData, AgeableData, ZombieData, ShulkerData, MobData };
    };
    (mob_control) => {
        sdk_exports!(types mob_control); pub use $crate::host::mob_control:: { as_entity,
        as_living, add_ai_goal, add_custom_ai_goal, clear_ai_goals, set_ai_disabled,
        is_ai_disabled, set_target, target, navigate_to, navigate_to_entity,
        stop_navigation, is_navigating, set_navigation_speed, can_reach,
        set_pathfinding_malus, pathfinding_malus, look_at, look_at_entity, data, set_data
        };
    };
    (types entity) => {
        pub use $crate::host::entity:: {};
    };
    (entity) => {
        sdk_exports!(types entity);
    };
    (types forms) => {
        pub use $crate::host::forms:: { ImageType, FormImage, SimpleFormButton,
        SimpleForm, ModalForm, CustomFormElement, CustomForm, Form };
    };
    (forms) => {
        sdk_exports!(types forms);
    };
    (types java_dialogs) => {
        pub use $crate::host::java_dialogs:: { DialogType, DialogBody, DialogInputBool,
        DialogInputText, DialogInputNumberRange, DialogInputSingleOption, DialogInput,
        AfterAction, CustomClickAction, Action, ActionButton, LinkType, LinkLabel, Link,
        Dialog };
    };
    (java_dialogs) => {
        sdk_exports!(types java_dialogs);
    };
    (types advancement) => {
        pub use $crate::host::advancement:: { FrameType, AdvancementDisplay,
        AdvancementInfo, AdvancementProgress };
    };
    (advancement) => {
        sdk_exports!(types advancement); pub use $crate::host::advancement:: { get,
        list_ids, progress, is_complete, completed_ids, selected_tab, set_selected_tab,
        award_criterion, award, revoke_criterion, revoke };
    };
    (types bans) => {
        pub use $crate::host::bans:: { BanTarget, BanOptions, BannedPlayerEntry,
        BannedIpEntry };
    };
    (bans) => {
        sdk_exports!(types bans); pub use $crate::host::bans:: { is_player_banned,
        get_player_ban, list_player_bans, unban_player, is_ip_banned, get_ip_ban,
        list_ip_bans, unban_ip, ban_connected, ban_player, ban_ip };
    };
    (types bedrock_packets) => {
        pub use $crate::host::bedrock_packets:: { ActorEventId, SActorEvent,
        AnimateAction, ActorSwingSource, SAnimate, SBlockActorData, SBlockPickRequest,
        SClientCacheBlobStatus, SClientCacheStatus, CommandOriginData, SCommandRequest,
        SContainerClose, SCursorItemDrag, SDisconnect, SEmote, SEmoteList, Action,
        SInteract, InventoryActionSource, LegacySetItemSlot, HandSlot, StackRequestItem,
        ItemStackRequestActionCreate, ItemStackRequestActionBeaconPayment,
        ItemStackRequestActionMineBlock, ItemStackRequestActionCraftRecipe,
        ItemStackRequestActionCraftRecipeAuto, ItemStackRequestActionCraftCreative,
        ItemStackRequestActionOptional, ItemStackRequestActionGrindstone,
        ItemStackRequestActionLoom, ItemStackRequestActionCraftDiscPress,
        ItemStackRequestActionCraftResultsDeprecated, LoadingScreenPacketType,
        SLoadingScreen, SLogin, LoginSkinAnimation, LoginPersonaPiece,
        LoginPersonaPieceTintColour, ClientData, SModalFormResponse,
        SPacketViolationWarning, PlayerActionType, SPlayerAction, PlayerBlockAction,
        InputMode, PlayMode, InteractionModel, InputData, SPlayerHotbar,
        AudioContentRegistrationEntry, SRegisterAudioContent, AbilityValue,
        SRequestAbility, SRequestChunkRadius, SRequestNetworkSettings,
        SResourcePackChunkRequest, SResourcePackClientResponse, RespawnState, SRespawn,
        SSetLocalPlayerAsInitialized, SSetPlayerInventoryOptions, SStonecutterSetRecipe,
        SSubClientLogin, TextPacketType, SText, SyncedAttribute, EnumData,
        ChainedSubcommandRelationship, ChainedSubcommandData, ParamData, OverloadData,
        SoftEnumData, ConstrainedValueData, CBlockActorData, CBlockEvent, CBossEvent,
        CChangeDimension, CChunkRadiusUpdated, MissingBlobData, CClientCacheMissResponse,
        BuildPlatform, GameType, PlayerPermissionLevel, CommandPermissionLevel,
        CommandData, CAvailableCommands, SerializedAbilitiesDataSerializedLayer,
        SerializedAbilitiesData, ActorLink, CContainerOpen, CContainerSetData,
        CCorrectPlayerMovePrediction, RecipeItemDescriptorItem, RecipeItemDescriptor,
        ItemDescriptorCount, RecipeUnlockRequirement, CreativeCategory, CDisconnect,
        RuleValue, GameRule, CGamerulesChanged, ItemData, CItemRegistry,
        ItemStackResponseSlotInfo, CLevelEvent, LevelEvent, CLevelSoundEvent,
        MatchmakingState, MatchmakingStateOptions, CMatchmakingState, CMobEffect,
        CModalFormRequest, CMoveActorAbsolute, CMoveActorDelta, CMovePlayer,
        CNetworkChunkPublisherUpdate, CNetworkSettings, COpenSign, SoundAttachOptions,
        AudioContentSound, CPlayAudioContent, CPlayStatus, CPlayerHotbar, SkinAnimation,
        PersonaPiece, PieceTintColor, Skin, PlayerListEntry, CPlayerList, CRemoveActor,
        CRemoveObjective, CResourcePackChunkData, CResourcePackDataInfo, PackInstanceId,
        PackIdVersion, PackInfoData, CResourcePacksInfo, MetadataValue, PropertySyncData,
        CSetActorData, CSetActorLink, CSetActorMotion, CSetDifficulty,
        CSetDisplayObjective, CSetHealth, PassengerOfBlockEmote, PassengerOfBlockData,
        CAddActor, CSetPassengerOfBlock, CSetPlayerGameType, ScoreEntry, CSetScore,
        SpawnPositionType, CSetSpawnPosition, CSetTime, TitleType, CSetTitle,
        CShowCredits, ManagedChatJoinInfo, GatheringJoinInfo, StoreEntryPointInfo,
        PresenceInfo, ServerJoinInformation, ServerTelemetryData, ExperimentToggle,
        Experiments, CResourcePackStackPacket, GamePublishSetting, LevelSettings,
        BlockProperty, CStartGame, CStonecutterSetRecipe, CTakeItemActor, CTransfer,
        CUpdateAbilities, Ability, AttributeModifier, AttributeData, CUpdateAttributes,
        CUpdateBlock, CUpdateEquip, CUpdateTrade, NetworkItemDescriptor, InventoryAction,
        UseItemTransactionData, UseItemOnEntityTransactionData,
        ReleaseItemTransactionData, TransactionData, SInventoryTransaction,
        PlayerUseItemTransactionData, PlayerInventoryAction, BedrockShapelessRecipe,
        BedrockShapedRecipe, BedrockRecipe, CCraftingData, CreativeGroupInfoPayload,
        CreativeItemEntryPayload, CCreativeContent, ItemStackWrapper, CAddItemActor,
        NetworkItemStackDescriptor, SMobEquipment, CAddPlayer, CMobArmorEquipment,
        CMobEquipment, ContainerName, FullContainerName, ItemStackRequestSlotInfo,
        ItemStackRequestActionTake, ItemStackRequestActionPlace,
        ItemStackRequestActionSwap, ItemStackRequestActionDrop,
        ItemStackRequestActionDestroy, ItemStackRequestActionConsume,
        ItemStackRequestAction, ItemStackRequest, SItemStackRequest, SPlayerAuthInput,
        CInventoryContent, CInventorySlot, ItemStackResponseContainerInfo,
        ItemStackResponseInfo, CItemStackResponse, NetworkItemStack, ServerboundPacket,
        ClientboundPacket };
    };
    (bedrock_packets) => {
        sdk_exports!(types bedrock_packets);
    };
    (types scoreboard) => {
        pub use $crate::host::scoreboard:: { RenderType, NumberFormat, DisplaySlot,
        NametagVisibility, CollisionRule, BedrockSortOrder, BedrockDisplaySlot,
        TeamSettings, BedrockScoreboard, Scoreboard };
    };
    (scoreboard) => {
        sdk_exports!(types scoreboard);
    };
    (types bedrock_clients) => {
        pub use $crate::host::bedrock_clients:: {};
    };
    (bedrock_clients) => {
        sdk_exports!(types bedrock_clients); pub use $crate::host::bedrock_clients:: {
        settings, version, protocol_version, connection_id, private_scoreboard,
        reset_scoreboard, status_flag, set_status_flag, send_resource_packs_info, kick,
        open_form, send_packet, send_raw_packet };
    };
    (types biome_registry) => {
        pub use $crate::host::biome_registry:: { BiomeConfig };
    };
    (biome_registry) => {
        sdk_exports!(types biome_registry); pub use $crate::host::biome_registry:: {
        register, get_raw_id };
    };
    (types blocks) => {
        pub use $crate::host::blocks:: {};
    };
    (blocks) => {
        sdk_exports!(types blocks); pub use $crate::host::blocks:: { resolve_state,
        state_info, by_id, by_name, all, names, count, state_count, states, state_ids,
        properties, from_state_id, default_state, state_by_id };
    };
    (types boss_bar) => {
        pub use $crate::host::boss_bar:: { BossBarColor, BossBarDivision,
        BossBarMetadata, BossBar };
    };
    (boss_bar) => {
        sdk_exports!(types boss_bar);
    };
    (types chunks) => {
        pub use $crate::host::chunks:: {};
    };
    (chunks) => {
        sdk_exports!(types chunks); pub use $crate::host::chunks:: { find, loaded,
        loaded_count, is_loaded, is_generated, load, delete, is_force_loaded,
        set_force_loaded, force_loaded };
    };
    (types screens) => {
        pub use $crate::host::screens:: { Screen };
    };
    (screens) => {
        sdk_exports!(types screens);
    };
    (types java_packets) => {
        pub use $crate::host::java_packets:: { ConfigSClientInformationConfig,
        ConfigSConfigCookieResponse, ConfigSCustomClickAction, ConfigSKeepAlive,
        ConfigSKnownPacks, ConfigSPluginMessage, ConfigSConfigPong,
        ResourcePackResponseResult, ConfigSConfigResourcePack, LoginSLoginCookieResponse,
        SEncryptionResponseRsa, SEncryptionResponseKeyExchange, SEncryptionResponse,
        LoginSLoginStart, LoginSLoginPluginResponse, SAttack, SBlockEntityTagQuery,
        SBundleItemSelected, SChangeDifficulty, SChangeGameMode, SChatAck, SChatCommand,
        ArgumentSignature, SChatCommandSigned, SChatMessage, SChunkBatch, SlotActionType,
        SClickSlot, SClientCommand, SClientInformationPlay, SCloseContainer,
        SCommandSuggestion, SConfirmTeleport, SContainerButtonClick,
        SContainerSlotStateChanged, SCookieResponse, SCustomClickAction, SCustomPayload,
        SDebugSampleSubscription, SDebugSubscriptionRequest, SEditBook, SEntityTagQuery,
        SInteract, ActionType, SJigsawGenerate, SKeepAlive, SLockDifficulty,
        SMoveVehicle, SPaddleBoat, SPickItemFromBlock, SPickItemFromEntity,
        SPlayPingRequest, SPlaceRecipe, SPlayerAbilities, SPlayerAction, Status, Action,
        SPlayerCommand, SSetPlayerGround, SPlayerInput, SPlayerPosition,
        SPlayerPositionRotation, SPlayerRotation, SPlayerSession, SPlayPong,
        SRecipeBookChangeSettings, SRecipeBookSeenRecipe, SRenameItem,
        PlayResourcePackResult, SPlayResourcePack, SSeenAdvancement, SSelectTrade,
        SSetBeacon, SSetCommandBlock, CommandBlockMode, SSetCommandMinecart,
        SSetCreativeSlot, GameRuleEntry, SSetGameRule, SSetHeldItem, SSetJigsawBlock,
        SSetStructureBlock, TestBlockMode, SSetTestBlock, SSpectateEntity, SSwingArm,
        STeleportToEntity, TestInstanceBlockAction, VarIntVector3,
        TestInstanceBlockStatus, TestInstanceBlockData, STestInstanceBlockAction,
        SUpdateSign, SUseItem, SUseItemOn, StatusSStatusPingRequest,
        ConfigCConfigAddResourcePack, ConfigCCodeOfConduct, ConfigCConfigDisconnect,
        ConfigCCookieRequest, ConfigCConfigCustomReportDetails, ConfigCFeatureFlags,
        ConfigCKnownPacks, ConfigCConfigPing, ConfigCPluginMessage,
        ConfigCConfigPostEffects, ConfigCRegistryData, ConfigCConfigRemoveResourcePack,
        ConfigCConfigServerLinks, ConfigCConfigShowDialog, ConfigCStoreCookie,
        ConfigCTransfer, ConfigCUpdateTags, LoginCApplyOptions, LoginCLoginCookieRequest,
        CEncryptionRequest, LoginCLoginDisconnect, LoginCLoginPluginRequest,
        LoginCSetCompression, CAcknowledgeBlockChange, CActionBar, CAddEntityMotion,
        CAddResourcePack, Statistic, CAwardStats, CSetBlockDestroyStage,
        CBlockEntityData, CBlockEvent, CBlockUpdate, BosseventActionAdd,
        BosseventActionUpdateStyle, BosseventAction, CBossEvent, CCenterChunk,
        CChangeDifficulty, CChunkBatchEnd, ChunkHeightmaps, ChunkBlockEntity,
        ChunkBiomeEntry, CChunksBiomes, CClearTitle, CCloseContainer, CCombatDeath,
        CCombatEnd, CommandSuggestion, CCommandSuggestions, ProtoNodeTypeLiteral,
        ArgumentTypeFloat, ArgumentTypeDouble, ArgumentTypeInteger, ArgumentTypeLong,
        ArgumentTypeEntity, ArgumentTypeVec3, ArgumentTypeVec2, ArgumentTypeScoreHolder,
        ArgumentTypeTime, ArgumentTypeResourceOrTag, ArgumentTypeResourceOrTagKey,
        ArgumentTypeResource, ArgumentTypeResourceKey, ArgumentTypeResourceSelector,
        ArgumentTypeLootTable, ArgumentTypeLootPredicate, ArgumentTypeLootModifier,
        ArgumentTypeContextFloatProvider, ArgumentTypeContextIntProvider,
        ArgumentTypeSlotSource, StringProtoArgBehavior, ArgumentType,
        SuggestionProviders, ProtoNodeTypeArgument, ProtoNodeType, ProtoNode, CCommands,
        CPlayCookieRequest, CCustomChatCompletions, CCustomPayload,
        CPlayCustomReportDetails, CDamageEvent, CDebugBlockValue, CDebugChunkValue,
        CDebugEntityValue, CDebugEvent, CDebugSample, CDeleteChat, CPlayDisconnect,
        CDisguisedChatMessage, CDisplayObjective, CEntityAnimation, CSwingArm, Animation,
        CSetEntityMetadata, CEntityPositionSync, CEntitySoundEffect, CEntityStatus,
        CEntityVelocity, CExplosion, CGameEvent, GameEvent, CGameRuleValues,
        CGameTestHighlightPos, CGameTestRelativePos, CHeadRot, CHurtAnimation,
        CInitializeWorldBorder, CItemCooldown, CKeepAlive, CLevelEvent, LightData,
        CChunkData, CLightUpdate, MapIcon, MapPatch, CMapItemData, MerchantOffer,
        CMerchantOffers, MinecartStep, CMoveMinecartAlongTrack, CMoveVehicle,
        CMultiBlockUpdate, COpenBook, COpenMountScreen, COpenScreen, COpenSignEditor,
        CParticle, CPlayPing, CPingResponse, CPlaceGhostRecipe, CPlayerAbilities,
        InitChat, PreviousMessage, FilterType, CPlayerChatMessage, CPlayerLookAt,
        CPlayerPosition, CRemovePlayerInfo, CPlayerRotation, PlayerSpawnData, CLogin,
        CPlayerSpawnPosition, CPostEffects, CProjectilePower, CRecipeBookAdd,
        CRecipeBookRemove, CRecipeBookSettings, CRemoveEntities, CRemoveMobEffect,
        CRemoveResourcePack, CResetScore, CRespawn, CSelectAdvancementsTab, CServerData,
        CPlayServerLinks, CSetBorderCenter, CSetBorderLerpSize, CSetBorderSize,
        CSetBorderWarningDelay, CSetBorderWarningDistance, CSetCamera,
        CSetChunkCacheRadius, CSetContainerContent, CSetContainerProperty,
        CSetContainerSlot, CSetCursorItem, CSetEntityLink, CSetEquipment, CSetExperience,
        CSetHealth, CSetSelectedSlot, CSetPassengers, CSetPlayerInventory, TeamMethod,
        TeamParameters, CSetPlayerTeam, CSetSimulationDistance, CUpdateTime, CTitleText,
        CTitleAnimation, CPlayShowDialog, CSoundEffect, CSpawnEntity, CStopSound,
        CStoreCookie, CSubtitle, CSystemChatMessage, CTabList, CTagQueryResponse,
        CTakeItemEntity, CTeleportEntity, CTestInstanceBlockStatus, CTickingState,
        CTickingStep, CTransfer, CUnloadChunk, CUpdateAdvancements, AttributeModifier,
        Property, CLoginSuccess, PlayerActionAddPlayer, PlayerAction, Player,
        CPlayerInfoUpdate, CUpdateAttributes, CUpdateEntityPos, CUpdateEntityPosRot,
        CUpdateEntityRot, CUpdateMobEffect, CUpdateObjectives, Mode, RenderType,
        CUpdateRecipes, CUpdateScore, CUpdateTagsPlay, WaypointOperation,
        WaypointTargetChunk, WaypointTarget, WaypointIcon, TrackedWaypoint, CWaypoint,
        CWorldEvent, StatusCPingResponse, StatusCStatusResponse, ServerboundPacket,
        ClientboundPacket };
    };
    (java_packets) => {
        sdk_exports!(types java_packets);
    };
    (types event) => {
        pub use $crate::host::event:: { ServerboundPacket, ClientboundPacket,
        EventPriority, PlayerFishState, EntityInteractionAction, InteractAction,
        ServerListPingAddress, ServerLoadType, RawPacket, JavaConnectionState,
        TargetReason, EnchantmentOffer, EnchantmentValue, PlayerJoinEvent,
        PlayerLeaveEvent, PlayerTransferEvent, PlayerLoginEvent, PlayerChatEvent,
        PlayerCommandSendEvent, PlayerPermissionCheckEvent, PlayerMoveEvent,
        PlayerTeleportEvent, PlayerChangeWorldEvent, PlayerRespawnEvent,
        PlayerExpChangeEvent, PlayerItemHeldEvent, PlayerChangedMainHandEvent,
        PlayerGamemodeChangeEvent, PlayerCustomPayloadEvent, PlayerFishEvent,
        PlayerEggThrowEvent, PlayerInteractUnknownEntityEvent, PlayerInteractEntityEvent,
        PlayerInteractEvent, PlayerToggleSneakEvent, PlayerToggleFlightEvent,
        PlayerToggleSprintEvent, InventoryClickEvent, InventoryCloseEvent,
        BlockRedstoneEvent, BlockBreakEvent, BlockBurnEvent, BlockDestroyEvent,
        BlockCanBuildEvent, BlockGrowEvent, BlockPlaceEvent, BedrockFormResponseEvent,
        DialogClickActionEvent, DialogShowEvent, DialogClearEvent, ServerCommandEvent,
        ServerListPingEvent, ServerLoadEvent, SpawnChangeEvent, ServerBroadcastEvent,
        ServerTickStartEvent, ServerTickEndEvent, TabCompleteEvent, PluginEnableEvent,
        PluginDisableEvent, ServiceRegisterEvent, ServiceUnregisterEvent,
        PacketReceivedEvent, PacketSentEvent, JavaConnectionPacketReceivedEvent,
        JavaConnectionPacketSentEvent, BedrockConnectionPacketReceivedEvent,
        BedrockConnectionPacketSentEvent, ChunkLoadEvent, ChunkSaveEvent, ChunkSendEvent,
        EntityDamageEvent, EntityDeathEvent, PlayerDeathEvent, EntitySpawnEvent,
        EntityCombustEvent, EntityRegainHealthEvent, EntityAirChangeEvent,
        EntityBreedEvent, EntityDismountEvent, EntityDyeEvent, EntityEnterLoveModeEvent,
        EntityExplodeEvent, EntityMountEvent, EntityPickupItemEvent, EntityPortalEvent,
        EntityResurrectEvent, EntityShootBowEvent, EntityTameEvent, EntityTargetEvent,
        EntityTeleportEvent, EntityToggleGlideEvent, EntityTransformEvent,
        PlayerItemConsumeEvent, PlayerItemDamageEvent, PlayerDropItemEvent,
        PlayerBedEnterEvent, PlayerBedLeaveEvent, PlayerBucketEmptyEvent,
        PlayerBucketFillEvent, BlockDamageEvent, BlockIgniteEvent, BlockFromToEvent,
        BlockFormEvent, BlockFadeEvent, BlockDispenseEvent, BlockExplodeEvent,
        BlockPhysicsEvent, BlockPistonExtendEvent, BlockPistonRetractEvent,
        NotePlayEvent, SignChangeEvent, SpongeAbsorbEvent, TntPrimeEvent,
        WeatherChangeEvent, ThunderChangeEvent, WorldLoadEvent, WorldUnloadEvent,
        AsyncStructureGenerateEvent, AsyncStructureSpawnEvent, ChunkPopulateEvent,
        ChunkUnloadEvent, EntitiesLoadEvent, EntitiesUnloadEvent, GenericGameEvent,
        LootGenerateEvent, PortalCreateEvent, StructureGrowEvent, TimeSkipEvent,
        WorldInitEvent, WorldSaveEvent, InventoryOpenEvent, InventoryDragEvent,
        CraftItemEvent, FurnaceSmeltEvent, BrewEvent, BrewingStandFuelEvent,
        FurnaceBurnEvent, FurnaceExtractEvent, FurnaceStartSmeltEvent,
        HopperInventorySearchEvent, InventoryCreativeEvent, InventoryInteractEvent,
        InventoryMoveItemEvent, InventoryPickupItemEvent, PrepareAnvilEvent,
        PrepareGrindstoneEvent, PrepareInventoryResultEvent, PrepareItemCraftEvent,
        PrepareSmithingEvent, SmithItemEvent, TradeSelectEvent,
        VehicleBlockCollisionEvent, VehicleCollisionEvent, VehicleCreateEvent,
        VehicleDamageEvent, VehicleDestroyEvent, VehicleEnterEvent,
        VehicleEntityCollisionEvent, VehicleExitEvent, VehicleMoveEvent,
        VehicleUpdateEvent, PrepareItemEnchantEvent, EnchantItemEvent,
        MapInitializeEvent, HangingBreakEvent, HangingBreakByEntityEvent,
        HangingPlaceEvent, BellResonateEvent, BellRingEvent, BlockBrushEvent,
        BlockCookEvent, BlockDamageAbortEvent, BlockDispenseArmorEvent,
        BlockDispenseLootEvent, BlockDropItemEvent, BlockExpEvent, BlockFertilizeEvent,
        BlockMultiPlaceEvent, BlockReceiveGameEvent, BlockShearEntityEvent,
        BlockSpreadEvent, BrewingStartEvent, CampfireStartEvent,
        CauldronLevelChangeEvent, CrafterCraftEvent, EntityBlockFormEvent,
        FluidLevelChangeEvent, InventoryBlockStartEvent, LeavesDecayEvent,
        MoistureChangeEvent, SculkBloomEvent, VaultDisplayItemEvent, CreatureSpawnEvent,
        EnderDragonChangePhaseEvent, EntityBreakDoorEvent, EntityChangeBlockEvent,
        EntityDamageByBlockEvent, EntityDamageByEntityEvent, EntityDropItemEvent,
        EntityEnterBlockEvent, EntityExhaustionEvent, EntityInteractEvent,
        EntityKnockbackEvent, EntityPlaceEvent, EntityPoseChangeEvent,
        EntityPotionEffectEvent, EntitySpellCastEvent, EntityTargetLivingEntityEvent,
        EntityToggleSitEvent, EntityToggleSwimEvent, ExplosionPrimeEvent,
        FireworkExplodeEvent, FoodLevelChangeEvent, ItemDespawnEvent, ItemMergeEvent,
        ItemSpawnEvent, PiglinBarterEvent, ProjectileHitEvent, ProjectileLaunchEvent,
        SheepDyeWoolEvent, SheepRegrowWoolEvent, SlimeSplitEvent,
        StriderTemperatureChangeEvent, VillagerAcquireTradeEvent,
        VillagerCareerChangeEvent, VillagerReplenishTradeEvent, WardenAngerChangeEvent,
        AreaEffectCloudApplyEvent, ArrowBodyCountChangeEvent, BatToggleSleepEvent,
        CreeperPowerEvent, EntityCombustByBlockEvent, EntityCombustByEntityEvent,
        EntityKnockbackByEntityEvent, EntityPortalEnterEvent, EntityPortalExitEvent,
        EntityRemoveEvent, EntityTargetBlockEvent, EntityUnleashEvent, ExpBottleEvent,
        HorseJumpEvent, LingeringPotionSplashEvent, PigZapEvent, PigZombieAngerEvent,
        PotionSplashEvent, SpawnerSpawnEvent, TrialSpawnerSpawnEvent,
        VillagerReputationChangeEvent, AsyncPlayerChatEvent, AsyncPlayerPreLoginEvent,
        PlayerAdvancementDoneEvent, PlayerAnimationEvent,
        PlayerArmorStandManipulateEvent, PlayerBucketEntityEvent,
        PlayerChangedWorldEvent, PlayerChannelEvent, PlayerCommandPreprocessEvent,
        PlayerEditBookEvent, PlayerElytraBoostEvent, PlayerExpCooldownChangeEvent,
        PlayerHarvestBlockEvent, PlayerHideEntityEvent, PlayerItemBreakEvent,
        PlayerItemMendEvent, PlayerKickEvent, PlayerLeashEntityEvent,
        PlayerLevelChangeEvent, PlayerLocaleChangeEvent, PlayerNameEntityEvent,
        PlayerOpenSignEvent, PlayerPortalEvent, PlayerPreLoginEvent, PlayerRiptideEvent,
        PlayerShearEntityEvent, PlayerShowEntityEvent, PlayerSpawnChangeEvent,
        PlayerStatisticIncrementEvent, PlayerSwapHandsEvent, PlayerTakeLecternBookEvent,
        PlayerUnleashEntityEvent, PlayerVelocityEvent, PlayerInputEvent,
        PlayerInteractAtEntityEvent, PlayerLinksSendEvent, PlayerPickupArrowEvent,
        PlayerRecipeBookClickEvent, PlayerRecipeBookSettingsChangeEvent,
        PlayerRecipeDiscoverEvent, PlayerRegisterChannelEvent,
        PlayerResourcePackStatusEvent, PlayerSpawnLocationEvent,
        PlayerUnregisterChannelEvent, RaidFinishEvent, RaidSpawnWaveEvent, RaidStopEvent,
        RaidTriggerEvent, LightningStrikeEvent, EventType, Event };
    };
    (event) => {
        sdk_exports!(types event);
    };
    (types permission) => {
        pub use $crate::host::permission:: { PermissionLevel, PermissionDefault,
        PermissionChild, Permission };
    };
    (permission) => {
        sdk_exports!(types permission); pub use $crate::host::permission:: {
        get_all_permissions, get_op_permission_level };
    };
    (types context) => {
        pub use $crate::host::context:: { MarketplaceMetadata, Context };
    };
    (context) => {
        sdk_exports!(types context);
    };
    (types datapack) => {
        pub use $crate::host::datapack:: { DatapackInfo, EnablePosition };
    };
    (datapack) => {
        sdk_exports!(types datapack); pub use $crate::host::datapack:: { list_all_packs,
        list_enabled_packs, list_available_packs, get_pack, is_enabled, enable_pack,
        disable_pack, reload, execute_function };
    };
    (types display) => {
        pub use $crate::host::display:: { BillboardMode, ItemDisplayMode, TextAlignment,
        Vector3f, Quaternionf, DisplayTransformation, BlockDisplayEntity, DisplayEntity,
        InteractionEntity, ItemDisplayEntity, TextDisplayEntity };
    };
    (display) => {
        sdk_exports!(types display);
    };
    (types entity_movement) => {
        pub use $crate::host::entity_movement:: {};
    };
    (entity_movement) => {
        sdk_exports!(types entity_movement); pub use $crate::host::entity_movement:: {
        teleport, vehicle, passengers, mount, dismount, eject_passengers };
    };
    (types entity_queries) => {
        pub use $crate::host::entity_queries:: {};
    };
    (entity_queries) => {
        sdk_exports!(types entity_queries); pub use $crate::host::entity_queries:: {
        pose, set_pose, set_swimming, name, set_custom_name, clear_custom_name,
        custom_name, bounds, nearby, trace_block, trace_entity, as_living, as_mob,
        set_custom_data, custom_data, remove_custom_data, has_custom_data, kind,
        max_freeze_ticks, max_air, remaining_air, set_remaining_air, item_stack_copy,
        set_item_stack, pickup_delay, set_pickup_delay };
    };
    (types entity_state) => {
        pub use $crate::host::entity_state:: {};
    };
    (entity_state) => {
        sdk_exports!(types entity_state); pub use $crate::host::entity_state:: { id,
        get_uuid, get_world, get_position, velocity, set_velocity, yaw, pitch, head_yaw,
        body_yaw, set_rotation, width, height, eye_height, eye_position, is_on_ground,
        is_sneaking, is_sprinting, is_swimming, is_fall_flying, is_invisible, is_glowing,
        is_invulnerable, is_custom_name_visible, is_in_water, is_in_lava,
        has_visual_fire, set_sneaking, set_sprinting, set_fall_flying, set_invisible,
        set_glowing, set_custom_name_visible, set_silent, set_invulnerable, is_silent,
        is_in_water_or_rain, has_gravity, set_gravity, set_visual_fire, is_on_fire,
        fire_ticks, set_fire_ticks, ticks_lived, set_ticks_lived, portal_cooldown,
        set_portal_cooldown, fall_distance, set_fall_distance, freeze_ticks,
        set_freeze_ticks, is_frozen, is_alive, remove, add_scoreboard_tag,
        remove_scoreboard_tag, scoreboard_tags, has_scoreboard_tag };
    };
    (types gui) => {
        pub use $crate::host::gui:: { Gui };
    };
    (gui) => {
        sdk_exports!(types gui);
    };
    (types i18n) => {
        pub use $crate::host::i18n:: {};
    };
    (i18n) => {
        sdk_exports!(types i18n); pub use $crate::host::i18n:: { translate,
        load_translations };
    };
    (types ipc) => {
        pub use $crate::host::ipc:: { PluginId, IpcMessage };
    };
    (ipc) => {
        sdk_exports!(types ipc); pub use $crate::host::ipc:: { send };
    };
    (types entity_statuses) => {
        pub use $crate::host::entity_statuses:: { EntityStatus };
    };
    (entity_statuses) => {
        sdk_exports!(types entity_statuses);
    };
    (types java_clients) => {
        pub use $crate::host::java_clients:: {};
    };
    (java_clients) => {
        sdk_exports!(types java_clients); pub use $crate::host::java_clients:: {
        settings, version, connection_id, brand, server_address, private_scoreboard,
        reset_scoreboard, delete_message, delete_cached_message, send_game_event,
        send_entity_status, send_custom_payload, send_resource_pack,
        remove_resource_pack, clear_resource_packs, kick, show_dialog, clear_dialog,
        send_packet, send_raw_packet, send_unobserved };
    };
    (types living) => {
        pub use $crate::host::living:: {};
    };
    (living) => {
        sdk_exports!(types living); pub use $crate::host::living:: { as_entity, as_mob,
        health, set_health, max_health, set_max_health, heal, damage, is_dead,
        hurt_cooldown, set_hurt_cooldown, last_damage, set_last_damage, absorption,
        set_absorption, attribute_value, attribute_base, set_attribute_base,
        put_attribute_modifier, remove_attribute_modifier, attribute_modifiers,
        reset_attribute, equipment, set_equipment, clear_equipment, is_climbing,
        is_riptiding, is_sleeping, is_blocking, swing_hand, age, set_age, add_effect,
        remove_effect, has_effect, effect, active_effects, clear_effects };
    };
    (types logging) => {
        pub use $crate::host::logging:: { Level };
    };
    (logging) => {
        sdk_exports!(types logging); pub use $crate::host::logging:: { log, log_tracing
        };
    };
    (types messages) => {
        pub use $crate::host::messages:: {};
    };
    (messages) => {
        sdk_exports!(types messages); pub use $crate::host::messages:: { broadcast,
        set_tab_list, delete };
    };
    (types operators) => {
        pub use $crate::host::operators:: { OpEntry };
    };
    (operators) => {
        sdk_exports!(types operators); pub use $crate::host::operators:: { is_op, get_op,
        get_permission_level, list_ops, op_player, deop_player };
    };
    (types particles) => {
        pub use $crate::host::particles:: { Particle };
    };
    (particles) => {
        sdk_exports!(types particles);
    };
    (types sounds) => {
        pub use $crate::host::sounds:: { SoundCategory, Sound };
    };
    (sounds) => {
        sdk_exports!(types sounds);
    };
    (types player_effects) => {
        pub use $crate::host::player_effects:: { CompletionAction };
    };
    (player_effects) => {
        sdk_exports!(types player_effects); pub use $crate::host::player_effects:: {
        show_equipment, send_system_message, set_tab_list_header_footer, show_title,
        show_subtitle, show_action_bar, set_title_times, reset_title, set_camera,
        camera_entity_id, look_at, update_chat_completions, play_sound,
        play_custom_sound, play_entity_sound, stop_sound, stop_custom_sound,
        spawn_particle, spawn_particle_raw };
    };
    (types server_status) => {
        pub use $crate::host::server_status:: { SysInfo, ServerTickInfo, SoundEntry };
    };
    (server_status) => {
        sdk_exports!(types server_status); pub use $crate::host::server_status:: {
        is_difficulty_locked, get_player_count, get_mspt, get_tps, get_max_players,
        is_hardcore, is_online_mode, get_motd, is_nether_allowed, is_end_allowed,
        get_view_distance, get_simulation_distance, get_spawn_protection_radius,
        get_port, get_minecraft_version, is_pvp_enabled, is_whitelist_enforced,
        get_idle_timeout, get_sys_info, get_tick_info, list_sounds, get_java_ip,
        get_bedrock_ip, has_world, get_difficulty, get_default_game_mode };
    };
    (types statistics) => {
        pub use $crate::host::statistics:: { StatisticCategory, CustomStatistic };
    };
    (statistics) => {
        sdk_exports!(types statistics);
    };
    (types players) => {
        pub use $crate::host::players:: { SpawnPoint };
    };
    (players) => {
        sdk_exports!(types players); pub use $crate::host::players:: { online, by_name,
        by_uuid, as_entity, profile_uuid, name, feet_position, yaw, pitch, current_world,
        current_game_mode, set_game_mode, locale, ping_ms, command_level,
        set_permission_level, set_permission, unset_permission, permission_override,
        has_permission, display_name, set_display_name, tab_list_name, set_tab_list_name,
        team_name, start_cooldown, cooldown_fraction, cooldown_ticks, is_on_cooldown,
        set_flight_allowed, set_fly_speed, set_walk_speed, set_invulnerable, set_time,
        reset_time, time_override, is_time_relative, client_view_distance, hide, show,
        can_see, set_tab_list_order, set_tab_list_latency, set_listed, is_sleeping,
        is_sleeping_ignored, set_sleeping_ignored, is_movement_locked,
        set_movement_locked, food_level, set_food_level, saturation, set_saturation,
        exhaustion, set_exhaustion, sync_health, send_hurt_animation, experience_level,
        experience_progress, experience_points, points_per_level, set_experience_level,
        set_experience_points, add_experience_levels, add_experience_points, is_flying,
        set_flying, socket_address, port, wake_up, respawn, respawn_point,
        set_respawn_point, clear_respawn_point, last_death_location, sleep, set_weather,
        reset_weather, weather_override, set_compass_target, compass_target,
        send_block_change, reset_block_change, send_block_damage, open_book,
        open_sign_editor, swing_hand, selected_slot, has_open_inventory, set_velocity,
        apply_knockback, set_sprinting, change_world, statistic, set_statistic,
        increment_statistic, custom_statistic_value, set_custom_statistic,
        increment_custom_statistic, send_stats, post_effects, has_post_effect,
        add_post_effect, remove_post_effect, clear_post_effects, send_post_effects,
        break_block, can_harvest_block, mining_speed, trace_block, trace_entity, storage,
        ender_chest, open_ender_chest, close_inventory, drop_held_item, drop_item,
        damage_equipment, damage_stack, as_living, kill, remove_effect, clear_effects,
        abilities, set_abilities, skin, set_skin, visible_skin_parts, set_skin_parts,
        as_java, as_bedrock, set_server_links, transfer, execute_command, chat };
    };
    (types recipe) => {
        pub use $crate::host::recipe:: { RecipeCategory, Ingredient, ShapedRecipe,
        ShapelessRecipe, CookingRecipe, CookingType };
    };
    (recipe) => {
        sdk_exports!(types recipe); pub use $crate::host::recipe:: { register_shaped,
        register_shapeless, register_cooking };
    };
    (types scheduler) => {
        pub use $crate::host::scheduler:: {};
    };
    (scheduler) => {
        sdk_exports!(types scheduler); pub use $crate::host::scheduler:: { after, every,
        cancel };
    };
    (types server_control) => {
        pub use $crate::host::server_control:: {};
    };
    (server_control) => {
        sdk_exports!(types server_control); pub use $crate::host::server_control:: {
        set_idle_timeout, set_tick_rate, set_tick_frozen, set_difficulty_locked,
        save_all, shutdown, set_difficulty, set_default_game_mode, execute_as_console,
        execute_as_player, broadcast_links };
    };
    (types tags) => {
        pub use $crate::host::tags:: {};
    };
    (tags) => {
        sdk_exports!(types tags); pub use $crate::host::tags:: { contains_block,
        contains_block_id, blocks, block_ids, for_block, contains_entity_type,
        entity_types, for_entity_type };
    };
    (types terrain) => {
        pub use $crate::host::terrain:: {};
    };
    (terrain) => {
        sdk_exports!(types terrain); pub use $crate::host::terrain:: { sea_level, min_y,
        max_y_exclusive, height, logical_height, surface_y, height_at, biome_id,
        sky_light, block_light, set_sky_light, set_block_light, block_state_id,
        block_state_at, blended_biome_id, set_biome };
    };
    (types weather) => {
        pub use $crate::host::weather:: {};
    };
    (weather) => {
        sdk_exports!(types weather); pub use $crate::host::weather:: { is_raining,
        set_raining, is_thundering, set_thundering, rain_ticks, set_rain_ticks,
        thunder_ticks, set_thunder_ticks, clear_ticks, set_clear_ticks };
    };
    (types whitelist) => {
        pub use $crate::host::whitelist:: { WhitelistEntry };
    };
    (whitelist) => {
        sdk_exports!(types whitelist); pub use $crate::host::whitelist:: { is_enabled,
        set_enabled, is_whitelisted, add_player, remove_player, list_entries };
    };
    (types world_block_entities) => {
        pub use $crate::host::world_block_entities:: {};
    };
    (world_block_entities) => {
        sdk_exports!(types world_block_entities); pub use
        $crate::host::world_block_entities:: { find, read_nbt, write_nbt, remove };
    };
    (types world_blocks) => {
        pub use $crate::host::world_blocks:: {};
    };
    (world_blocks) => {
        sdk_exports!(types world_blocks); pub use $crate::host::world_blocks:: {
        set_state, break_block, break_naturally, drops, is_preferred_tool };
    };
    (types world_effects) => {
        pub use $crate::host::world_effects:: {};
    };
    (world_effects) => {
        sdk_exports!(types world_effects); pub use $crate::host::world_effects:: {
        broadcast, play_sound, play_custom_sound, spawn_particle, spawn_particle_raw,
        explode, strike_lightning };
    };
    (types world_generation) => {
        pub use $crate::host::world_generation:: {};
    };
    (world_generation) => {
        sdk_exports!(types world_generation); pub use $crate::host::world_generation:: {
        set_callback, open, set_worker, add_overlay, remove_overlay };
    };
    (types world_queries) => {
        pub use $crate::host::world_queries:: {};
    };
    (world_queries) => {
        sdk_exports!(types world_queries); pub use $crate::host::world_queries:: {
        shared_scoreboard, entities, by_id, by_uuid, in_box, first_block_pos,
        trace_block, trace_entity, trace_entities };
    };
    (types world_spawns) => {
        pub use $crate::host::world_spawns:: {};
    };
    (world_spawns) => {
        sdk_exports!(types world_spawns); pub use $crate::host::world_spawns:: { spawn,
        spawn_with_uuid, drop_item, drop_stack, spawn_item_with_uuid, give_experience,
        spawn_orb_with_uuid };
    };
    (types game_rules) => {
        pub use $crate::host::game_rules:: { GameRule, GameRuleValue };
    };
    (game_rules) => {
        sdk_exports!(types game_rules);
    };
    (types worlds) => {
        pub use $crate::host::worlds:: {};
    };
    (worlds) => {
        sdk_exports!(types worlds); pub use $crate::host::worlds:: { loaded, by_name,
        players, player_count, open, unload, name, unique_id, seed, dimension_key,
        time_of_day, set_time_of_day, age, set_age, save, set_custom_data, custom_data,
        remove_custom_data, has_custom_data, spawn_location, set_spawn_location,
        difficulty, set_difficulty, rule, set_rule };
    };
    (types game_events) => {
        pub use $crate::host::game_events:: { GameEvent };
    };
    (game_events) => {
        sdk_exports!(types game_events);
    };
    (types potions) => {
        pub use $crate::host::potions:: { PotionType };
    };
    (potions) => {
        sdk_exports!(types potions);
    };
    (types gametest) => {
        pub use $crate::host::gametest:: { BlockPermutation, VoidCallbackId,
        TestCallbackId, AsyncTestCallbackId, BlockPredicateCallbackId,
        EntityPredicateCallbackId, Test };
    };
    (gametest) => {
        sdk_exports!(types gametest); pub use $crate::host::gametest:: {
        register_function };
    };
}
macro_rules! sdk_guest_bindings {
    () => {
        impl < P : Plugin > $crate::wit::Guest for Component < P > { fn init_plugin() {
        dispatch!(init_plugin()) } async fn on_load(arg0 : $crate::wit::Context) ->
        ::core::result::Result < (), String > { dispatch!(on_load(arg0)) . await } async
        fn on_unload(arg0 : $crate::wit::Context) -> ::core::result::Result < (), String
        > { dispatch!(on_unload(arg0)) . await } async fn handle_event(arg0 : u32, arg1 :
        & $crate::wit::Event) { dispatch!(handle_event(arg0, arg1)) . await } async fn
        handle_command(arg0 : u32, arg1 : $crate::wit::CommandSender, arg2 :
        $crate::wit::ConsumedArgs) -> ::core::result::Result < i32,
        $crate::wit::CommandError > { dispatch!(handle_command(arg0, arg1, arg2)) . await
        } async fn handle_command_suggestion(arg0 : u32, arg1 :
        $crate::wit::CommandSender, arg2 : $crate::wit::SuggestionRequest) ->
        $crate::wit::CommandSuggestions { dispatch!(handle_command_suggestion(arg0, arg1,
        arg2)) . await } async fn handle_task(arg0 : u32) { dispatch!(handle_task(arg0))
        . await } async fn handle_ipc_message(arg0 : $crate::wit::PluginId, arg1 :
        $crate::wit::IpcMessage) -> ::core::result::Result < $crate::wit::IpcMessage,
        String > { dispatch!(handle_ipc_message(arg0, arg1)) . await } async fn
        handle_ai_goal_can_start(arg0 : u32, arg1 : $crate::wit::Entity) -> bool {
        dispatch!(handle_ai_goal_can_start(arg0, arg1)) . await } async fn
        handle_ai_goal_should_continue(arg0 : u32, arg1 : $crate::wit::Entity) -> bool {
        dispatch!(handle_ai_goal_should_continue(arg0, arg1)) . await } async fn
        handle_ai_goal_start(arg0 : u32, arg1 : $crate::wit::Entity) {
        dispatch!(handle_ai_goal_start(arg0, arg1)) . await } async fn
        handle_ai_goal_tick(arg0 : u32, arg1 : $crate::wit::Entity) {
        dispatch!(handle_ai_goal_tick(arg0, arg1)) . await } async fn
        handle_ai_goal_stop(arg0 : u32, arg1 : $crate::wit::Entity) {
        dispatch!(handle_ai_goal_stop(arg0, arg1)) . await } async fn
        handle_generate_phase(arg0 : u32, arg1 : $crate::wit::GenerationPhase, arg2 :
        $crate::wit::ChunkBuffer) { dispatch!(handle_generate_phase(arg0, arg1, arg2)) .
        await } } impl < P : Plugin >
        $crate::wit::exports::pumpkin::plugin::metadata::Guest for Component < P > { fn
        get_metadata() -> $crate::wit::exports::pumpkin::plugin::metadata::PluginMetadata
        { dispatch!(metadata get_metadata()) } } impl < P : Plugin >
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::Guest for Component <
        P > { fn invoke_void(arg0 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::VoidCallbackId) {
        dispatch!(gametest_callbacks invoke_void(arg0)) } fn invoke_test(arg0 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::TestCallbackId, arg1 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::Test) {
        dispatch!(gametest_callbacks invoke_test(arg0, arg1)) } async fn
        invoke_async_test(arg0 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::AsyncTestCallbackId,
        arg1 : $crate::wit::exports::pumpkin::plugin::gametest_callbacks::Test) {
        dispatch!(gametest_callbacks invoke_async_test(arg0, arg1)) . await } fn
        invoke_block_predicate(arg0 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::BlockPredicateCallbackId,
        arg1 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::BlockPermutation) ->
        bool { dispatch!(gametest_callbacks invoke_block_predicate(arg0, arg1)) } fn
        invoke_entity_predicate(arg0 :
        $crate::wit::exports::pumpkin::plugin::gametest_callbacks::EntityPredicateCallbackId,
        arg1 : & $crate::wit::exports::pumpkin::plugin::gametest_callbacks::Entity) ->
        bool { dispatch!(gametest_callbacks invoke_entity_predicate(arg0, arg1)) } }
    };
}
