/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

pub mod abilities;
pub mod choices;
pub mod data;
pub mod draft;
pub mod error;
pub mod load;
pub mod report;
pub mod validate;

pub use abilities::{
    AbilityBonuses, AbilityMethod, AbilityScores, MAX_ABILITY_SCORE, POINT_BUY_BUDGET,
    STANDARD_ARRAY, modifier, roll_4d6_drop_lowest, roll_ability_set, validate_point_buy,
    validate_rolled, validate_standard_array,
};
pub use choices::validate_choice;
pub use data::{
    BackgroundDef, ClassDef, FeatDef, ItemDef, RulesData, SpeciesDef, SpeciesTraitChoices,
    SpellcastingDef, WeaponMastery,
};
pub use draft::{
    Character, ClassChoices, CreationDraft, EquipmentChoice, MagicInitiateChoice, SpeciesChoices,
};
pub use error::CreationError;
pub use load::{SrdSource, load};
pub use report::{CreationReport, Issue, PendingChoice, Severity};
pub use validate::{MAX_NAME_LEN, validate_creation, validate_creation_report, validate_skills};
