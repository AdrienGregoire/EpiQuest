/*
 ** EPITECH PROJECT, 2026
 ** stats.rs
 ** File description:
 ** Integration tests for the probability distribution of dice expressions
 */

use dice::{DiceError, Distribution, analyze};

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn probability_of(dist: &Distribution, value: i64) -> f64 {
    dist.outcomes
        .iter()
        .find(|o| o.value == value)
        .map_or(0.0, |o| o.probability)
}

fn total_probability(dist: &Distribution) -> f64 {
    dist.outcomes.iter().map(|o| o.probability).sum()
}

#[test]
fn test_single_d6() {
    let dist = analyze("1d6").unwrap();

    assert_eq!(dist.min, Some(1));
    assert_eq!(dist.max, Some(6));
    assert!(approx(dist.mean, 3.5));
    assert_eq!(dist.outcomes.len(), 6);
    assert!(approx(probability_of(&dist, 4), 1.0 / 6.0));
}

#[test]
fn test_2d6_triangle() {
    let dist = analyze("2d6").unwrap();

    assert_eq!((dist.min, dist.max), (Some(2), Some(12)));
    assert!(approx(dist.mean, 7.0));
    assert!(approx(probability_of(&dist, 7), 6.0 / 36.0));
    assert!(approx(probability_of(&dist, 2), 1.0 / 36.0));
    assert!(approx(total_probability(&dist), 1.0));
}

#[test]
fn test_constant_shifts_the_distribution() {
    let dist = analyze("2d6+3").unwrap();

    assert_eq!((dist.min, dist.max), (Some(5), Some(15)));
    assert!(approx(dist.mean, 10.0));
}

#[test]
fn test_constant_only() {
    let dist = analyze("5").unwrap();

    assert_eq!((dist.min, dist.max), (Some(5), Some(5)));
    assert_eq!(dist.outcomes.len(), 1);
    assert!(approx(dist.mean, 5.0));
}

#[test]
fn test_subtraction_of_dice() {
    let dist = analyze("1d6-1d4").unwrap();

    assert_eq!((dist.min, dist.max), (Some(-3), Some(5)));
    assert!(approx(dist.mean, 1.0));
    assert!(approx(total_probability(&dist), 1.0));
}

#[test]
fn test_advantage() {
    let dist = analyze("2d20kh1").unwrap();

    assert_eq!((dist.min, dist.max), (Some(1), Some(20)));
    assert!(approx(dist.mean, 13.825));
    assert!(approx(probability_of(&dist, 20), 39.0 / 400.0));
}

#[test]
fn test_disadvantage() {
    let dist = analyze("2d20kl1").unwrap();

    assert!(approx(dist.mean, 7.175));
    assert!(approx(probability_of(&dist, 1), 39.0 / 400.0));
}

#[test]
fn test_4d6_keep_highest_3() {
    let dist = analyze("4d6kh3").unwrap();

    assert_eq!((dist.min, dist.max), (Some(3), Some(18)));
    assert!((dist.mean - 12.2446).abs() < 1e-3);
    assert!(approx(total_probability(&dist), 1.0));
}

#[test]
fn test_drop_lowest_is_keep_highest() {
    let drop = analyze("4d6dl1").unwrap();
    let keep = analyze("4d6kh3").unwrap();

    assert_eq!(drop.outcomes.len(), keep.outcomes.len());
    for (a, b) in drop.outcomes.iter().zip(&keep.outcomes) {
        assert_eq!(a.value, b.value);
        assert!(approx(a.probability, b.probability));
    }
}

#[test]
fn test_drop_highest_is_keep_lowest() {
    let drop = analyze("4d6dh1").unwrap();
    let keep = analyze("4d6kl3").unwrap();

    assert!(approx(drop.mean, keep.mean));
}

#[test]
fn test_reroll_ones() {
    let dist = analyze("1d6r1").unwrap();

    assert!(approx(probability_of(&dist, 1), 1.0 / 36.0));
    assert!(approx(probability_of(&dist, 2), 7.0 / 36.0));
    assert!(approx(dist.mean, 141.0 / 36.0));
}

#[test]
fn test_exploding_die_is_unbounded_above() {
    let dist = analyze("1d6!").unwrap();

    assert_eq!(dist.min, Some(1));
    assert_eq!(dist.max, None);
    assert!((dist.mean - 4.2).abs() < 1e-6);
    assert!(approx(total_probability(&dist), 1.0));
}

#[test]
fn test_subtracting_an_exploding_die_is_unbounded_below() {
    let dist = analyze("1d6-1d6!").unwrap();

    assert_eq!(dist.min, None);
    assert_eq!(dist.max, Some(5));
}

#[test]
fn test_too_complex_expressions_are_refused() {
    assert_eq!(analyze("100d1000"), Err(DiceError::TooComplex));
    assert_eq!(analyze("100d100kh50"), Err(DiceError::TooComplex));
}

#[test]
fn test_syntax_errors_are_forwarded() {
    assert!(matches!(analyze("2d"), Err(DiceError::Syntax(_))));
    assert_eq!(analyze(""), Err(DiceError::EmptyExpression));
}
