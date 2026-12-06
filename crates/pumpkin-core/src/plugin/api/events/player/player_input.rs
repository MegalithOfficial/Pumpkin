use super::PlayerEvent;
use crate::entity::player::Player;
use pumpkin_macros::{Event, cancellable};
use pumpkin_protocol::java::server::play::SPlayerInput;
use std::sync::Arc;

/// Typed movement/action inputs sent by a player client.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "matches vanilla 7-flag SPlayerInput bitmask"
)]
pub struct PlayerInput {
    pub forward: bool,
    pub backward: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
}

impl PlayerInput {
    #[must_use]
    pub const fn from_bitmask(mask: i8) -> Self {
        Self {
            forward: (mask & SPlayerInput::FORWARD) != 0,
            backward: (mask & SPlayerInput::BACKWARD) != 0,
            left: (mask & SPlayerInput::LEFT) != 0,
            right: (mask & SPlayerInput::RIGHT) != 0,
            jump: (mask & SPlayerInput::JUMP) != 0,
            sneak: (mask & SPlayerInput::SNEAK) != 0,
            sprint: (mask & SPlayerInput::SPRINT) != 0,
        }
    }

    #[must_use]
    pub const fn to_bitmask(self) -> i8 {
        let mut mask = 0i8;
        if self.forward {
            mask |= SPlayerInput::FORWARD;
        }
        if self.backward {
            mask |= SPlayerInput::BACKWARD;
        }
        if self.left {
            mask |= SPlayerInput::LEFT;
        }
        if self.right {
            mask |= SPlayerInput::RIGHT;
        }
        if self.jump {
            mask |= SPlayerInput::JUMP;
        }
        if self.sneak {
            mask |= SPlayerInput::SNEAK;
        }
        if self.sprint {
            mask |= SPlayerInput::SPRINT;
        }
        mask
    }
}

/// An event that occurs when player inputs are received.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerInputEvent {
    /// The player.
    pub player: Arc<Player>,
    /// Typed movement and action inputs.
    pub input: PlayerInput,
}

impl PlayerInputEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, input: PlayerInput) -> Self {
        Self {
            player,
            input,
            cancelled: false,
        }
    }

    #[must_use]
    pub const fn from_bitmask(player: Arc<Player>, mask: i8) -> Self {
        Self::new(player, PlayerInput::from_bitmask(mask))
    }
}

impl PlayerEvent for PlayerInputEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}

#[cfg(test)]
mod tests {
    use super::PlayerInput;
    use pumpkin_protocol::java::server::play::SPlayerInput;

    #[test]
    fn bitmask_roundtrip_matches_vanilla_flags() {
        let all_flags = SPlayerInput::FORWARD
            | SPlayerInput::BACKWARD
            | SPlayerInput::LEFT
            | SPlayerInput::RIGHT
            | SPlayerInput::JUMP
            | SPlayerInput::SNEAK
            | SPlayerInput::SPRINT;
        for mask in 0..=all_flags {
            let parsed = PlayerInput::from_bitmask(mask);
            assert_eq!(parsed.to_bitmask(), mask);
        }
        let sample = PlayerInput::from_bitmask(SPlayerInput::FORWARD | SPlayerInput::JUMP);
        assert!(sample.forward && sample.jump);
        assert!(
            !sample.backward && !sample.left && !sample.right && !sample.sneak && !sample.sprint
        );
    }
}
