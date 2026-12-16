/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** draft.rs
 */

use super::abilities::{AbilityBonuses, AbilityMethod, AbilityScores};
use crate::ability::Ability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum EquipmentChoice {
    Package(String),
    Gold,
}

/// The level 1 choices offered by a species' traits (see
/// [`super::data::SpeciesTraitChoices`] for which ones a given species
/// actually offers). Every field is a pick of exactly 1, except when the
/// matching trait is absent: then it is read as 0 chosen and ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpeciesChoices {
    pub draconic_ancestry: Vec<String>,
    pub lineage: Vec<String>,
    pub lineage_ability: Vec<String>,
    pub giant_ancestry: Vec<String>,
    pub fiendish_legacy: Vec<String>,
    pub fiendish_legacy_ability: Vec<String>,
    pub keen_senses: Vec<String>,
    pub skillful: Vec<String>,
    pub versatile: Vec<String>,
    pub size: Vec<String>,
}

/// Magic Initiate, granted by some backgrounds' Origin feat: 2 cantrips and
/// 1 level 1 spell, both from the class the background's feat names.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MagicInitiateChoice {
    pub cantrips: Vec<String>,
    pub spell: Vec<String>,
}

/// The level 1 choices offered by a class's own features (see
/// [`super::data::ClassDef`] for which ones a given class actually offers).
/// `grimoire` only applies to the Wizard.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClassChoices {
    pub weapon_mastery: Vec<String>,
    pub fighting_style: Vec<String>,
    pub expertise: Vec<String>,
    pub divine_order: Vec<String>,
    pub primal_order: Vec<String>,
    pub eldritch_invocation: Vec<String>,
    pub grimoire: Vec<String>,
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
    pub species_choices: SpeciesChoices,
    /// The background's own equipment option A or B (independent from the
    /// class's `equipment`). `None`: not chosen yet.
    #[serde(default)]
    pub background_equipment: Option<EquipmentChoice>,
    #[serde(default)]
    pub magic_initiate: MagicInitiateChoice,
    #[serde(default)]
    pub class_choices: ClassChoices,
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
    pub species_choices: SpeciesChoices,
    pub class_choices: ClassChoices,
}
