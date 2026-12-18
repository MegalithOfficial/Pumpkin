use super::{AccessorExt, run_blocking};
use crate::RequireServer;

use wasmtime::component::{Accessor, HasSelf, Resource};

use pumpkin::plugin::server::CommandSender as WasmCommandSender;
use pumpkin_core::command::CommandSender;

use crate::pumpkin::{
    self,
    plugin::server::{Dimension, Server},
};
use crate::state::PluginHostState;

impl pumpkin::plugin::server::Host for PluginHostState {}

impl pumpkin::plugin::server::HostServer for PluginHostState {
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

    fn drop(&mut self, rep: Resource<Server>) -> wasmtime::Result<()> {
        self.drop(rep)
    }
}

impl pumpkin::plugin::server::HostServerWithStore<PluginHostState> for HasSelf<PluginHostState> {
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
        let internal_dim = dimension.into();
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

impl From<Dimension> for pumpkin_data::dimension::Dimension {
    fn from(dimension: Dimension) -> Self {
        match dimension {
            Dimension::Overworld => Self::OVERWORLD,
            Dimension::Nether => Self::THE_NETHER,
            Dimension::End => Self::THE_END,
        }
    }
}
