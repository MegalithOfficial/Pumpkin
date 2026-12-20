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
}
#[allow(clippy::too_many_arguments, reason = "Forward the complete interface signature")]
impl crate::host::world::World {
    ///Returns a snapshot of the players in this world. The caller keeps the world handle.
    #[inline]
    pub fn players(&self) -> ::std::vec::Vec<crate::host::worlds::Player> {
        crate::host::worlds::players(self)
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
    (types game_rules) => {
        pub use $crate::host::game_rules:: { GameRule, GameRuleValue };
    };
    (game_rules) => {
        sdk_exports!(types game_rules);
    };
    (types particles) => {
        pub use $crate::host::particles:: { Particle };
    };
    (particles) => {
        sdk_exports!(types particles);
    };
    (types scoreboard) => {
        pub use $crate::host::scoreboard:: { RenderType, NumberFormat, DisplaySlot,
        NametagVisibility, CollisionRule, BedrockSortOrder, BedrockDisplaySlot,
        TeamSettings, BedrockScoreboard, Scoreboard };
    };
    (scoreboard) => {
        sdk_exports!(types scoreboard);
    };
    (types sounds) => {
        pub use $crate::host::sounds:: { SoundCategory, Sound };
    };
    (sounds) => {
        sdk_exports!(types sounds);
    };
    (types uuid) => {
        pub use $crate::host::uuid:: { Uuid };
    };
    (uuid) => {
        sdk_exports!(types uuid); pub use $crate::host::uuid:: { generate, parse,
        to_string };
    };
    (types world) => {
        pub use $crate::host::world:: { EquipmentSlot, PistonBehavior, PathNodeType,
        DyeColor, VillagerProfession, ExplosionInteraction, BlockFlags, Flammable,
        NoteblockInstrument, Block, BlockStateId, Entity, LivingEntity, Mob,
        RayTraceEntityResult, WorldDifficulty, HeightmapType, BoundingBox, BlockState,
        WorldSpawnLocation, BlockDirection, RayTraceBlockResult, World, PhaseMode,
        OverlayPhases, GeneratorPhases, GenerationPhase, BlockStateInfo, BuiltinAiGoal,
        SheepData, WolfData, CatData, VillagerData, CreeperData, SlimeData, EndermanData,
        IronGolemData, FoxData, AgeableData, ZombieData, ShulkerData, MobData, Chunk,
        ChunkBuffer, WorldBorder };
    };
    (world) => {
        sdk_exports!(types world);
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
    (types advancement) => {
        pub use $crate::host::advancement:: { FrameType, AdvancementDisplay,
        AdvancementInfo, AdvancementProgress };
    };
    (advancement) => {
        sdk_exports!(types advancement); pub use $crate::host::advancement:: { get,
        list_ids };
    };
    (types bans) => {
        pub use $crate::host::bans:: { BanTarget, BanOptions, BannedPlayerEntry,
        BannedIpEntry };
    };
    (bans) => {
        sdk_exports!(types bans); pub use $crate::host::bans:: { is_player_banned,
        get_player_ban, list_player_bans, unban_player, is_ip_banned, get_ip_ban,
        list_ip_bans, unban_ip, ban_player, ban_ip };
    };
    (types entity_statuses) => {
        pub use $crate::host::entity_statuses:: { EntityStatus };
    };
    (entity_statuses) => {
        sdk_exports!(types entity_statuses);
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
    (types permission) => {
        pub use $crate::host::permission:: { PermissionLevel, PermissionDefault,
        PermissionChild, Permission };
    };
    (permission) => {
        sdk_exports!(types permission); pub use $crate::host::permission:: {
        get_all_permissions, get_op_permission_level };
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
    (types player) => {
        pub use $crate::host::player:: { PlayerWeather, ClientGameEvent, KnownServerLink,
        ServerLinkLabel, ServerLink, PlayerAbilities, PlayerSkin, SkinParts,
        BedrockStatusFlag, JavaMinecraftVersion, BedrockMinecraftVersion, ChatMode,
        JavaPlayerSettings, BedrockDeviceOs, BedrockInputMode, BedrockUiProfile,
        BedrockGraphicsMode, BedrockPlayerSettings, BedrockDisconnectReason,
        SocketTeardownPolicy, JavaKickOptions, BedrockKickOptions, Player,
        JavaResourcePack, BedrockResourcePackEntry, BedrockResourcePacksInfo, JavaPlayer,
        BedrockPlayer, CompletionAction, SpawnPoint };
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
    (types entity) => {
        pub use $crate::host::entity:: {};
    };
    (entity) => {
        sdk_exports!(types entity);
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
    (types screens) => {
        pub use $crate::host::screens:: { Screen };
    };
    (screens) => {
        sdk_exports!(types screens);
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
    (types entity_queries) => {
        pub use $crate::host::entity_queries:: {};
    };
    (entity_queries) => {
        sdk_exports!(types entity_queries); pub use $crate::host::entity_queries:: {
        max_freeze_ticks, max_air };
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
    (types players) => {
        pub use $crate::host::players:: {};
    };
    (players) => {
        sdk_exports!(types players); pub use $crate::host::players:: { online, by_name,
        by_uuid };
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
    (types whitelist) => {
        pub use $crate::host::whitelist:: { WhitelistEntry };
    };
    (whitelist) => {
        sdk_exports!(types whitelist); pub use $crate::host::whitelist:: { is_enabled,
        set_enabled, is_whitelisted, add_player, remove_player, list_entries };
    };
    (types world_generation) => {
        pub use $crate::host::world_generation:: {};
    };
    (world_generation) => {
        sdk_exports!(types world_generation); pub use $crate::host::world_generation:: {
        open };
    };
    (types worlds) => {
        pub use $crate::host::worlds:: {};
    };
    (worlds) => {
        sdk_exports!(types worlds); pub use $crate::host::worlds:: { loaded, by_name,
        players, open, unload };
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
