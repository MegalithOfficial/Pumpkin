use crate::pumpkin::plugin::advancement::{
    AdvancementDisplay as WitAdvancementDisplay, AdvancementInfo as WitAdvancementInfo,
};
use crate::state::PluginHostState;
use pumpkin_data::Advancement;

impl WitAdvancementInfo {
    pub(crate) fn from_host(
        state: &mut PluginHostState,
        advancement: &'static Advancement,
    ) -> wasmtime::Result<Self> {
        let display = if let Some(disp) = advancement.display {
            let title = state.add(disp.get_title())?;
            let description = match state.add(disp.get_description()) {
                Ok(description) => description,
                Err(error) => {
                    state.discard(title);
                    return Err(error);
                }
            };
            Some(WitAdvancementDisplay {
                title,
                description,
                frame: disp.frame_type.into(),
                show_toast: disp.show_toast,
                hidden: disp.hidden,
                announce_to_chat: disp.announce_to_chat,
                background: disp.background_texture.map(ToString::to_string),
                x: disp.x,
                y: disp.y,
            })
        } else {
            None
        };

        Ok(Self {
            id: advancement.id.to_string(),
            parent_id: advancement.parent.as_ref().map(ToString::to_string),
            criteria: advancement
                .criteria
                .iter()
                .map(ToString::to_string)
                .collect(),
            display,
        })
    }
}
