/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** error.rs
 */

use super::validate::MAX_NAME_LEN;
use crate::ability::Ability;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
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
    #[error("unknown skill: {0}")]
    UnknownSkill(String),
    #[error("a {0} must be chosen")]
    MissingChoice(&'static str),
    #[error("no {0} choice for this character")]
    UnexpectedChoice(&'static str),
    #[error("{value} is not a valid {choice}")]
    InvalidOption { choice: &'static str, value: String },
    #[error("{ability:?} cannot be the {choice} (Intelligence, Wisdom or Charisma)")]
    InvalidAbility {
        choice: &'static str,
        ability: Ability,
    },
    #[error("expected {expected} {choice}, got {got}")]
    WrongChoiceCount {
        choice: &'static str,
        expected: usize,
        got: usize,
    },
    #[error("duplicate {choice}: {value}")]
    DuplicateChoice { choice: &'static str, value: String },
    #[error("{0} is not a weapon")]
    NotAWeapon(String),
    #[error("{0} is not a melee weapon")]
    NotAMeleeWeapon(String),
    #[error("{0} is not a Fighting Style feat")]
    NotAFightingStyle(String),
    #[error("{0} is not an Origin feat")]
    NotAnOriginFeat(String),
    #[error("feat {0} is already granted and is not repeatable")]
    FeatAlreadyTaken(String),
    #[error("Expertise needs proficiency in {0}")]
    ExpertiseWithoutProficiency(String),
    #[error("{0} is prepared but not in the spellbook")]
    SpellNotInSpellbook(String),
}
