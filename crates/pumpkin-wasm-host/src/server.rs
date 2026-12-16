use super::{AccessorExt, in_active_context, run_blocking};
use crate::LockIgnorePoison;
use crate::RequireServer;

use wasmtime::component::{Accessor, HasSelf, Resource};

use pumpkin::plugin::server::CommandSender as WasmCommandSender;
use pumpkin_core::command::CommandSender;

use crate::state::PluginHostState;
use crate::{
    pumpkin::{
        self,
        plugin::{
            player::Player,
            server::{Difficulty, Dimension, Server},
            uuid::Uuid as WitUuid,
        },
    },
    uuid::UuidExt,
};
use pumpkin_core::data::datapack::dynamic_registry_manager::RegisterEntryError;

impl pumpkin::plugin::server::Host for PluginHostState {}

impl pumpkin::plugin::server::HostServer for PluginHostState {
    fn get_difficulty(&mut self, _res: Resource<Server>) -> wasmtime::Result<Difficulty> {
        let server = self.require_server()?;

        Ok(match server.get_difficulty() {
            pumpkin_util::Difficulty::Peaceful => Difficulty::Peaceful,
            pumpkin_util::Difficulty::Easy => Difficulty::Easy,
            pumpkin_util::Difficulty::Normal => Difficulty::Normal,
            pumpkin_util::Difficulty::Hard => Difficulty::Hard,
        })
    }

    fn get_all_players(
        &mut self,
        _res: Resource<Server>,
    ) -> wasmtime::Result<Vec<Resource<Player>>> {
        let server = self.require_server()?;

        Ok(server
            .get_all_players()
            .into_iter()
            .map(|player| self.add(player).expect("failed to add player resource"))
            .collect())
    }

    fn get_player_by_name(
        &mut self,
        _rep: Resource<Server>,
        name: String,
    ) -> wasmtime::Result<Option<Resource<Player>>> {
        let server = self.require_server()?;

        server
            .get_player_by_name(&name)
            .map(|player| self.add(player))
            .transpose()
    }

    fn get_player_by_uuid(
        &mut self,
        _rep: Resource<Server>,
        id: WitUuid,
    ) -> wasmtime::Result<Option<Resource<Player>>> {
        let uuid = WitUuid::from_wit(&id);

        let server = self.require_server()?;

        server
            .get_player_by_uuid(uuid)
            .map(|player| self.add(player))
            .transpose()
    }

    fn get_all_worlds(
        &mut self,
        _rep: Resource<Server>,
    ) -> wasmtime::Result<Vec<Resource<pumpkin::plugin::world::World>>> {
        let server = self.require_server()?;

        Ok(server
            .worlds
            .load()
            .iter()
            .map(|world| {
                self.add(world.clone())
                    .expect("failed to add world resource")
            })
            .collect())
    }

    fn get_world_by_name(
        &mut self,
        _rep: Resource<Server>,
        name: String,
    ) -> wasmtime::Result<Option<Resource<pumpkin::plugin::world::World>>> {
        let server = self.require_server()?;

        Ok(server
            .get_world_by_name(&name)
            .map(|world| self.add(world).expect("failed to add world resource")))
    }

    fn get_players_in_world(
        &mut self,
        _rep: Resource<Server>,
        world: Resource<pumpkin::plugin::world::World>,
    ) -> wasmtime::Result<Vec<Resource<pumpkin::plugin::player::Player>>> {
        let world_res = self.take(world)?;
        let players = world_res.players.load();
        let mut player_resources = Vec::with_capacity(players.len());
        for p in players.iter() {
            let res = self.add(p.clone())?;
            player_resources.push(res);
        }
        Ok(player_resources)
    }

    fn get_player_count_in_world(
        &mut self,
        _rep: Resource<Server>,
        world: Resource<pumpkin::plugin::world::World>,
    ) -> wasmtime::Result<u32> {
        let world_res = self.take(world)?;
        Ok(world_res.players.load().len() as u32)
    }

    fn delete_message_by_signature(
        &mut self,
        _rep: Resource<Server>,
        signature: Vec<u8>,
    ) -> wasmtime::Result<()> {
        let server = self.require_server()?;
        let packet = pumpkin_protocol::java::client::play::CDeleteChat::from_signature(&signature);
        server.broadcast_packet_all(&packet);
        Ok(())
    }

    fn delete_message_by_id(
        &mut self,
        _rep: Resource<Server>,
        signature_id: i32,
    ) -> wasmtime::Result<()> {
        let server = self.require_server()?;
        let packet = pumpkin_protocol::java::client::play::CDeleteChat::from_cache_id(signature_id);
        server.broadcast_packet_all(&packet);
        Ok(())
    }

    fn broadcast_tab_list_header_footer(
        &mut self,
        _rep: Resource<Server>,
        header: Resource<pumpkin::plugin::text::TextComponent>,
        footer: Resource<pumpkin::plugin::text::TextComponent>,
    ) -> wasmtime::Result<()> {
        let header = self.take(header)?;
        let footer = self.take(footer)?;
        let server = self.require_server()?;
        server.broadcast_tab_list_header_footer(&header, &footer);
        Ok(())
    }

    fn get_default_gamemode(
        &mut self,
        _rep: Resource<Server>,
    ) -> wasmtime::Result<pumpkin::plugin::common::GameMode> {
        let server = self.require_server()?;
        let gm = server.defaultgamemode.lock_ignore_poison().gamemode;
        Ok(super::events::to_wasm_game_mode(gm))
    }

    fn get_advancement(
        &mut self,
        _rep: Resource<Server>,
        id: String,
    ) -> wasmtime::Result<Option<pumpkin::plugin::advancement::AdvancementInfo>> {
        let Some(advancement) = crate::advancement::find_advancement(&id) else {
            return Ok(None);
        };
        crate::advancement::to_wasm_advancement_info(self, advancement).map(Some)
    }

    fn register_custom_biome(
        &mut self,
        _rep: Resource<Server>,
        config: pumpkin::plugin::server::CustomBiomeConfig,
    ) -> wasmtime::Result<Result<u8, String>> {
        let server = self.require_server()?;
        let id = config.id.trim().to_string();
        if id.len() > i16::MAX as usize {
            return Ok(Err(
                "custom biome ID is too long to send to clients".to_string()
            ));
        }
        let Some((namespace, _)) = id.split_once(':').filter(|(namespace, path)| {
            !namespace.is_empty()
                && !path.is_empty()
                && pumpkin_util::identifier::Identifier::is_valid_namespace(namespace)
                && pumpkin_util::identifier::Identifier::is_valid_path(path)
        }) else {
            return Ok(Err(
                "custom biome ID must be a valid namespaced ID (e.g. \"myplugin:crimson_highlands\")"
                    .to_string(),
            ));
        };
        if namespace == "minecraft" {
            return Ok(Err(
                "custom biome ID cannot use the \"minecraft\" namespace".to_string(),
            ));
        }

        let fmt_hex = |rgb: u32| format!("#{:06x}", rgb & 0x00FF_FFFF);

        let mut effects = pumpkin_nbt::compound::NbtCompound::new();
        effects.put_string("water_color", fmt_hex(config.water_color));
        if let Some(grass) = config.grass_color {
            effects.put_string("grass_color", fmt_hex(grass));
        }
        if let Some(foliage) = config.foliage_color {
            effects.put_string("foliage_color", fmt_hex(foliage));
        }

        let mut attributes = pumpkin_nbt::compound::NbtCompound::new();
        attributes.put_string("minecraft:visual/sky_color", fmt_hex(config.sky_color));
        if let Some(fog) = config.fog_color {
            attributes.put_string("minecraft:visual/fog_color", fmt_hex(fog));
        }
        if let Some(water_fog) = config.water_fog_color {
            attributes.put_string("minecraft:visual/water_fog_color", fmt_hex(water_fog));
        }

        let mut root = pumpkin_nbt::compound::NbtCompound::new();
        root.put_double("temperature", f64::from(config.temperature));
        root.put_double("downfall", f64::from(config.downfall));
        root.put_bool("has_precipitation", config.has_precipitation);
        root.put_compound("effects", effects);
        root.put_compound("attributes", attributes);
        root.put_list("carvers", Vec::new());
        root.put_list("features", Vec::new());

        let nbt_bytes = pumpkin_nbt::Nbt::from(root)
            .write_unnamed()
            .to_vec()
            .into_boxed_slice();

        // Chunks store biomes as `u8`, so the registry cannot grow past 256 entries.
        let raw_id = server.datapack_manager.register_dynamic_registry_entry(
            "minecraft:worldgen/biome",
            id,
            nbt_bytes,
            u32::from(u8::MAX),
        );
        let raw_id = match raw_id {
            Ok(raw_id) => u8::try_from(raw_id).ok(),
            // Clients only receive registries once, during configuration.
            Err(RegisterEntryError::SentToClient) => {
                return Ok(Err(
                    "custom biomes must be registered before any player joins".to_string(),
                ));
            }
            Err(RegisterEntryError::RawIdLimit) => None,
        };
        let Some(raw_id) = raw_id else {
            return Ok(Err("biome registry is full (256 biomes)".to_string()));
        };
        Ok(Ok(raw_id))
    }

    fn get_biome_raw_id(
        &mut self,
        _rep: Resource<Server>,
        id: String,
    ) -> wasmtime::Result<Option<u8>> {
        let server = self.require_server()?;
        Ok(server
            .datapack_manager
            .get_dynamic_registry_raw_id("minecraft:worldgen/biome", id.trim())
            .and_then(|raw| u8::try_from(raw).ok()))
    }

    fn set_server_links(
        &mut self,
        _rep: Resource<Server>,
        links: Vec<pumpkin::plugin::player::ServerLink>,
    ) -> wasmtime::Result<()> {
        let server = self.require_server().cloned()?;
        let mut converted = Vec::new();
        for link in links {
            converted.push(super::player::from_wit_server_link(self, link)?);
        }
        let protocol_links: Vec<pumpkin_protocol::Link<'_>> = converted
            .iter()
            .map(|(label, url)| pumpkin_protocol::Link::new(label.clone(), url))
            .collect();
        server.broadcast_server_links(&protocol_links);
        Ok(())
    }

    fn set_default_gamemode(
        &mut self,
        _rep: Resource<Server>,
        mode: pumpkin::plugin::common::GameMode,
    ) -> wasmtime::Result<()> {
        let server = self.require_server()?;
        server.defaultgamemode.lock_ignore_poison().gamemode =
            super::events::from_wasm_game_mode(mode);
        Ok(())
    }

    fn drop(&mut self, rep: Resource<Server>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin::plugin::server::HostServerWithStore<PluginHostState> for HasSelf<PluginHostState> {
    async fn set_difficulty(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        difficulty: Difficulty,
    ) -> wasmtime::Result<()> {
        let server = accessor.server()?;
        let internal_diff = match difficulty {
            Difficulty::Peaceful => pumpkin_util::Difficulty::Peaceful,
            Difficulty::Easy => pumpkin_util::Difficulty::Easy,
            Difficulty::Normal => pumpkin_util::Difficulty::Normal,
            Difficulty::Hard => pumpkin_util::Difficulty::Hard,
        };
        run_blocking(accessor, move || {
            server.set_difficulty(internal_diff, true);
        })
        .await
    }

    async fn create_world(
        accessor: &Accessor<PluginHostState, Self>,
        rep: Resource<Server>,
        name: String,
        dimension: Dimension,
    ) -> wasmtime::Result<Resource<pumpkin::plugin::world::World>> {
        Self::create_world_with_seed(accessor, rep, name, dimension, None).await
    }

    async fn create_world_with_seed(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        name: String,
        dimension: Dimension,
        seed: Option<i64>,
    ) -> wasmtime::Result<Resource<pumpkin::plugin::world::World>> {
        let server = accessor.server()?;

        let internal_dim = to_internal_dimension(dimension);
        let world = run_blocking(accessor, move || {
            server.try_create_world_with_seed(name, internal_dim, seed)
        })
        .await?
        .map_err(wasmtime::Error::msg)?;

        accessor
            .add_res(world)
            .map_err(|_| wasmtime::Error::msg("failed to add world resource"))
    }

    async fn create_world_with_worker(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        name: String,
        dimension: Dimension,
        seed: Option<i64>,
        wasm_bytes: Vec<u8>,
        config: Vec<u8>,
        phases: pumpkin::plugin::world::GeneratorPhases,
    ) -> wasmtime::Result<Result<Resource<pumpkin::plugin::world::World>, String>> {
        let server = accessor.server()?;
        let internal_dim = to_internal_dimension(dimension);
        let cache_dir = accessor.with(|mut host| host.get().cache_dir.clone());

        let world = run_blocking(accessor, move || {
            server.create_world_with_generator(name, internal_dim, seed, |generator| {
                crate::world::build_hybrid_generator(
                    &wasm_bytes,
                    config,
                    cache_dir.as_deref(),
                    phases,
                    generator,
                )
            })
        })
        .await?;

        match world {
            Ok(world) => Ok(Ok(accessor
                .add_res(world)
                .map_err(|_| wasmtime::Error::msg("failed to add world resource"))?)),
            Err(err) => Ok(Err(err)),
        }
    }

    async fn unload_world(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        name: String,
    ) -> wasmtime::Result<Result<(), String>> {
        let server = accessor.server()?;

        in_active_context(accessor, server.unload_world(&name)).await
    }

    async fn broadcast_message(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        message: Resource<pumpkin::plugin::text::TextComponent>,
        sender: Resource<pumpkin::plugin::text::TextComponent>,
    ) -> wasmtime::Result<()> {
        let (server, message, sender) = accessor.with(|mut host| -> wasmtime::Result<_> {
            let state = host.get();
            let server = state.require_server()?.clone();
            let message = state.take(message)?;
            let sender = state.take(sender)?;
            Ok((server, message, sender))
        })?;
        run_blocking(accessor, move || {
            server.broadcast_message(&message, &sender, 0, None);
        })
        .await
    }

    async fn execute_command(
        accessor: &Accessor<PluginHostState, Self>,
        _rep: Resource<Server>,
        command: String,
        sender: WasmCommandSender,
    ) -> wasmtime::Result<()> {
        let (server, native_sender) = accessor.with(|mut host| -> wasmtime::Result<_> {
            let state = host.get();
            let server = state.require_server().cloned()?;
            let native_sender = match sender {
                WasmCommandSender::Console => CommandSender::Console,
                WasmCommandSender::Player(player_res) => {
                    let player = state.take(player_res)?;
                    CommandSender::Player(player)
                }
            };
            Ok((server, native_sender))
        })?;

        run_blocking(accessor, move || {
            let dispatcher = server.command_dispatcher.load();
            dispatcher.handle_command(&native_sender.into_source(&server), &command);
        })
        .await
    }
}

const fn to_internal_dimension(dimension: Dimension) -> pumpkin_data::dimension::Dimension {
    match dimension {
        Dimension::Overworld => pumpkin_data::dimension::Dimension::OVERWORLD,
        Dimension::Nether => pumpkin_data::dimension::Dimension::THE_NETHER,
        Dimension::End => pumpkin_data::dimension::Dimension::THE_END,
    }
}
