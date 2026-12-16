/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** input.rs
 */

//! What the derived stats are computed from. The engine knows nothing about
//! the database: the caller fills this from the character and the SRD data
//! (see `stats::srd` for the converters and `stats::features` for the
//! feature rules).

use crate::ability::Ability;
use serde::{Deserialize, Serialize};

/// Final ability scores (species, background and level increases included).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityScores {
    pub str: u8,
    pub dex: u8,
    pub con: u8,
    pub int: u8,
    pub wis: u8,
    pub cha: u8,
}

impl AbilityScores {
    pub fn score(&self, ability: Ability) -> u8 {
        match ability {
            Ability::Str => self.str,
            Ability::Dex => self.dex,
            Ability::Con => self.con,
            Ability::Int => self.int,
            Ability::Wis => self.wis,
            Ability::Cha => self.cha,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorCategory {
    Light,
    Medium,
    Heavy,
    Shield,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorStats {
    pub category: ArmorCategory,
    /// Base AC of the armor, or the bonus of a shield (+2).
    pub base_ac: i32,
    pub adds_dex: bool,
    /// Medium armor: +2 at most. `None`: no cap.
    #[serde(default)]
    pub dex_cap: Option<i32>,
    #[serde(default)]
    pub strength_required: Option<u8>,
    #[serde(default)]
    pub stealth_disadvantage: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Equipment {
    pub name: String,
    pub quantity: u32,
    /// Weight of one unit, in pounds.
    pub weight_lb: f64,
    /// Worn armor or wielded shield (only armor uses it).
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub armor: Option<ArmorStats>,
}

/// Coins: 50 coins of any kind weigh 1 lb.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Currency {
    pub cp: u32,
    pub sp: u32,
    pub ep: u32,
    pub gp: u32,
    pub pp: u32,
}

impl Currency {
    pub fn coins(&self) -> u64 {
        [self.cp, self.sp, self.ep, self.gp, self.pp]
            .iter()
            .map(|c| u64::from(*c))
            .sum()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    Tiny,
    Small,
    #[default]
    Medium,
    Large,
    Huge,
    Gargantuan,
}

impl Size {
    /// Carrying capacity multiplier: halved for Tiny, doubled for each size
    /// above Medium.
    pub fn capacity_factor(self) -> f64 {
        match self {
            Size::Tiny => 0.5,
            Size::Small | Size::Medium => 1.0,
            Size::Large => 2.0,
            Size::Huge => 4.0,
            Size::Gargantuan => 8.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spellcasting {
    pub ability: Ability,
    /// Spell slots at the character's level: index 0 = level 1 slots.
    pub slots: Vec<u8>,
}

/// What the class gives to the derived stats (from `classes` and `class_levels`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassRules {
    pub slug: String,
    pub hit_die: u8,
    pub saving_throws: Vec<Ability>,
    pub armor_training: Vec<ArmorCategory>,
    #[serde(default)]
    pub spellcasting: Option<Spellcasting>,
}

/// Hit points gained after level 1: the fixed average, or the dice rolled.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case", deny_unknown_fields)]
pub enum HitPointRule {
    #[default]
    Average,
    /// One roll per level after the first (`level - 1` values).
    Rolled { rolls: Vec<u8> },
}

/// Effect of a feature, species trait, feat or item on the derived stats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StatModifier {
    /// "+1 bonus to Armor Class" (Defense: only while wearing armor).
    ArmorClassBonus {
        value: i32,
        #[serde(default)]
        requires_armor: bool,
    },
    /// "While you aren't wearing armor, your base AC equals 10 + ..."
    /// (Unarmored Defense, Draconic Resilience).
    ArmorClassFormula {
        base: i32,
        abilities: Vec<Ability>,
        shield_allowed: bool,
    },
    /// "Your Hit Point maximum increases by 1 for each level."
    HitPointsPerLevel {
        value: i32,
    },
    SavingThrowBonus {
        #[serde(default)]
        ability: Option<Ability>,
        value: i32,
    },
    SavingThrowProficiency {
        ability: Ability,
    },
    InitiativeBonus {
        value: i32,
    },
    /// Alert: proficiency bonus added to initiative.
    InitiativeProficiency,
}

/// A modifier and where it comes from, shown in the breakdowns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourcedModifier {
    pub source: String,
    #[serde(flatten)]
    pub modifier: StatModifier,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterInput {
    pub level: u8,
    pub abilities: AbilityScores,
    pub class: ClassRules,
    #[serde(default)]
    pub hit_points: HitPointRule,
    #[serde(default)]
    pub size: Size,
    #[serde(default)]
    pub equipment: Vec<Equipment>,
    #[serde(default)]
    pub currency: Currency,
    #[serde(default)]
    pub modifiers: Vec<SourcedModifier>,
}
