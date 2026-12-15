/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** output.rs
 */

use crate::ability::Ability;
use serde::{Deserialize, Serialize};

/// One term of a computed value, for the "how is it computed" view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub source: String,
    pub value: i32,
}

/// A computed value and the terms it is made of (`total` = sum of `parts`,
/// except where a minimum applies, such as 1 hit point).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Breakdown {
    pub total: i32,
    pub parts: Vec<Part>,
}

impl Breakdown {
    pub(crate) fn add(&mut self, source: impl Into<String>, value: i32) {
        self.total += value;
        self.parts.push(Part {
            source: source.into(),
            value,
        });
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityStats {
    pub ability: Ability,
    pub score: u8,
    pub modifier: i32,
    pub saving_throw: Breakdown,
    pub saving_throw_proficient: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellcastingStats {
    pub ability: Ability,
    /// 8 + proficiency bonus + ability modifier.
    pub save_dc: i32,
    /// Proficiency bonus + ability modifier.
    pub attack_bonus: i32,
    /// Slots of spell level 1 to 9.
    pub slots: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Carrying {
    /// Items and coins, in pounds.
    pub weight_lb: f64,
    /// Strength × 15 (× size factor).
    pub capacity_lb: f64,
    /// Strength × 30 (× size factor): drag, lift or push.
    pub push_drag_lift_lb: f64,
    pub over_capacity: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DerivedStats {
    pub level: u8,
    pub proficiency_bonus: i32,
    pub abilities: Vec<AbilityStats>,
    pub armor_class: Breakdown,
    pub hit_point_maximum: Breakdown,
    pub initiative: Breakdown,
    pub spellcasting: Option<SpellcastingStats>,
    pub carrying: Carrying,
    /// Heavy armor without the required Strength: speed reduced by 10 ft.
    pub speed_penalty_ft: i32,
    /// Worn armor imposes Disadvantage on Dexterity (Stealth) checks.
    pub stealth_disadvantage: bool,
    /// Rules consequences the player should know about (not errors).
    pub warnings: Vec<String>,
}

impl DerivedStats {
    pub fn ability(&self, ability: Ability) -> &AbilityStats {
        self.abilities
            .iter()
            .find(|a| a.ability == ability)
            .expect("every ability is computed")
    }

    pub fn modifier(&self, ability: Ability) -> i32 {
        self.ability(ability).modifier
    }

    pub fn saving_throw(&self, ability: Ability) -> i32 {
        self.ability(ability).saving_throw.total
    }
}

/// Invalid input: the stats cannot be computed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsError {
    pub field: String,
    pub message: String,
}

impl std::fmt::Display for StatsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}
