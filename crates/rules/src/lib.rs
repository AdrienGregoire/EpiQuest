/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** lib.rs
 */

pub mod ability;
pub mod creation;
pub mod effect;
pub mod encounter;
pub mod levelup;
pub mod life;
pub mod stats;

pub use ability::Ability;
pub use creation::{
    AbilityBonuses, AbilityMethod, AbilityScores, BackgroundDef, Character, ClassDef,
    CreationDraft, CreationError, EquipmentChoice, FeatDef, ItemDef, POINT_BUY_BUDGET, RulesData,
    STANDARD_ARRAY, SpeciesDef, SpeciesTraitChoices, SpellcastingDef, SrdSource, WeaponMastery,
    load, modifier, roll_ability_set, validate_creation, validate_creation_report,
};
pub use effect::{
    Action, EFFECT_FORMAT_VERSION, Effect, EffectError, ValidationError, validate_manual_effect,
};
pub use encounter::{Difficulty, EncounterError, EncounterRating, PartyBudget, rate};
pub use levelup::{LevelUpChoices, LevelUpError, level_up};
pub use life::{CharacterState, LifeCommand, LifeError};
pub use stats::{CharacterInput, DerivedStats, compute};
