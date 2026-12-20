#[cfg(test)]
mod tests {
    use crate::events::{PluginHostState, ToFromWasmEvent};
    use crate::pumpkin::plugin::common::DyeColor as WitDyeColor;
    use pumpkin_core::plugin::entity::entity_dye::EntityDyeEvent;
    use pumpkin_data::dye_color::DyeColor;

    #[test]
    fn dye_color_round_trips_through_the_event() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let mut event = EntityDyeEvent::new(4, DyeColor::LightBlue, None);
        let mut returned = event.to_wasm_event(&mut state)?;
        assert_eq!(returned.color, WitDyeColor::LightBlue);
        returned.color = WitDyeColor::Red;
        returned.cancelled = true;
        event.apply_wasm_event(returned, &mut state)?;
        assert_eq!(event.color, DyeColor::Red);
        assert!(event.cancelled);
        Ok(())
    }
}
