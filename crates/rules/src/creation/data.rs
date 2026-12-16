/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** data.rs
 */

use crate::ability::Ability;
use crate::stats::{ArmorCategory, ArmorStats};
use serde::{Deserialize, Serialize};

/// Level 1 choices offered by a species' traits, read from the SRD text.
/// Every field is empty/`false`/`None` except on the species that actually
/// has that trait.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesTraitChoices {
    /// Dragonborn: Draconic Ancestry (the 10 dragon colors).
    pub draconic_ancestry: Option<Vec<String>>,
    /// Elf (Elven Lineage) or Gnome (Gnomish Lineage).
    pub lineage: Option<Vec<String>>,
    /// Whether the lineage also needs an Int/Wis/Cha spellcasting ability pick.
    pub lineage_has_ability: bool,
    /// Goliath: Giant Ancestry (the 6 giant benefits).
    pub giant_ancestry: Option<Vec<String>>,
    /// Tiefling: Fiendish Legacy (the 3 legacies) + the same ability pick.
    pub fiendish_legacy: Option<Vec<String>>,
    /// Elf: Keen Senses (Insight, Perception or Survival).
    pub keen_senses: Option<Vec<String>>,
    /// Human: Skillful (one skill of your choice, from the full skill list).
    pub skillful: bool,
    /// Human: Versatile (one Origin feat of your choice).
    pub versatile: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeciesDef {
    pub id: String,
    pub name: String,
    pub speed: u8,
    /// More than one entry only when the species offers a size choice
    /// (Human, Tiefling: Medium or Small).
    pub sizes: Vec<String>,
    pub traits: SpeciesTraitChoices,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellcastingDef {
    pub ability: Ability,
    pub cantrips_known: usize,
    pub spells_prepared: usize,
    pub cantrip_list: Vec<String>,
    /// Level 1 spells of the class.
    pub spell_list: Vec<String>,
    /// Wizard only: the spellbook starts with this many level 1 spells,
    /// and prepared spells must be chosen from it.
    pub grimoire_size: Option<usize>,
}

/// How many kinds of weapons Weapon Mastery grants at level 1, and whether
/// it is restricted to melee weapons (Barbarian) or not (Fighter).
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
    /// Barbarian, Fighter.
    pub weapon_mastery: Option<WeaponMastery>,
    /// Fighter, Paladin, Ranger: a Fighting Style feat of your choice.
    pub fighting_style: bool,
    /// Rogue: Expertise in two of the character's own granted skills.
    pub expertise_count: Option<u8>,
    /// Cleric: Divine Order (Protector or Thaumaturge).
    pub divine_order: Option<Vec<String>>,
    /// Druid: Primal Order (Magician or Warden).
    pub primal_order: Option<Vec<String>>,
    /// Warlock: one Eldritch Invocation with no level-1 prerequisite.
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
    /// Set when the background's Origin feat is Magic Initiate: the class
    /// whose spell list the 2 cantrips + 1 level 1 spell are chosen from.
    pub magic_initiate_class: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeatDef {
    pub id: String,
    pub name: String,
    pub is_origin: bool,
    pub is_fighting_style: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemDef {
    pub id: String,
    pub name: String,
    pub armor: Option<ArmorStats>,
    /// `Some(true)`: melee weapon. `Some(false)`: ranged weapon (has the
    /// Ammunition property). `None`: not a weapon.
    pub weapon_melee: Option<bool>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RulesData {
    pub species: Vec<SpeciesDef>,
    pub classes: Vec<ClassDef>,
    pub backgrounds: Vec<BackgroundDef>,
    pub feats: Vec<FeatDef>,
    pub items: Vec<ItemDef>,
    /// Every skill offered by a class or a background, deduplicated: the
    /// options for a species trait that lets you pick "a skill of your
    /// choice" (e.g. Human's Skillful).
    pub skills: Vec<String>,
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
