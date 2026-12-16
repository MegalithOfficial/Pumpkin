use pumpkin_macros::api;
use pumpkin_util::PermissionLvl;

pub const API_SINCE: &str = "0.1.0";

/// A player's permission level, from normal player to server owner.
#[api]
#[derive(Clone, Copy)]
pub enum PermissionLevel {
    /// Normal player.
    Zero,
    /// Moderator.
    One,
    /// Game master.
    Two,
    /// Administrator.
    Three,
    /// Owner.
    Four,
}

impl From<PermissionLvl> for PermissionLevel {
    fn from(level: PermissionLvl) -> Self {
        match level {
            PermissionLvl::Zero => Self::Zero,
            PermissionLvl::One => Self::One,
            PermissionLvl::Two => Self::Two,
            PermissionLvl::Three => Self::Three,
            PermissionLvl::Four => Self::Four,
        }
    }
}
impl From<PermissionLevel> for PermissionLvl {
    fn from(level: PermissionLevel) -> Self {
        match level {
            PermissionLevel::Zero => Self::Zero,
            PermissionLevel::One => Self::One,
            PermissionLevel::Two => Self::Two,
            PermissionLevel::Three => Self::Three,
            PermissionLevel::Four => Self::Four,
        }
    }
}

/// Describes the default behavior for permissions.
#[api]
pub enum PermissionDefault {
    /// Permission is not granted by default.
    Deny,
    /// Permission is granted by default.
    Allow,
    /// Permission is granted by default to operators at this level or higher.
    Op(PermissionLevel),
}

/// A child permission entry.
#[api]
pub struct PermissionChild {
    pub node: String,
    pub value: bool,
}

/// Defines a permission node in the system.
#[api]
pub struct Permission {
    /// The full node name, for example minecraft:command.gamemode.
    pub node: String,
    /// Description of what this permission does.
    pub description: String,
    /// The default value of this permission.
    pub default: PermissionDefault,
    /// Children nodes that are affected by this permission.
    pub children: Vec<PermissionChild>,
}
