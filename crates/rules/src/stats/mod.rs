/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

//! Derived stats of a character: ability modifiers, proficiency bonus,
//! Armor Class, hit point maximum, saving throws, initiative, spellcasting
//! (slots, save DC, attack bonus) and carried weight.

pub mod compute;
pub mod features;
pub mod input;
pub mod output;
pub mod srd;

pub use compute::{ability_modifier, average_hit_die, compute, proficiency_bonus};
pub use features::{FeatureRules, Selection};
pub use input::{
    AbilityScores, ArmorCategory, ArmorStats, CharacterInput, ClassRules, Currency, Equipment,
    HitPointRule, Size, SourcedModifier, Spellcasting, StatModifier,
};
pub use output::{
    AbilityStats, Breakdown, Carrying, DerivedStats, Part, SpellcastingStats, StatsError,
};
