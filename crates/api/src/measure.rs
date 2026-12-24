/*
 ** EPITECH PROJECT, 2026
 ** measure.rs
 ** File description:
 ** distances on the square grid - pure domain model (no database access)
 */

use crate::grid::Point;
use shared::DiagonalRule;

pub const FEET_PER_SQUARE: u32 = 5;

pub fn squares_between(from: Point, to: Point, rule: DiagonalRule) -> u32 {
    let dx = from.x.abs_diff(to.x);
    let dy = from.y.abs_diff(to.y);
    let (long, short) = (dx.max(dy), dx.min(dy));

    match rule {
        DiagonalRule::Simple => long,
        DiagonalRule::Alternate => long + short / 2,
    }
}

pub fn feet_between(from: Point, to: Point, rule: DiagonalRule) -> u32 {
    squares_between(from, to, rule) * FEET_PER_SQUARE
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    #[test]
    fn test_same_square_is_zero() {
        assert_eq!(feet_between(p(3, 3), p(3, 3), DiagonalRule::Simple), 0);
        assert_eq!(feet_between(p(3, 3), p(3, 3), DiagonalRule::Alternate), 0);
    }

    #[test]
    fn test_straight_lines_cost_5_ft_per_square() {
        assert_eq!(feet_between(p(0, 0), p(6, 0), DiagonalRule::Simple), 30);
        assert_eq!(feet_between(p(0, 7), p(0, 2), DiagonalRule::Alternate), 25);
    }

    #[test]
    fn test_simple_rule_counts_diagonals_as_one_square() {
        assert_eq!(feet_between(p(0, 0), p(4, 4), DiagonalRule::Simple), 20);
        assert_eq!(feet_between(p(0, 0), p(5, 2), DiagonalRule::Simple), 25);
    }

    #[test]
    fn test_alternate_rule_is_5_10_5() {
        let feet = |n: i32| feet_between(p(0, 0), p(n, n), DiagonalRule::Alternate);

        assert_eq!((1..=4).map(feet).collect::<Vec<_>>(), vec![5, 15, 20, 30]);
    }

    #[test]
    fn test_alternate_rule_mixed_move() {
        // 3 diagonal squares cost 5 + 10 + 5 = 20 ft (4 squares), plus 2 straight squares.
        assert_eq!(
            squares_between(p(0, 0), p(5, 3), DiagonalRule::Alternate),
            6
        );
    }

    #[test]
    fn test_distance_is_symmetric_and_handles_negative_coordinates() {
        for rule in [DiagonalRule::Simple, DiagonalRule::Alternate] {
            assert_eq!(
                squares_between(p(-3, 2), p(4, -1), rule),
                squares_between(p(4, -1), p(-3, 2), rule)
            );
        }
        assert_eq!(squares_between(p(-3, 2), p(4, -1), DiagonalRule::Simple), 7);
    }
}
