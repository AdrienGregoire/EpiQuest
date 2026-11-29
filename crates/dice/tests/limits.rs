/*
 ** EPITECH PROJECT, 2026
 ** limits.rs
 ** File description:
 ** Integration tests for the upper bounds on dice expressions
 */

use dice::limits::{MAX_CONSTANT, MAX_DICE_PER_GROUP, MAX_SIDES};
use dice::{DiceError, Span, SyntaxError, parse, roll};

fn syntax_error(input: &str) -> SyntaxError {
    match parse(input).unwrap_err() {
        DiceError::Syntax(err) => err,
        other => panic!("expected a syntax error for {input:?}, got {other:?}"),
    }
}

#[test]
fn test_values_at_the_limit_are_accepted() {
    for input in [
        format!("{MAX_DICE_PER_GROUP}d6"),
        format!("1d{MAX_SIDES}"),
        format!("1d6+{MAX_CONSTANT}"),
        format!("{MAX_DICE_PER_GROUP}d{MAX_SIDES}!"),
    ] {
        assert!(roll(&input).is_ok(), "{input:?} should be accepted");
    }
}

#[test]
fn test_too_many_dice_are_refused() {
    let count = MAX_DICE_PER_GROUP + 1;
    let input = format!("{count}d6");
    let err = syntax_error(&input);

    assert_eq!(
        err.message,
        format!("Cannot roll {count} dice at once (maximum {MAX_DICE_PER_GROUP})")
    );
    assert_eq!(err.span, Span::new(0, count.to_string().len()));
    assert!(err.hint.is_some());
}

#[test]
fn test_too_many_sides_are_refused() {
    let sides = MAX_SIDES + 1;
    let input = format!("2d{sides}");
    let err = syntax_error(&input);

    assert_eq!(
        err.message,
        format!("A die cannot have {sides} sides (maximum {MAX_SIDES})")
    );
    assert_eq!(err.span, Span::new(2, 2 + sides.to_string().len()));
    assert!(err.hint.is_some());
}

#[test]
fn test_too_big_constant_is_refused() {
    let value = MAX_CONSTANT + 1;
    let input = format!("1d6+{value}");
    let err = syntax_error(&input);

    assert_eq!(
        err.message,
        format!("Number {value} is too large (maximum {MAX_CONSTANT})")
    );
    assert_eq!(err.span, Span::new(4, 4 + value.to_string().len()));
    assert!(err.hint.is_some());
}

#[test]
fn test_huge_expressions_are_refused_before_any_die_is_rolled() {
    for input in [
        "4000000000d6",
        "1d4000000000",
        "4000000000d4000000000!",
        "3+4000000000",
    ] {
        assert!(
            matches!(roll(input), Err(DiceError::Syntax(_))),
            "{input:?} must be refused"
        );
    }
}

#[test]
fn test_limits_apply_to_every_term() {
    let count = MAX_DICE_PER_GROUP + 1;

    assert!(parse(&format!("1d6+{count}d6")).is_err());
    assert!(parse(&format!("1d20-{count}d6kh1")).is_err());
}

#[test]
fn test_worst_case_roll_stays_bounded() {
    let result = roll(&format!("{MAX_DICE_PER_GROUP}d{MAX_SIDES}!")).unwrap();

    assert!(result.total >= i64::from(MAX_DICE_PER_GROUP));
}
