/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** draft.rs
 */

use super::abilities::{AbilityBonuses, AbilityMethod, AbilityScores};
use super::choices::LevelOneChoices;
use crate::ability::Ability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum EquipmentChoice {
    Package(String),
    Gold,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreationDraft {
    pub name: String,
    pub species_id: String,
    pub class_id: String,
    pub background_id: String,
    pub method: AbilityMethod,
    pub scores: AbilityScores,
    pub bonuses: AbilityBonuses,
    pub skills: Vec<String>,
    pub equipment: EquipmentChoice,
    #[serde(default)]
    pub cantrips: Vec<String>,
    #[serde(default)]
    pub spells: Vec<String>,
    #[serde(default)]
    pub choices: LevelOneChoices,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub species_id: String,
    pub class_id: String,
    pub background_id: String,
    pub level: u8,
    pub ability_scores: AbilityScores,
    pub saving_throws: Vec<Ability>,
    pub skills: Vec<String>,
    pub max_hp: i32,
    pub speed: u8,
    pub proficiency_bonus: u8,
    pub equipment: Vec<String>,
    pub gold: u32,
    pub cantrips: Vec<String>,
    pub spells: Vec<String>,
    #[serde(default)]
    pub subclass_id: Option<String>,
    #[serde(default)]
    pub feats: Vec<String>,
    #[serde(default)]
    pub hit_point_gains: Vec<u8>,
    #[serde(default)]
    pub choices: LevelOneChoices,
}
