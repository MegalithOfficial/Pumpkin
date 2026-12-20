use crate::pumpkin::plugin::damage_types::DamageType as WitDamageType;

#[must_use]
pub const fn to_wit_damage_type(damage_type: &pumpkin_data::damage::DamageType) -> WitDamageType {
    // SAFETY: WIT enum is generated in the same order as the internal enum / id
    unsafe { std::mem::transmute(damage_type.id) }
}

#[must_use]
pub fn from_wit_damage_type(wit: WitDamageType) -> pumpkin_data::damage::DamageType {
    pumpkin_data::damage::DamageType::from_id(wit as u8)
        .unwrap_or(pumpkin_data::damage::DamageType::GENERIC)
}

impl From<pumpkin_data::damage::DamageType> for WitDamageType {
    fn from(value: pumpkin_data::damage::DamageType) -> Self {
        to_wit_damage_type(&value)
    }
}

impl From<WitDamageType> for pumpkin_data::damage::DamageType {
    fn from(value: WitDamageType) -> Self {
        from_wit_damage_type(value)
    }
}
