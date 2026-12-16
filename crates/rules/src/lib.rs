/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** lib.rs
 */

pub mod ability;
pub mod creation;
pub mod effect;
pub mod stats;

pub use ability::Ability;
pub use creation::{
    AbilityBonuses, AbilityMethod, AbilityScores, BackgroundDef, Character, ClassChoices, ClassDef,
    CreationDraft, CreationError, CreationReport, EquipmentChoice, FeatDef, Issue, ItemDef,
    MagicInitiateChoice, POINT_BUY_BUDGET, PendingChoice, RulesData, STANDARD_ARRAY, Severity,
    SpeciesChoices, SpeciesDef, SpeciesTraitChoices, SpellcastingDef, SrdSource, WeaponMastery,
    load, modifier, roll_ability_set, validate_creation, validate_creation_report,
};
pub use effect::{
    Action, EFFECT_FORMAT_VERSION, Effect, EffectError, ValidationError, validate_manual_effect,
};
pub use stats::{CharacterInput, DerivedStats, compute};
