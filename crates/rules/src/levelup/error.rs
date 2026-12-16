/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** error.rs
 */

use crate::ability::Ability;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LevelUpError {
    #[error("level {level} is the highest level available (max {max})")]
    MaxLevel { level: u8, max: u8 },
    #[error("progression of class {got} given for a {expected} character")]
    WrongClass { expected: String, got: String },
    #[error("{roll} is not a d{die} result")]
    RollOutOfRange { roll: u8, die: u8 },
    #[error("a subclass must be chosen at level {0}")]
    SubclassRequired(u8),
    #[error("no subclass choice at this level")]
    SubclassNotAllowed,
    #[error("unknown subclass: {0}")]
    UnknownSubclass(String),
    #[error("an ability score improvement or a feat must be chosen")]
    AbilityImprovementRequired,
    #[error("no ability score improvement at this level")]
    AbilityImprovementNotAllowed,
    #[error("{ability:?} would reach {score}, the maximum is 20")]
    ScoreTooHigh { ability: Ability, score: u8 },
    #[error("+1 and +1 must go to two different abilities")]
    SameAbility,
    #[error("unknown feat: {0}")]
    UnknownFeat(String),
    #[error("prerequisites of feat {0} are not met")]
    FeatNotAvailable(String),
    #[error("feat {0} is already taken and is not repeatable")]
    FeatAlreadyTaken(String),
    #[error("feat {feat} increases one of {options:?}: choose it")]
    FeatAbilityRequired { feat: String, options: Vec<Ability> },
    #[error("feat {feat} cannot increase {ability:?}")]
    FeatAbilityNotAllowed { feat: String, ability: Ability },
    #[error("the number of {0} changes at this level: give the new list")]
    SpellsRequired(&'static str),
    #[error("this class has no spells")]
    NoSpellcasting,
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
    #[error("{name} is a level {level} spell, the highest castable level is {max}")]
    SpellLevelTooHigh { name: String, level: u8, max: u8 },
    #[error("only one cantrip can be replaced per level ({0} replaced)")]
    TooManyCantripsReplaced(usize),
}
