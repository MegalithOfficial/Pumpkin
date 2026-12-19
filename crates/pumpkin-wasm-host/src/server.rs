use wasmtime::component::Resource;

use crate::pumpkin::{
    self,
    plugin::server::{Dimension, Server},
};
use crate::state::PluginHostState;

impl pumpkin::plugin::server::Host for PluginHostState {}

impl pumpkin::plugin::server::HostServer for PluginHostState {
    fn drop(&mut self, rep: Resource<Server>) -> wasmtime::Result<()> {
        self.drop(rep)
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
