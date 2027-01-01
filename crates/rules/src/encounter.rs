/*
 ** EPITECH PROJECT, 2026
 ** encounter.rs
 ** File description:
 ** combat encounter difficulty from the SRD 5.2 XP budget
 */

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MAX_LEVEL: u8 = 20;

/// SRD 5.2 "XP Budget per Character": low, moderate and high budgets for levels 1 to 20.
pub const XP_BUDGET_PER_CHARACTER: [[u32; 3]; MAX_LEVEL as usize] = [
    [50, 75, 100],
    [100, 150, 200],
    [150, 225, 400],
    [250, 375, 500],
    [500, 750, 1100],
    [600, 1000, 1400],
    [750, 1300, 1700],
    [1000, 1700, 2100],
    [1300, 2000, 2600],
    [1600, 2300, 3100],
    [1900, 2900, 4100],
    [2200, 3700, 4700],
    [2600, 4200, 5400],
    [2900, 4900, 6200],
    [3300, 5400, 7800],
    [3800, 6100, 9800],
    [4500, 7200, 11700],
    [5000, 8700, 14200],
    [5500, 10700, 17200],
    [6400, 13200, 22000],
];

/// How dangerous an encounter is for a party.
///
/// The SRD gives three budgets; an encounter within the low budget is easy, within the
/// moderate one medium, within the high one hard, and deadly beyond it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Deadly,
}

/// XP thresholds of a whole party: the most XP an encounter can be worth at each difficulty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartyBudget {
    pub easy: u32,
    pub medium: u32,
    pub hard: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterRating {
    pub total_xp: u32,
    pub budget: PartyBudget,
    pub difficulty: Difficulty,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EncounterError {
    #[error("the party needs at least one character")]
    EmptyParty,
    #[error("character level {0} is outside 1 to {MAX_LEVEL}")]
    InvalidLevel(u8),
}

impl PartyBudget {
    /// Adds up the budget of each character of the party.
    pub fn for_party(levels: &[u8]) -> Result<PartyBudget, EncounterError> {
        if levels.is_empty() {
            return Err(EncounterError::EmptyParty);
        }
        levels
            .iter()
            .try_fold(PartyBudget::default(), |sum, &level| {
                if !(1..=MAX_LEVEL).contains(&level) {
                    return Err(EncounterError::InvalidLevel(level));
                }
                let [low, moderate, high] = XP_BUDGET_PER_CHARACTER[usize::from(level - 1)];

                Ok(PartyBudget {
                    easy: sum.easy + low,
                    medium: sum.medium + moderate,
                    hard: sum.hard + high,
                })
            })
    }

    /// Difficulty of an encounter worth `total_xp` for this party.
    pub fn difficulty(&self, total_xp: u32) -> Difficulty {
        if total_xp <= self.easy {
            Difficulty::Easy
        } else if total_xp <= self.medium {
            Difficulty::Medium
        } else if total_xp <= self.hard {
            Difficulty::Hard
        } else {
            Difficulty::Deadly
        }
    }

    /// XP still available before the encounter goes past `target`, or `None` for deadly,
    /// which has no upper bound.
    pub fn remaining(&self, total_xp: u32, target: Difficulty) -> Option<u32> {
        let limit = match target {
            Difficulty::Easy => self.easy,
            Difficulty::Medium => self.medium,
            Difficulty::Hard => self.hard,
            Difficulty::Deadly => return None,
        };

        Some(limit.saturating_sub(total_xp))
    }
}

/// Rates an encounter made of monsters worth `monster_xp` each against a party of `levels`.
pub fn rate(levels: &[u8], monster_xp: &[u32]) -> Result<EncounterRating, EncounterError> {
    let budget = PartyBudget::for_party(levels)?;
    let total_xp = monster_xp
        .iter()
        .fold(0u32, |sum, &xp| sum.saturating_add(xp));

    Ok(EncounterRating {
        total_xp,
        budget,
        difficulty: budget.difficulty(total_xp),
    })
}
