/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** data.rs
 */


use crate::ability::Ability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelDef {
    pub level: u8,
    pub features: Vec<String>,
    pub ability_score_improvement: bool,
    pub cantrips: usize,
    pub prepared_spells: usize,
    pub max_spell_level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubclassDef {
    pub id: String,
    pub name: String,
    pub features: Vec<(u8, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellEntry {
    pub id: String,
    pub level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassProgression {
    pub class_id: String,
    pub hit_die: u8,
    pub subclass_level: u8,
    pub levels: Vec<LevelDef>,
    pub subclasses: Vec<SubclassDef>,
    pub spells: Vec<SpellEntry>,
}

impl ClassProgression {
    pub fn level(&self, level: u8) -> Option<&LevelDef> {
        self.levels.iter().find(|l| l.level == level)
    }

    pub fn max_level(&self) -> u8 {
        self.levels.iter().map(|l| l.level).max().unwrap_or(1)
    }

    pub fn subclass(&self, id: &str) -> Option<&SubclassDef> {
        self.subclasses.iter().find(|s| s.id == id)
    }

    pub fn features_up_to(&self, level: u8) -> impl Iterator<Item = &str> {
        self.levels
            .iter()
            .filter(move |l| l.level <= level)
            .flat_map(|l| l.features.iter().map(String::as_str))
    }

    pub fn spell_level(&self, id: &str) -> Option<u8> {
        self.spells.iter().find(|s| s.id == id).map(|s| s.level)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub min_level: u8,
    pub prerequisite_abilities: Vec<Ability>,
    pub min_score: u8,
    pub prerequisite_feature: Option<String>,
    pub ability_options: Vec<Ability>,
    pub repeatable: bool,
}

pub const ABILITY_SCORE_IMPROVEMENT: &str = "ability-score-improvement";
