/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** data.rs
 */

use crate::ability::Ability;
use crate::stats::{ArmorCategory, ArmorStats};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesTraitChoices {
    pub draconic_ancestry: Option<Vec<String>>,
    pub lineage: Option<Vec<String>>,
    pub lineage_has_ability: bool,
    pub giant_ancestry: Option<Vec<String>>,
    pub fiendish_legacy: Option<Vec<String>>,
    pub keen_senses: Option<Vec<String>>,
    pub skillful: bool,
    pub versatile: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesDef {
    pub id: String,
    pub name: String,
    pub speed: u8,
    pub sizes: Vec<String>,
    pub traits: SpeciesTraitChoices,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellcastingDef {
    pub ability: Ability,
    pub cantrips_known: usize,
    pub spells_prepared: usize,
    pub cantrip_list: Vec<String>,
    pub spell_list: Vec<String>,
    pub grimoire_size: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponMastery {
    pub count: u8,
    pub melee_only: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassDef {
    pub id: String,
    pub name: String,
    pub hit_die: u8,
    pub saving_throws: Vec<Ability>,
    pub skill_choices: Vec<String>,
    pub skill_count: usize,
    pub armor_training: Vec<ArmorCategory>,
    pub equipment_packages: Vec<(String, Vec<String>)>,
    pub starting_gold: u32,
    pub spellcasting: Option<SpellcastingDef>,
    pub weapon_mastery: Option<WeaponMastery>,
    pub fighting_style: bool,
    pub expertise_count: Option<u8>,
    pub divine_order: Option<Vec<String>>,
    pub primal_order: Option<Vec<String>>,
    pub eldritch_invocations: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundDef {
    pub id: String,
    pub name: String,
    pub skills: Vec<String>,
    pub ability_options: Vec<Ability>,
    pub equipment_packages: Vec<(String, Vec<String>)>,
    pub starting_gold: u32,
    pub magic_initiate_class: Option<String>,
    #[serde(default)]
    pub origin_feat: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatDef {
    pub id: String,
    pub name: String,
    pub is_origin: bool,
    pub is_fighting_style: bool,
    #[serde(default)]
    pub repeatable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub armor: Option<ArmorStats>,
    pub weapon_melee: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RulesData {
    pub species: Vec<SpeciesDef>,
    pub classes: Vec<ClassDef>,
    pub backgrounds: Vec<BackgroundDef>,
    pub feats: Vec<FeatDef>,
    pub items: Vec<ItemDef>,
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

    pub fn item(&self, id: &str) -> Option<&ItemDef> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn feat(&self, id: &str) -> Option<&FeatDef> {
        self.feats.iter().find(|f| f.id == id)
    }
}
