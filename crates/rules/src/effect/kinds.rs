/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** kinds.rs
 */

use super::duration::{Duration, TurnTiming};
use super::formula::Formula;
use crate::ability::Ability;
use serde::{Deserialize, Serialize};

pub const CONDITIONS: [&str; 15] = [
    "blinded",
    "charmed",
    "deafened",
    "exhaustion",
    "frightened",
    "grappled",
    "incapacitated",
    "invisible",
    "paralyzed",
    "petrified",
    "poisoned",
    "prone",
    "restrained",
    "stunned",
    "unconscious",
];

pub const MAX_EXHAUSTION_LEVEL: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageType {
    Acid,
    Bludgeoning,
    Cold,
    Fire,
    Force,
    Lightning,
    Necrotic,
    Piercing,
    Poison,
    Psychic,
    Radiant,
    Slashing,
    Thunder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModifierTarget {
    AttackRolls,
    DamageRolls,
    SavingThrows,
    AbilityChecks,
    ArmorClass,
    Speed,
}

impl ModifierTarget {
    pub fn is_d20_test(&self) -> bool {
        matches!(
            self,
            ModifierTarget::AttackRolls
                | ModifierTarget::SavingThrows
                | ModifierTarget::AbilityChecks
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ModifierValue {
    Bonus {
        formula: Formula,
    },
    Advantage,
    Disadvantage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    OnApply,
    StartOfTurn,
    EndOfTurn,
    Manual,
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
*    Damage {
        formula: Formula,
        damage_type: DamageType,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_slot_level: Option<Formula>,
        #[serde(default, skip_serializing_if = "is_false")]
        cantrip_scaling: bool,
    },
    HalfDamage,
    Healing {
        formula: Formula,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_slot_level: Option<Formula>,
    },
    TemporaryHitPoints {
        formula: Formula,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        per_slot_level: Option<Formula>,
    },
    Condition {
        condition: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        level: Option<u8>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repeat_save: Option<TurnTiming>,
    },
    Modifier {
        applies_to: ModifierTarget,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ability: Option<Ability>,
        value: ModifierValue,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
    },
    Custom {
        name: String,
        #[serde(default)]
        description: String,
        trigger: Trigger,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        duration: Option<Duration>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        effects: Vec<Effect>,
    },
}

impl Effect {
    pub fn type_name(&self) -> &'static str {
        match self {
            Effect::Damage { .. } => "damage",
            Effect::HalfDamage => "half_damage",
            Effect::Healing { .. } => "healing",
            Effect::TemporaryHitPoints { .. } => "temporary_hit_points",
            Effect::Condition { .. } => "condition",
            Effect::Modifier { .. } => "modifier",
            Effect::Custom { .. } => "custom",
        }
    }
}
