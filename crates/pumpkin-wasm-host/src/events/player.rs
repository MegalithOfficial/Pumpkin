use pumpkin_core::plugin::player::player_animation::PlayerAnimationType;

pub(super) fn animation_type(name: &str) -> PlayerAnimationType {
    match name {
        "ArmSwingOff" => PlayerAnimationType::ArmSwingOff,
        "LeaveBed" => PlayerAnimationType::LeaveBed,
        _ => PlayerAnimationType::ArmSwingMain,
    }
}
