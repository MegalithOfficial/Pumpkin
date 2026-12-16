use crate::pumpkin::plugin::uuid::{Host, Uuid};
use crate::state::PluginHostState;

include!(concat!(env!("OUT_DIR"), "/uuid.rs"));

pub trait UuidExt {
    fn from_wit(uuid: &Uuid) -> uuid::Uuid;
    fn to_wit(uuid: &uuid::Uuid) -> Uuid;
}

impl UuidExt for Uuid {
    fn from_wit(uuid: &Uuid) -> uuid::Uuid {
        uuid::Uuid::from_u64_pair(uuid.high, uuid.low)
    }

    fn to_wit(uuid: &uuid::Uuid) -> Uuid {
        let (high, low) = uuid.as_u64_pair();
        Self { high, low }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_calls_preserve_wire_order_and_reject_malformed_input() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let text = "00112233-4455-6677-8899-aabbccddeeff";
        let Some(id) = Host::parse(&mut state, text.to_owned())? else {
            wasmtime::bail!("valid UUID rejected")
        };
        assert_eq!(
            (id.high, id.low),
            (0x0011_2233_4455_6677, 0x8899_aabb_ccdd_eeff)
        );
        assert_eq!(Host::to_string(&mut state, id)?, text);
        assert!(Host::parse(&mut state, "invalid".to_owned())?.is_none());
        Ok(())
    }
}
