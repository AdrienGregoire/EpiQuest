/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** error.rs
 */

use super::validate::MAX_NAME_LEN;
use crate::ability::Ability;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum CreationError {
    #[error("score {0} out of range for point buy (8-15)")]
    ScoreOutOfRange(u8),
    #[error("point buy costs {spent} points, budget is {budget}")]
    BudgetExceeded { spent: u8, budget: u8 },
    #[error("scores do not match the standard array")]
    NotStandardArray,
    #[error("scores do not match the rolled values")]
    NotRolledValues,
    #[error("no rolled values: roll the abilities first")]
    RolledValuesMissing,
    #[error("expected {expected} skills, got {got}")]
    WrongSkillCount { expected: usize, got: usize },
    #[error("duplicate skill: {0}")]
    DuplicateSkill(String),
    #[error("skill not allowed for this class/background: {0}")]
    SkillNotAllowed(String),
    #[error("name must be between 1 and {MAX_NAME_LEN} characters")]
    InvalidName,
    #[error("unknown species: {0}")]
    UnknownSpecies(String),
    #[error("unknown class: {0}")]
    UnknownClass(String),
    #[error("unknown background: {0}")]
    UnknownBackground(String),
    #[error("background does not allow a bonus on {0:?}")]
    BonusNotAllowed(Ability),
    #[error("+2 and +1 bonuses must go to two different abilities")]
    BonusSameAbility,
    #[error("unknown equipment package: {0}")]
    UnknownEquipment(String),
    #[error("expected {expected} {kind}, got {got}")]
    WrongSpellCount {
        kind: &'static str,
        expected: usize,
        got: usize,
    },
    #[error("duplicate {kind}: {name}")]
    DuplicateSpell { kind: &'static str, name: String },
    #[error("{kind} not on the class list: {name}")]
    SpellNotAllowed { kind: &'static str, name: String },
    #[error("{0} is not in the spellbook")]
    PreparedSpellNotInGrimoire(String),
    #[error("expected {expected} for {choice}, got {got}")]
    WrongChoiceCount {
        choice: String,
        expected: usize,
        got: usize,
    },
    #[error("{value} is not a valid option for {choice}")]
    ChoiceNotAllowed { choice: String, value: String },
    #[error("duplicate choice for {choice}: {value}")]
    DuplicateChoice { choice: String, value: String },
    #[error("creation choices are still pending")]
    ChoicesPending,
    #[error(
        "no training with {0}: Disadvantage on Strength and Dexterity checks, and no spellcasting while worn"
    )]
    ArmorNotTrained(String),
    #[error(
        "{item} requires {required} Strength (character has {score}): Speed is reduced by 10 feet"
    )]
    HeavyArmorStrengthRequirement {
        item: String,
        required: u8,
        score: u8,
    },
}
