/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

pub mod apply;
pub mod choices;
pub mod data;
pub mod error;
pub mod srd;

pub use apply::{level_up, requirements};
pub use choices::{
    AbilityImprovement, HitPointGain, LevelUpChoices, LevelUpOutcome, LevelUpRequirements,
    SpellRequirements,
};
pub use data::{
    ABILITY_SCORE_IMPROVEMENT, ClassProgression, FeatDef, LevelDef, SpellEntry, SubclassDef,
};
pub use error::LevelUpError;
