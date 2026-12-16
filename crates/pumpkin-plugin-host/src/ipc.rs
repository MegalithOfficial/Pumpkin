use crate::{HostContext, HostResult};
use pumpkin_macros::api;

pub const API_SINCE: &str = "0.1.0";

/// Exact plugin name declared in its metadata. Matching is case sensitive.
#[api]
pub type PluginId = String;

/// Opaque request or reply bytes. The host forwards these without decoding them.
#[api]
pub type IpcMessage = Vec<u8>;

/// Sends bytes to the plugin named by `recipient` and waits for its reply.
///
/// The host supplies the sender's name. An outer error means the recipient
/// is unavailable or the caller tried to send to itself. An inner error
/// carries the recipient's rejection message. The two plugins agree on
/// how to encode the request and reply.
#[api]
pub async fn send(
    ctx: &HostContext<'_>,
    recipient: PluginId,
    message: IpcMessage,
) -> HostResult<Result<Result<IpcMessage, String>, ()>> {
    let server = ctx.require_server()?;
    let sender = ctx.name.ok_or("Plugin name not available")?;
    Ok(server
        .plugin_manager
        .send_message(sender, &recipient, &message)
        .await)
}
