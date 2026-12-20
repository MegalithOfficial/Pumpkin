use crate::{HostContext, HostResult};
use pumpkin_macros::api;
use pumpkin_protocol::java::client::play::CDeleteChat;

pub const API_SINCE: &str = "0.3.0";

#[api(resource = "text")]
pub type TextComponent = pumpkin_util::text::TextComponent;

/// Broadcasts a formatted message to all players. The sender is its display name.
/// The caller can reuse both text components after the call.
#[api(blocking)]
pub fn broadcast(
    ctx: &HostContext<'_>,
    message: &TextComponent,
    sender: &TextComponent,
) -> HostResult<()> {
    ctx.require_server()?
        .broadcast_message(message, sender, 0, None);
    Ok(())
}

/// Replaces the player list header and footer for everyone currently connected.
#[api]
pub fn set_tab_list(
    ctx: &HostContext<'_>,
    header: &TextComponent,
    footer: &TextComponent,
) -> HostResult<()> {
    ctx.require_server()?
        .broadcast_tab_list_header_footer(header, footer);
    Ok(())
}

/// Asks all clients to delete a signed chat message. Supply the full 256-byte
/// signature. Cache indices are local to a single connection.
#[api]
pub fn delete(ctx: &HostContext<'_>, signature: &[u8]) -> HostResult<Result<(), String>> {
    let server = ctx.require_server()?;
    let packet = match signed_deletion(signature) {
        Ok(packet) => packet,
        Err(error) => return Ok(Err(error)),
    };
    server.broadcast_packet_all(&packet);
    Ok(Ok(()))
}

pub(crate) fn signed_deletion(signature: &[u8]) -> Result<CDeleteChat<'_>, String> {
    const SIGNATURE_BYTES: usize = 256;
    if signature.len() != SIGNATURE_BYTES {
        return Err(format!(
            "Expected a {SIGNATURE_BYTES}-byte message signature"
        ));
    }
    Ok(CDeleteChat::from_signature(signature))
}
