/*
 ** EPITECH PROJECT, 2026
 ** distribution.rs
 ** File description:
 ** Statistical tests: rolled frequencies against the exact distribution
 */

use std::collections::BTreeMap;

use dice::roller::evaluate;
use dice::{analyze, parse};
use rand::SeedableRng;
use rand::rngs::SmallRng;

const SAMPLES: u32 = 100_000;
const SIGMAS: f64 = 5.0;

fn sample(input: &str, seed: u64) -> BTreeMap<i64, u32> {
    let expr = parse(input).unwrap();
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut counts = BTreeMap::new();

    for _ in 0..SAMPLES {
        let total = evaluate(&expr, input, &mut rng).unwrap().total;

        *counts.entry(total).or_insert(0) += 1;
    }
    counts
}

fn assert_matches_exact(input: &str, seed: u64) {
    let exact = analyze(input).unwrap();
    let counts = sample(input, seed);
    let n = f64::from(SAMPLES);

    for value in counts.keys() {
        assert!(
            exact.outcomes.iter().any(|o| o.value == *value),
            "{input}: rolled {value}, which the distribution says is impossible"
        );
    }
    for outcome in &exact.outcomes {
        let observed = f64::from(counts.get(&outcome.value).copied().unwrap_or(0)) / n;
        let p = outcome.probability;
        let tolerance = SIGMAS * (p * (1.0 - p) / n).sqrt() + 1.0 / n;

        assert!(
            (observed - p).abs() <= tolerance,
            "{input}: P({}) expected {p:.5}, observed {observed:.5}",
            outcome.value
        );
    }
    let variance: f64 = exact
        .outcomes
        .iter()
        .map(|o| (o.value as f64 - exact.mean).powi(2) * o.probability)
        .sum();
    let observed_mean = counts
        .iter()
        .map(|(value, count)| *value as f64 * f64::from(*count))
        .sum::<f64>()
        / n;

    assert!(
        (observed_mean - exact.mean).abs() <= SIGMAS * (variance / n).sqrt(),
        "{input}: mean expected {:.4}, observed {observed_mean:.4}",
        exact.mean
    );
}

fn probability_of(input: &str, value: i64) -> f64 {
    analyze(input)
        .unwrap()
        .outcomes
        .iter()
        .find(|o| o.value == value)
        .map_or(0.0, |o| o.probability)
}

// Roller against analyze

#[test]
fn test_d6_is_uniform() {
    assert_matches_exact("1d6", 1);
}

#[test]
fn test_d20_is_uniform() {
    assert_matches_exact("1d20", 2);
}

#[test]
fn test_2d6_follows_the_triangle() {
    assert_matches_exact("2d6", 3);
}

#[test]
fn test_3d6_follows_the_bell() {
    assert_matches_exact("3d6", 4);
}

#[test]
fn test_constant_shifts_the_distribution() {
    assert_matches_exact("2d6+3", 5);
}

#[test]
fn test_subtraction_of_dice() {
    assert_matches_exact("1d6-1d4", 6);
}

#[test]
fn test_advantage() {
    assert_matches_exact("2d20kh1", 7);
}

#[test]
fn test_disadvantage() {
    assert_matches_exact("2d20kl1", 8);
}

#[test]
fn test_4d6_keep_highest_3() {
    assert_matches_exact("4d6kh3", 9);
}

#[test]
fn test_4d6_drop_lowest() {
    assert_matches_exact("4d6dl1", 10);
}

#[test]
fn test_4d6_drop_highest() {
    assert_matches_exact("4d6dh1", 11);
}

#[test]
fn test_reroll_ones() {
    assert_matches_exact("1d6r1", 12);
}

#[test]
fn test_reroll_low_values_on_a_pool() {
    assert_matches_exact("3d6r2", 13);
}

#[test]
fn test_exploding_d6() {
    assert_matches_exact("1d6!", 14);
}

#[test]
fn test_exploding_pool() {
    assert_matches_exact("2d4!", 15);
}

// Exact distribution against brute force

fn enumerate_kept(count: u32, sides: u32, keep: usize, highest: bool) -> BTreeMap<i64, f64> {
    let total = sides.pow(count);
    let mut distribution = BTreeMap::new();

    for mut code in 0..total {
        let mut dice = Vec::new();

        for _ in 0..count {
            dice.push(i64::from(code % sides) + 1);
            code /= sides;
        }
        dice.sort_unstable();
        let kept: i64 = if highest {
            dice.iter().rev().take(keep).sum()
        } else {
            dice.iter().take(keep).sum()
        };

        *distribution.entry(kept).or_insert(0.0) += 1.0 / f64::from(total);
    }
    distribution
}

#[test]
fn test_kept_dice_distribution_matches_brute_force() {
    for (count, sides, keep) in [(3, 4, 2), (4, 6, 3), (4, 6, 1), (5, 3, 2), (2, 20, 1)] {
        for (tag, highest) in [("kh", true), ("kl", false)] {
            let input = format!("{count}d{sides}{tag}{keep}");
            let exact = analyze(&input).unwrap();
            let brute = enumerate_kept(count, sides, keep, highest);

            assert_eq!(exact.outcomes.len(), brute.len(), "{input}");
            for outcome in &exact.outcomes {
                let expected = brute[&outcome.value];

                assert!(
                    (outcome.probability - expected).abs() < 1e-12,
                    "{input}: P({}) expected {expected}, got {}",
                    outcome.value,
                    outcome.probability
                );
            }
        }
    }
}

// Properties of the distribution

#[test]
fn test_sums_of_identical_dice_are_symmetric() {
    for input in ["3d6", "2d10", "4d4"] {
        let exact = analyze(input).unwrap();
        let (min, max) = (exact.min.unwrap(), exact.max.unwrap());

        for outcome in &exact.outcomes {
            let mirror = probability_of(input, min + max - outcome.value);

            assert!(
                (outcome.probability - mirror).abs() < 1e-12,
                "{input}: P({}) differs from its mirror",
                outcome.value
            );
        }
    }
}

#[test]
fn test_keeping_more_dice_raises_the_mean() {
    let means: Vec<f64> = (1..=4)
        .map(|keep| analyze(&format!("4d6kh{keep}")).unwrap().mean)
        .collect();

    assert!(means.windows(2).all(|pair| pair[0] < pair[1]), "{means:?}");
    assert!((means[3] - 14.0).abs() < 1e-9);
}

#[test]
fn test_advantage_beats_a_straight_roll_which_beats_disadvantage() {
    let advantage = analyze("2d20kh1").unwrap().mean;
    let straight = analyze("1d20").unwrap().mean;
    let disadvantage = analyze("2d20kl1").unwrap().mean;

    assert!(advantage > straight && straight > disadvantage);
    assert!((advantage + disadvantage - 2.0 * straight).abs() < 1e-9);
}
