/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** choices.rs
 */

use crate::ability::Ability;
use crate::creation::Character;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case")]
pub enum HitPointGain {
    #[default]
    Average,
    Rolled {
        roll: u8,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AbilityImprovement {
    PlusTwo {
        ability: Ability,
    },
    PlusOneEach {
        first: Ability,
        second: Ability,
    },
    Feat {
        feat: String,
        #[serde(default)]
        ability: Option<Ability>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LevelUpChoices {
    #[serde(default)]
    pub hit_points: HitPointGain,
    #[serde(default)]
    pub subclass: Option<String>,
    #[serde(default)]
    pub ability_improvement: Option<AbilityImprovement>,
    #[serde(default)]
    pub cantrips: Option<Vec<String>>,
    #[serde(default)]
    pub spells: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelUpRequirements {
    pub from_level: u8,
    pub to_level: u8,
    pub hit_die: u8,
    pub average_hit_points: u8,
    pub features: Vec<String>,
    pub subclass_options: Vec<String>,
    pub ability_score_improvement: bool,
    pub feat_options: Vec<String>,
    pub spells: Option<SpellRequirements>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellRequirements {
    pub cantrips: usize,
    pub prepared_spells: usize,
    pub max_spell_level: u8,
    pub lists_required: bool,
    pub cantrip_options: Vec<String>,
    pub spell_options: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelUpOutcome {
    pub character: Character,
    pub hit_points_gained: i32,
    pub features: Vec<String>,
}
