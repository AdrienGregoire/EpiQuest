/*
 ** EPITECH PROJECT, 2026
 ** encounter_difficulty.rs
 ** File description:
 ** tests of the encounter difficulty computation
 */

use rules::{
    Difficulty, EncounterError, PartyBudget,
    encounter::{MAX_LEVEL, XP_BUDGET_PER_CHARACTER},
    rate,
};

#[test]
fn test_single_character_budget_matches_the_srd_table() {
    assert_eq!(
        PartyBudget::for_party(&[1]).unwrap(),
        PartyBudget {
            easy: 50,
            medium: 75,
            hard: 100
        }
    );
    assert_eq!(
        PartyBudget::for_party(&[20]).unwrap(),
        PartyBudget {
            easy: 6400,
            medium: 13200,
            hard: 22000
        }
    );
}

#[test]
fn test_party_budget_adds_up_every_character() {
    // Two level 3 and two level 5 characters: 2 * (150, 225, 400) + 2 * (500, 750, 1100).
    assert_eq!(
        PartyBudget::for_party(&[3, 3, 5, 5]).unwrap(),
        PartyBudget {
            easy: 1300,
            medium: 1950,
            hard: 3000
        }
    );
}

#[test]
fn test_budget_order_does_not_matter() {
    assert_eq!(
        PartyBudget::for_party(&[1, 7, 12]),
        PartyBudget::for_party(&[12, 1, 7])
    );
}

#[test]
fn test_budgets_grow_with_level_and_difficulty() {
    let mut previous = [0; 3];

    for level in 1..=MAX_LEVEL {
        let row = XP_BUDGET_PER_CHARACTER[usize::from(level - 1)];

        assert!(row[0] < row[1] && row[1] < row[2], "level {level}: {row:?}");
        for (budget, before) in row.iter().zip(previous) {
            assert!(*budget > before, "level {level} does not grow: {row:?}");
        }
        previous = row;
    }
}

#[test]
fn test_difficulty_boundaries_are_inclusive() {
    let budget = PartyBudget::for_party(&[1, 1, 1, 1]).unwrap();

    assert_eq!(budget.difficulty(0), Difficulty::Easy);
    assert_eq!(budget.difficulty(200), Difficulty::Easy);
    assert_eq!(budget.difficulty(201), Difficulty::Medium);
    assert_eq!(budget.difficulty(300), Difficulty::Medium);
    assert_eq!(budget.difficulty(301), Difficulty::Hard);
    assert_eq!(budget.difficulty(400), Difficulty::Hard);
    assert_eq!(budget.difficulty(401), Difficulty::Deadly);
}

#[test]
fn test_rate_sums_monster_xp() {
    // Four level 1 characters against four goblins (50 XP each): 200 XP, easy.
    let rating = rate(&[1, 1, 1, 1], &[50, 50, 50, 50]).unwrap();

    assert_eq!(rating.total_xp, 200);
    assert_eq!(rating.difficulty, Difficulty::Easy);
    // A bugbear (200 XP) joins them: 400 XP, hard.
    let rating = rate(&[1, 1, 1, 1], &[50, 50, 50, 50, 200]).unwrap();

    assert_eq!(rating.total_xp, 400);
    assert_eq!(rating.difficulty, Difficulty::Hard);
}

#[test]
fn test_same_monsters_get_easier_as_the_party_levels_up() {
    let monsters = [700, 700];
    let levels = [[1u8; 4], [3; 4], [5; 4], [10; 4]];
    let ratings: Vec<Difficulty> = levels
        .iter()
        .map(|party| rate(party, &monsters).unwrap().difficulty)
        .collect();

    assert_eq!(
        ratings,
        [
            Difficulty::Deadly,
            Difficulty::Hard,
            Difficulty::Easy,
            Difficulty::Easy
        ]
    );
}

#[test]
fn test_encounter_without_monsters_is_easy() {
    let rating = rate(&[5], &[]).unwrap();

    assert_eq!(rating.total_xp, 0);
    assert_eq!(rating.difficulty, Difficulty::Easy);
}

#[test]
fn test_huge_xp_does_not_overflow() {
    let rating = rate(&[20], &[u32::MAX, u32::MAX]).unwrap();

    assert_eq!(rating.total_xp, u32::MAX);
    assert_eq!(rating.difficulty, Difficulty::Deadly);
}

#[test]
fn test_invalid_parties_are_rejected() {
    assert_eq!(rate(&[], &[50]), Err(EncounterError::EmptyParty));
    assert_eq!(rate(&[0], &[50]), Err(EncounterError::InvalidLevel(0)));
    assert_eq!(rate(&[5, 21], &[50]), Err(EncounterError::InvalidLevel(21)));
}

#[test]
fn test_remaining_xp_before_each_difficulty() {
    let budget = PartyBudget::for_party(&[1, 1, 1, 1]).unwrap();

    assert_eq!(budget.remaining(150, Difficulty::Easy), Some(50));
    assert_eq!(budget.remaining(150, Difficulty::Hard), Some(250));
    assert_eq!(budget.remaining(350, Difficulty::Medium), Some(0));
    assert_eq!(budget.remaining(150, Difficulty::Deadly), None);
}

#[test]
fn test_difficulty_is_written_in_lowercase() {
    assert_eq!(
        serde_json::to_string(&Difficulty::Deadly).unwrap(),
        "\"deadly\""
    );
    assert_eq!(
        serde_json::from_str::<Difficulty>("\"medium\"").unwrap(),
        Difficulty::Medium
    );
    assert!(Difficulty::Easy < Difficulty::Deadly);
}
