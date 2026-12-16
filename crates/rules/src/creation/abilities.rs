/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** abilities.rs
 */

use super::error::CreationError;
use crate::ability::Ability;
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

pub const STANDARD_ARRAY: [u8; 6] = [15, 14, 13, 12, 10, 8];
pub const POINT_BUY_BUDGET: u8 = 27;
pub const MAX_ABILITY_SCORE: u8 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityScores {
    pub strength: u8,
    pub dexterity: u8,
    pub constitution: u8,
    pub intelligence: u8,
    pub wisdom: u8,
    pub charisma: u8,
}

impl AbilityScores {
    fn values(&self) -> [u8; 6] {
        [
            self.strength,
            self.dexterity,
            self.constitution,
            self.intelligence,
            self.wisdom,
            self.charisma,
        ]
    }

    pub fn get(&self, ability: Ability) -> u8 {
        match ability {
            Ability::Str => self.strength,
            Ability::Dex => self.dexterity,
            Ability::Con => self.constitution,
            Ability::Int => self.intelligence,
            Ability::Wis => self.wisdom,
            Ability::Cha => self.charisma,
        }
    }

    fn slot(&mut self, ability: Ability) -> &mut u8 {
        match ability {
            Ability::Str => &mut self.strength,
            Ability::Dex => &mut self.dexterity,
            Ability::Con => &mut self.constitution,
            Ability::Int => &mut self.intelligence,
            Ability::Wis => &mut self.wisdom,
            Ability::Cha => &mut self.charisma,
        }
    }

    pub(crate) fn raise(&mut self, ability: Ability, amount: u8) {
        let slot = self.slot(ability);
        *slot = (*slot + amount).min(MAX_ABILITY_SCORE);
    }
}

pub fn modifier(score: u8) -> i8 {
    (score as i8 - 10).div_euclid(2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AbilityMethod {
    PointBuy,
    StandardArray,
    Rolled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AbilityBonuses {
    TwoAndOne {
        plus_two: Ability,
        plus_one: Ability,
    },
    ThreeOnes,
}

fn point_cost(score: u8) -> Option<u8> {
    match score {
        8 => Some(0),
        9 => Some(1),
        10 => Some(2),
        11 => Some(3),
        12 => Some(4),
        13 => Some(5),
        14 => Some(7),
        15 => Some(9),
        _ => None,
    }
}

pub fn validate_point_buy(scores: &AbilityScores) -> Result<(), CreationError> {
    let mut spent = 0;
    for v in scores.values() {
        spent += point_cost(v).ok_or(CreationError::ScoreOutOfRange(v))?;
    }
    if spent > POINT_BUY_BUDGET {
        return Err(CreationError::BudgetExceeded {
            spent,
            budget: POINT_BUY_BUDGET,
        });
    }
    Ok(())
}

fn same_multiset(a: [u8; 6], b: [u8; 6]) -> bool {
    let (mut a, mut b) = (a, b);
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

pub fn validate_standard_array(scores: &AbilityScores) -> Result<(), CreationError> {
    if same_multiset(scores.values(), STANDARD_ARRAY) {
        Ok(())
    } else {
        Err(CreationError::NotStandardArray)
    }
}

pub fn roll_4d6_drop_lowest<R: Rng>(rng: &mut R) -> u8 {
    let dice: [u8; 4] = std::array::from_fn(|_| rng.random_range(1..=6));
    let lowest = *dice.iter().min().unwrap();
    dice.iter().sum::<u8>() - lowest
}

pub fn roll_ability_set<R: Rng>(rng: &mut R) -> [u8; 6] {
    std::array::from_fn(|_| roll_4d6_drop_lowest(rng))
}

pub fn validate_rolled(scores: &AbilityScores, rolled: [u8; 6]) -> Result<(), CreationError> {
    if same_multiset(scores.values(), rolled) {
        Ok(())
    } else {
        Err(CreationError::NotRolledValues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    fn scores(v: [u8; 6]) -> AbilityScores {
        AbilityScores {
            strength: v[0],
            dexterity: v[1],
            constitution: v[2],
            intelligence: v[3],
            wisdom: v[4],
            charisma: v[5],
        }
    }

    #[test]
    fn modifiers_round_down() {
        assert_eq!(modifier(10), 0);
        assert_eq!(modifier(15), 2);
        assert_eq!(modifier(9), -1);
        assert_eq!(modifier(8), -1);
        assert_eq!(modifier(1), -5);
    }

    #[test]
    fn point_buy_accepts_exactly_27() {
        assert!(validate_point_buy(&scores([15, 15, 15, 8, 8, 8])).is_ok());
    }

    #[test]
    fn point_buy_rejects_over_budget_and_out_of_range() {
        assert_eq!(
            validate_point_buy(&scores([15, 15, 15, 15, 8, 8])),
            Err(CreationError::BudgetExceeded {
                spent: 36,
                budget: 27
            })
        );
        assert_eq!(
            validate_point_buy(&scores([16, 8, 8, 8, 8, 8])),
            Err(CreationError::ScoreOutOfRange(16))
        );
    }

    #[test]
    fn standard_array_any_order_ok_but_not_other_values() {
        assert!(validate_standard_array(&scores([8, 10, 12, 13, 14, 15])).is_ok());
        assert_eq!(
            validate_standard_array(&scores([15, 15, 13, 12, 10, 8])),
            Err(CreationError::NotStandardArray)
        );
    }

    #[test]
    fn rolled_scores_stay_in_range() {
        let mut rng = StdRng::seed_from_u64(42);
        for _ in 0..10_000 {
            let v = roll_4d6_drop_lowest(&mut rng);
            assert!((3..=18).contains(&v));
        }
    }

    #[test]
    fn rolled_average_is_about_12_24() {
        let mut rng = StdRng::seed_from_u64(7);
        let n = 100_000;
        let total: u64 = (0..n).map(|_| roll_4d6_drop_lowest(&mut rng) as u64).sum();
        let avg = total as f64 / n as f64;
        assert!((avg - 12.24).abs() < 0.1, "average was {avg}");
    }

    #[test]
    fn client_cannot_invent_rolled_values() {
        let rolled = [16, 14, 12, 11, 9, 8];
        assert!(validate_rolled(&scores([8, 9, 11, 12, 14, 16]), rolled).is_ok());
        assert_eq!(
            validate_rolled(&scores([18, 14, 12, 11, 9, 8]), rolled),
            Err(CreationError::NotRolledValues)
        );
    }
}
