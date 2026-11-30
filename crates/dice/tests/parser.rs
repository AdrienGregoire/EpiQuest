/*
 ** EPITECH PROJECT, 2026
 ** parser.rs
 ** File description:
 ** Integration tests for the dice notation parser
 */

use dice::limits::{MAX_CONSTANT, MAX_DICE_PER_GROUP, MAX_SIDES};
use dice::{DiceError, DiceModifier, Expr, ExprTerm, Operator, parse, roll_with_rng};
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

const ALPHABET: &[u8] = b"0123456789dDkKhHlLrR!+- ";
const BASES: [&str; 8] = [
    "2d6+3",
    "4d6kh3",
    "1d20-2",
    "2d20kl1",
    "1d6!",
    "1d6r1",
    "3d8dh1+1d4",
    "100d1000",
];

fn group(count: u32, sides: u32, modifier: Option<DiceModifier>) -> ExprTerm {
    ExprTerm::Dice {
        count,
        sides,
        modifier,
    }
}

fn first_group_modifier(input: &str) -> Option<DiceModifier> {
    match &parse(input).unwrap().terms[0].1 {
        ExprTerm::Dice { modifier, .. } => modifier.clone(),
        other => panic!("expected a dice term for {input:?}, got {other:?}"),
    }
}

#[test]
fn test_parse_builds_the_expected_tree() {
    use Operator::{Add, Sub};

    let cases: Vec<(&str, Vec<(Operator, ExprTerm)>)> = vec![
        ("3", vec![(Add, ExprTerm::Constant(3))]),
        ("1d1", vec![(Add, group(1, 1, None))]),
        (
            "2d6 + 3",
            vec![(Add, group(2, 6, None)), (Add, ExprTerm::Constant(3))],
        ),
        (
            "  1D20 - 2  ",
            vec![(Add, group(1, 20, None)), (Sub, ExprTerm::Constant(2))],
        ),
        (
            "1d6+1d6-1d6",
            vec![
                (Add, group(1, 6, None)),
                (Add, group(1, 6, None)),
                (Sub, group(1, 6, None)),
            ],
        ),
        (
            "1d20+5-2",
            vec![
                (Add, group(1, 20, None)),
                (Add, ExprTerm::Constant(5)),
                (Sub, ExprTerm::Constant(2)),
            ],
        ),
        ("02d06", vec![(Add, group(2, 6, None))]),
        (
            "4d6dh1",
            vec![(Add, group(4, 6, Some(DiceModifier::DropHighest(1))))],
        ),
        (
            "4d6dl1",
            vec![(Add, group(4, 6, Some(DiceModifier::DropLowest(1))))],
        ),
        (
            "2d20kl1",
            vec![(Add, group(2, 20, Some(DiceModifier::KeepLowest(1))))],
        ),
        (
            "1d6r6",
            vec![(Add, group(1, 6, Some(DiceModifier::Reroll(6))))],
        ),
        (
            "1d6!",
            vec![(Add, group(1, 6, Some(DiceModifier::Exploding)))],
        ),
        ("d20", vec![(Add, group(1, 20, None))]),
        (
            "D6!",
            vec![(Add, group(1, 6, Some(DiceModifier::Exploding)))],
        ),
        (
            "d20+d4",
            vec![(Add, group(1, 20, None)), (Add, group(1, 4, None))],
        ),
    ];

    for (input, terms) in cases {
        assert_eq!(parse(input).unwrap(), Expr { terms }, "tree for {input:?}");
    }
}

#[test]
fn test_every_modifier_is_case_insensitive() {
    for (input, expected) in [
        ("4D6KH3", DiceModifier::KeepHighest(3)),
        ("4D6KL2", DiceModifier::KeepLowest(2)),
        ("4D6DH1", DiceModifier::DropHighest(1)),
        ("4D6DL1", DiceModifier::DropLowest(1)),
        ("1D6R1", DiceModifier::Reroll(1)),
    ] {
        assert_eq!(first_group_modifier(input), Some(expected), "{input:?}");
    }
}

#[test]
fn test_keep_and_drop_boundaries() {
    assert_eq!(
        first_group_modifier("4d6kh4"),
        Some(DiceModifier::KeepHighest(4))
    );
    assert_eq!(
        first_group_modifier("4d6dh3"),
        Some(DiceModifier::DropHighest(3))
    );
}

#[test]
fn test_keep_and_drop_zero_are_refused() {
    for input in ["4d6kh0", "4d6kl0", "4d6dh0", "4d6dl0"] {
        assert!(
            matches!(parse(input), Err(DiceError::Syntax(_))),
            "{input:?} should be refused"
        );
    }
}

#[test]
fn test_malformed_shapes_are_syntax_errors() {
    for input in [
        "-2d6", "+2d6", "2d6-", "2d6 +", "1d6 1d6", "1d6 d6", "d", "dd6", "2dd6", "kh3", "!", "r1",
        "5!", "5r1", "1d6!!", "1d6!kh1", "1d6r1r2", "1d6dh", "1d6kl",
    ] {
        assert!(
            matches!(parse(input), Err(DiceError::Syntax(_))),
            "{input:?} should be a syntax error"
        );
    }
}

#[test]
fn test_blank_input_is_an_empty_expression() {
    for input in ["", " ", "   ", "\t \n"] {
        assert_eq!(parse(input), Err(DiceError::EmptyExpression), "{input:?}");
    }
}

#[test]
fn test_non_ascii_characters_are_reported_not_panicked_on() {
    match parse("2d6é").unwrap_err() {
        DiceError::Syntax(err) => {
            assert_eq!(err.message, "Unexpected character 'é'");
            assert_eq!((err.span.start, err.span.end), (3, 4));
        }
        other => panic!("expected a syntax error, got {other:?}"),
    }
}

fn check_invariants(input: &str, expr: &Expr) {
    assert_eq!(
        expr.terms[0].0,
        Operator::Add,
        "first operator of {input:?}"
    );
    for (_, term) in &expr.terms {
        match term {
            ExprTerm::Constant(value) => {
                assert!(
                    (0..=i64::from(MAX_CONSTANT)).contains(value),
                    "constant of {input:?}"
                );
            }
            ExprTerm::Dice {
                count,
                sides,
                modifier,
            } => {
                assert!(
                    (1..=MAX_DICE_PER_GROUP).contains(count),
                    "count of {input:?}"
                );
                assert!((1..=MAX_SIDES).contains(sides), "sides of {input:?}");
                match modifier {
                    Some(DiceModifier::KeepHighest(n) | DiceModifier::KeepLowest(n)) => {
                        assert!((1..=*count).contains(n), "keep of {input:?}");
                    }
                    Some(DiceModifier::DropHighest(n) | DiceModifier::DropLowest(n)) => {
                        assert!((1..*count).contains(n), "drop of {input:?}");
                    }
                    Some(DiceModifier::Exploding) => {
                        assert!(*sides >= 2, "exploding of {input:?}");
                    }
                    Some(DiceModifier::Reroll(_)) | None => {}
                }
            }
        }
    }
}

fn check_error(input: &str, err: &DiceError) {
    if let DiceError::Syntax(syntax) = err {
        assert!(syntax.span.start <= syntax.span.end, "span of {input:?}");
        assert!(
            syntax.span.end <= input.chars().count(),
            "span end of {input:?}"
        );
    }
    let _ = err.explain(input);
}

fn random_char(rng: &mut SmallRng) -> char {
    char::from(ALPHABET[rng.random_range(0..ALPHABET.len())])
}

fn random_input(rng: &mut SmallRng) -> String {
    let len = rng.random_range(0..14);

    (0..len).map(|_| random_char(rng)).collect()
}

fn mutate(rng: &mut SmallRng, base: &str) -> String {
    let mut chars: Vec<char> = base.chars().collect();
    let pos = rng.random_range(0..chars.len());
    let random = random_char(rng);

    match rng.random_range(0..3) {
        0 => {
            chars.remove(pos);
        }
        1 => chars.insert(pos, random),
        _ => chars[pos] = random,
    }
    chars.into_iter().collect()
}

#[test]
fn test_random_inputs_never_panic_and_respect_the_invariants() {
    let mut rng = SmallRng::seed_from_u64(7);

    for _ in 0..5000 {
        let input = random_input(&mut rng);

        match parse(&input) {
            Ok(expr) => check_invariants(&input, &expr),
            Err(err) => check_error(&input, &err),
        }
    }
}

#[test]
fn test_mutated_valid_inputs_never_panic_and_still_roll() {
    let mut rng = SmallRng::seed_from_u64(11);
    let mut roll_rng = SmallRng::seed_from_u64(13);
    let mut valid = 0;

    for i in 0..5000 {
        let input = mutate(&mut rng, BASES[i % BASES.len()]);

        match parse(&input) {
            Ok(expr) => {
                valid += 1;
                check_invariants(&input, &expr);
                assert!(
                    roll_with_rng(&input, &mut roll_rng).is_ok(),
                    "{input:?} parses but cannot be rolled"
                );
            }
            Err(err) => check_error(&input, &err),
        }
    }
    assert!(valid > 50, "the mutations should keep some inputs valid");
}
