/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** action.rs
 */

use super::duration::Duration;
use super::formula::Formula;
use super::kinds::Effect;
use super::targeting::{Range, Targeting};
use super::validate::{self, EffectError, ValidationError};
use crate::ability::Ability;
use serde::{Deserialize, Serialize};

pub const EFFECT_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Spell,
    Weapon,
    Feature,
    Item,
    Monster,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub kind: SourceKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_level: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activation {
    Action,
    BonusAction,
    Reaction,
    LegendaryAction,
    Free,
    Minute,
    Hour,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Cost {
    SpellSlot {
        level: u8,
    },
    Uses {
        resource: String,
        #[serde(default = "one")]
        amount: u32,
    },
    Recharge {
        min_roll: u8,
    },
    PerDay {
        uses: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttackKind {
    MeleeWeapon,
    RangedWeapon,
    MeleeSpell,
    RangedSpell,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Resolution {
    Automatic {
        effects: Vec<Effect>,
    },
    Attack {
        attack: AttackKind,
        bonus: Formula,
        #[serde(default)]
        on_hit: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        on_miss: Vec<Effect>,
    },
    SavingThrow {
        ability: Ability,
        dc: Formula,
        #[serde(default)]
        on_fail: Vec<Effect>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        on_success: Vec<Effect>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub format_version: u32,
    pub name: String,
    pub source: Source,
    pub activation: Activation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost: Vec<Cost>,
    pub range: Range,
    pub targeting: Targeting,
    pub resolution: Resolution,
    pub duration: Duration,
    #[serde(default)]
    pub concentration: bool,
    #[serde(default)]
    pub description: String,
}

impl Action {
    pub fn from_json(json: &str) -> Result<Action, EffectError> {
        let action: Action = serde_json::from_str(json)?;

        action.validate().map_err(EffectError::Invalid)?;
        Ok(action)
    }

    pub fn to_json_pretty(&self) -> String {
        serde_json::to_string_pretty(self).expect("an action is always serializable")
    }

    pub fn validate(&self) -> Result<(), Vec<ValidationError>> {
        validate::action(self)
    }

    pub fn effects(&self) -> impl Iterator<Item = &Effect> {
        let lists: [&[Effect]; 2] = match &self.resolution {
            Resolution::Automatic { effects } => [effects, &[]],
            Resolution::Attack {
                on_hit, on_miss, ..
            } => [on_hit, on_miss],
            Resolution::SavingThrow {
                on_fail,
                on_success,
                ..
            } => [on_fail, on_success],
        };

        lists.into_iter().flatten()
    }
}
