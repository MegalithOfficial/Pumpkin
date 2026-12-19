use crate::host::worlds;
use crate::wit::pumpkin::plugin::game_rules::{GameRule, GameRuleValue};
use crate::wit::pumpkin::plugin::world::World;

impl World {
    /// Gets a boolean game rule value from this world. Returns `None` if the rule is an integer rule.
    pub fn get_game_rule_bool(&self, rule: GameRule) -> Option<bool> {
        match worlds::rule(self, rule) {
            GameRuleValue::Bool(v) => Some(v),
            GameRuleValue::Int(_) => None,
        }
    }

    /// Gets an integer game rule value from this world. Returns `None` if the rule is a boolean rule.
    pub fn get_game_rule_int(&self, rule: GameRule) -> Option<i32> {
        match worlds::rule(self, rule) {
            GameRuleValue::Int(v) => Some(v),
            GameRuleValue::Bool(_) => None,
        }
    }

    /// Sets a boolean game rule value and returns whether it was accepted.
    pub fn set_game_rule_bool(&self, rule: GameRule, value: bool) -> bool {
        worlds::set_rule(self, rule, GameRuleValue::Bool(value))
    }

    /// Sets an integer game rule value and returns whether it was accepted.
    pub fn set_game_rule_int(&self, rule: GameRule, value: i32) -> bool {
        worlds::set_rule(self, rule, GameRuleValue::Int(value))
    }
}
