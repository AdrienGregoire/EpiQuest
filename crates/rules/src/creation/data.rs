/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** data.rs
 */

use crate::ability::Ability;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesDef {
    pub id: String,
    pub name: String,
    pub speed: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellcastingDef {
    pub ability: Ability,
    pub cantrips_known: usize,
    pub spells_known: usize,
    pub cantrip_list: Vec<String>,
    pub spell_list: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassDef {
    pub id: String,
    pub name: String,
    pub hit_die: u8,
    pub saving_throws: Vec<Ability>,
    pub skill_choices: Vec<String>,
    pub skill_count: usize,
    pub equipment_packages: Vec<(String, Vec<String>)>,
    pub starting_gold: u32,
    pub spellcasting: Option<SpellcastingDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundDef {
    pub id: String,
    pub name: String,
    pub skills: Vec<String>,
    pub ability_options: Vec<Ability>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesData {
    pub species: Vec<SpeciesDef>,
    pub classes: Vec<ClassDef>,
    pub backgrounds: Vec<BackgroundDef>,
}

impl RulesData {
    pub fn species(&self, id: &str) -> Option<&SpeciesDef> {
        self.species.iter().find(|s| s.id == id)
    }

    pub fn class(&self, id: &str) -> Option<&ClassDef> {
        self.classes.iter().find(|c| c.id == id)
    }

    pub fn background(&self, id: &str) -> Option<&BackgroundDef> {
        self.backgrounds.iter().find(|b| b.id == id)
    }
}
