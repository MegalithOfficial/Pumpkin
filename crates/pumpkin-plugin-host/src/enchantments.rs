use crate::{HostContext, HostResult};
use pumpkin_core::server::enchantment::CustomEnchantmentEntry;
use pumpkin_data::enchantment::Enchantment;
use pumpkin_macros::api;
use pumpkin_util::text::TextComponent;

// Registry cases are generated from the vanilla data by pumpkin-codegen.
#[api(mapped)]
pub type CustomEnchantment = CustomEnchantmentEntry;

/// Registers a new custom enchantment with the server.
#[api]
pub async fn register_enchantment(
    ctx: &HostContext<'_>,
    enchantment: CustomEnchantment,
) -> HostResult<Result<(), String>> {
    Ok(ctx
        .require_server()?
        .enchantment_manager
        .register(enchantment)
        .await)
}

/// Gets an enchantment definition by its ID.
#[api]
pub async fn get_enchantment(
    ctx: &HostContext<'_>,
    id: String,
) -> HostResult<Option<CustomEnchantment>> {
    let server = ctx.require_server()?;
    if let Some(entry) = server.enchantment_manager.get(&id).await {
        return Ok(Some(entry));
    }
    if let Some(vanilla) = find_vanilla_enchantment(&id) {
        #[expect(deprecated, reason = "The translation key comes from registry data")]
        let description = TextComponent::translate(vanilla.description, []);
        return Ok(Some(CustomEnchantment {
            id: vanilla.name.to_string(),
            description,
            max_level: vanilla.max_level.max(1) as u32,
            anvil_cost: vanilla.anvil_cost,
            supported_items: vanilla
                .supported_items
                .0
                .first()
                .copied()
                .unwrap_or("")
                .to_string(),
            weight: vanilla.weight.max(1) as u32,
            slots: vanilla.slots.to_vec(),
            exclusive_set: vanilla.exclusive_set.map_or_else(Vec::new, |tag| {
                tag.0.iter().map(|s| (*s).to_string()).collect()
            }),
        }));
    }

    Ok(None)
}

/// Checks if an enchantment ID is registered.
#[api]
pub async fn has_enchantment(ctx: &HostContext<'_>, id: String) -> HostResult<bool> {
    let server = ctx.require_server()?;
    if server.enchantment_manager.has(&id).await {
        return Ok(true);
    }
    Ok(find_vanilla_enchantment(&id).is_some())
}

/// Returns custom and vanilla enchantment IDs.
#[api]
pub async fn get_all_enchantment_ids(ctx: &HostContext<'_>) -> HostResult<Vec<String>> {
    let server = ctx.require_server()?;
    let mut ids = server.enchantment_manager.get_all_ids().await;
    for enc in Enchantment::ALL {
        ids.push(enc.name.to_string());
    }
    Ok(ids)
}

#[must_use]
pub fn find_vanilla_enchantment(id: &str) -> Option<&'static Enchantment> {
    Enchantment::from_name(id).or_else(|| {
        id.strip_prefix("minecraft:")
            .and_then(Enchantment::from_name)
    })
}
