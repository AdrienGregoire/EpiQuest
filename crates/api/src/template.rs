/*
 ** EPITECH PROJECT, 2026
 ** template.rs
 ** File description:
 ** area-of-effect templates on the square grid - pure domain model
 */

use crate::{fog::Fog, grid::Point, measure::FEET_PER_SQUARE};
use shared::{FogRun, TemplateShape};
use thiserror::Error;

pub const MAX_TEMPLATE_FT: u32 = 500;

const EPSILON: f64 = 1e-9;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TemplateError {
    #[error("Origin ({}, {}) is outside the map", .0.x, .0.y)]
    OriginOutOfBounds(Point),

    #[error("A {0} needs a `target` to aim at")]
    MissingTarget(&'static str),

    #[error("`target` must differ from the origin")]
    TargetOnOrigin,

    #[error("`{0}` must be between 1 and {MAX_TEMPLATE_FT} ft")]
    InvalidSize(&'static str),

    #[error("`size_ft` of a cube must be a multiple of {FEET_PER_SQUARE} ft")]
    CubeNotOnGrid,

    #[error("Invalid map dimensions {0}x{1}")]
    InvalidDimensions(i32, i32),
}

fn check_size(name: &'static str, feet: u32) -> Result<(), TemplateError> {
    if (1..=MAX_TEMPLATE_FT).contains(&feet) {
        Ok(())
    } else {
        Err(TemplateError::InvalidSize(name))
    }
}

fn squares(feet: u32) -> f64 {
    f64::from(feet) / f64::from(FEET_PER_SQUARE)
}

fn direction(
    origin: Point,
    target: Option<Point>,
    name: &'static str,
) -> Result<(f64, f64), TemplateError> {
    let target = target.ok_or(TemplateError::MissingTarget(name))?;
    let dx = f64::from(target.x - origin.x);
    let dy = f64::from(target.y - origin.y);

    if dx == 0.0 && dy == 0.0 {
        return Err(TemplateError::TargetOnOrigin);
    }
    let length = dx.hypot(dy);

    Ok((dx / length, dy / length))
}

fn along_direction(
    origin: Point,
    dir: (f64, f64),
    length: f64,
    half_width: impl Fn(f64) -> f64,
) -> Vec<Point> {
    let reach = length.ceil() as i32;
    let mut found = Vec::new();

    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let (fx, fy) = (f64::from(dx), f64::from(dy));
            let t = fx * dir.0 + fy * dir.1;
            let s = (fx * dir.1 - fy * dir.0).abs();

            if t > EPSILON && t <= length + EPSILON && s <= half_width(t) + EPSILON {
                found.push(Point {
                    x: origin.x + dx,
                    y: origin.y + dy,
                });
            }
        }
    }
    found
}

fn sphere(origin: Point, radius_ft: u32) -> Vec<Point> {
    let radius = squares(radius_ft);
    let reach = radius.ceil() as i32;
    let mut found = Vec::new();

    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let distance_sq = f64::from(dx * dx + dy * dy);

            if distance_sq <= radius * radius + EPSILON {
                found.push(Point {
                    x: origin.x + dx,
                    y: origin.y + dy,
                });
            }
        }
    }
    found
}

fn cube(origin: Point, target: Point, size_ft: u32) -> Vec<Point> {
    let side = (size_ft / FEET_PER_SQUARE) as i32;
    let (dx, dy) = (target.x - origin.x, target.y - origin.y);
    let along_x = dx.abs() >= dy.abs();
    let (step, across) = if along_x {
        (dx.signum(), dy)
    } else {
        (dy.signum(), dx)
    };
    let first = if side % 2 == 1 {
        -(side - 1) / 2
    } else if across >= 0 {
        -(side / 2 - 1)
    } else {
        -(side / 2)
    };
    let mut found = Vec::new();

    for depth in 1..=side {
        for offset in first..first + side {
            let (ax, ay) = (step * depth, offset);

            found.push(if along_x {
                Point {
                    x: origin.x + ax,
                    y: origin.y + ay,
                }
            } else {
                Point {
                    x: origin.x + ay,
                    y: origin.y + ax,
                }
            });
        }
    }
    found
}

pub fn cells(
    shape: &TemplateShape,
    origin: Point,
    target: Option<Point>,
    width: i32,
    height: i32,
) -> Result<Vec<Point>, TemplateError> {
    if width < 1 || height < 1 {
        return Err(TemplateError::InvalidDimensions(width, height));
    }
    if origin.x < 0 || origin.y < 0 || origin.x >= width || origin.y >= height {
        return Err(TemplateError::OriginOutOfBounds(origin));
    }
    let mut found = match *shape {
        TemplateShape::Sphere { radius_ft } => {
            check_size("radius_ft", radius_ft)?;
            sphere(origin, radius_ft)
        }
        TemplateShape::Cone { length_ft } => {
            check_size("length_ft", length_ft)?;
            let dir = direction(origin, target, "cone")?;

            // The cone is as wide as it is long: half-width = t / 2.
            along_direction(origin, dir, squares(length_ft), |t| t / 2.0)
        }
        TemplateShape::Line {
            length_ft,
            width_ft,
        } => {
            check_size("length_ft", length_ft)?;
            check_size("width_ft", width_ft)?;
            let dir = direction(origin, target, "line")?;
            let half = squares(width_ft) / 2.0;

            along_direction(origin, dir, squares(length_ft), |_| half)
        }
        TemplateShape::Cube { size_ft } => {
            check_size("size_ft", size_ft)?;
            if size_ft % FEET_PER_SQUARE != 0 {
                return Err(TemplateError::CubeNotOnGrid);
            }
            direction(origin, target, "cube")?;
            cube(origin, target.unwrap_or(origin), size_ft)
        }
    };

    found.retain(|p| p.x >= 0 && p.y >= 0 && p.x < width && p.y < height);
    found.sort_by_key(|p| (p.y, p.x));
    Ok(found)
}

pub fn to_runs(points: &[Point], width: i32, height: i32) -> Vec<FogRun> {
    let mut fog = Fog::new(width, height).expect("dimensions already validated");

    for p in points {
        fog.reveal_cell(*p).expect("points are clipped to the map");
    }
    fog.runs()
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 40;
    const H: i32 = 40;

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    fn run(shape: TemplateShape, origin: Point, target: Option<Point>) -> Vec<Point> {
        cells(&shape, origin, target, W, H).unwrap()
    }

    fn row(points: &[Point], y: i32) -> Vec<i32> {
        points.iter().filter(|q| q.y == y).map(|q| q.x).collect()
    }

    #[test]
    fn test_sphere_includes_origin_and_is_symmetric() {
        let found = run(TemplateShape::Sphere { radius_ft: 20 }, p(10, 10), None);

        assert!(found.contains(&p(10, 10)));
        for q in &found {
            assert!(found.contains(&p(20 - q.x, q.y)));
            assert!(found.contains(&p(q.x, 20 - q.y)));
            assert!(found.contains(&p(q.y, q.x)));
        }
    }

    #[test]
    fn test_sphere_radius_20_has_the_expected_footprint() {
        let found = run(TemplateShape::Sphere { radius_ft: 20 }, p(10, 10), None);

        // Centers within 4 squares, edge included.
        assert_eq!(row(&found, 10).len(), 9);
        assert_eq!(row(&found, 14).len(), 1);
        assert_eq!(row(&found, 13).len(), 5);
        assert_eq!(found.len(), 49);
    }

    #[test]
    fn test_sphere_smaller_than_one_square_is_just_the_origin() {
        let found = run(TemplateShape::Sphere { radius_ft: 5 }, p(3, 3), None);

        assert_eq!(found.len(), 5); // origin and its four neighbors, edge included
        assert!(!found.contains(&p(4, 4)));
    }

    #[test]
    fn test_sphere_is_clipped_to_the_map() {
        let found = run(TemplateShape::Sphere { radius_ft: 20 }, p(0, 0), None);

        assert!(found.iter().all(|q| q.x >= 0 && q.y >= 0));
        assert!(found.contains(&p(0, 0)) && found.contains(&p(4, 0)));
    }

    #[test]
    fn test_cone_aimed_along_an_axis() {
        let found = run(
            TemplateShape::Cone { length_ft: 15 },
            p(10, 10),
            Some(p(20, 10)),
        );

        assert!(!found.contains(&p(10, 10)));
        assert_eq!(row(&found, 10), vec![11, 12, 13]);
        assert_eq!(row(&found, 9), vec![12, 13]);
        assert_eq!(row(&found, 11), vec![12, 13]);
        assert!(row(&found, 8).is_empty());
    }

    #[test]
    fn test_cone_widens_with_distance() {
        let found = run(
            TemplateShape::Cone { length_ft: 60 },
            p(5, 20),
            Some(p(30, 20)),
        );
        let width = |x: i32| found.iter().filter(|q| q.x == x).count();

        assert_eq!(width(6), 1);
        assert!(width(16) > width(10));
        assert_eq!(width(17), 13); // 12 squares away: |s| <= 6
        assert_eq!(width(18), 0); // beyond the 60 ft length
    }

    #[test]
    fn test_cone_is_mirrored_when_aimed_the_other_way() {
        let east = run(
            TemplateShape::Cone { length_ft: 30 },
            p(20, 20),
            Some(p(30, 20)),
        );
        let west = run(
            TemplateShape::Cone { length_ft: 30 },
            p(20, 20),
            Some(p(10, 20)),
        );

        for q in &east {
            assert!(west.contains(&p(40 - q.x, q.y)));
        }
        assert_eq!(east.len(), west.len());
    }

    #[test]
    fn test_cone_aimed_diagonally_is_symmetric_around_the_diagonal() {
        let found = run(
            TemplateShape::Cone { length_ft: 30 },
            p(10, 10),
            Some(p(15, 15)),
        );

        assert!(found.contains(&p(11, 11)));
        for q in &found {
            assert!(found.contains(&p(q.y, q.x)));
        }
    }

    #[test]
    fn test_cone_aim_distance_does_not_change_the_shape() {
        let near = run(
            TemplateShape::Cone { length_ft: 30 },
            p(10, 10),
            Some(p(11, 10)),
        );
        let far = run(
            TemplateShape::Cone { length_ft: 30 },
            p(10, 10),
            Some(p(30, 10)),
        );

        assert_eq!(near, far);
    }

    #[test]
    fn test_line_is_a_straight_strip() {
        let found = run(
            TemplateShape::Line {
                length_ft: 30,
                width_ft: 5,
            },
            p(10, 10),
            Some(p(10, 30)),
        );

        assert_eq!(found, (11..=16).map(|y| p(10, y)).collect::<Vec<_>>());
    }

    #[test]
    fn test_line_width_10_covers_two_columns_of_squares_per_side_of_the_axis() {
        let found = run(
            TemplateShape::Line {
                length_ft: 20,
                width_ft: 10,
            },
            p(10, 10),
            Some(p(20, 10)),
        );

        // half-width = 1 square: rows 9, 10 and 11, four squares long
        assert_eq!(found.len(), 12);
        assert_eq!(row(&found, 9), vec![11, 12, 13, 14]);
    }

    #[test]
    fn test_line_aimed_diagonally_is_a_staircase_without_the_origin() {
        let found = run(
            TemplateShape::Line {
                length_ft: 20,
                width_ft: 5,
            },
            p(10, 10),
            Some(p(20, 20)),
        );

        assert!(!found.contains(&p(10, 10)));
        assert!(found.contains(&p(11, 11)) && found.contains(&p(12, 12)));
        assert!(
            found
                .iter()
                .all(|q| (q.x - 10).abs() <= 4 && (q.y - 10).abs() <= 4)
        );
    }

    #[test]
    fn test_cube_odd_size_is_centered_on_the_origin_row() {
        let found = run(
            TemplateShape::Cube { size_ft: 15 },
            p(10, 10),
            Some(p(25, 10)),
        );
        let mut expected = Vec::new();

        for y in 9..=11 {
            for x in 11..=13 {
                expected.push(p(x, y));
            }
        }
        assert_eq!(found, expected);
    }

    #[test]
    fn test_cube_even_size_leans_toward_the_target_side() {
        let down = run(
            TemplateShape::Cube { size_ft: 10 },
            p(10, 10),
            Some(p(20, 12)),
        );
        let up = run(
            TemplateShape::Cube { size_ft: 10 },
            p(10, 10),
            Some(p(20, 8)),
        );

        assert_eq!(
            (
                row(&down, 10).len(),
                row(&down, 11).len(),
                row(&down, 9).len()
            ),
            (2, 2, 0)
        );
        assert_eq!(
            (row(&up, 10).len(), row(&up, 9).len(), row(&up, 11).len()),
            (2, 2, 0)
        );
    }

    #[test]
    fn test_cube_has_size_squared_squares_in_every_direction() {
        for target in [p(20, 10), p(0, 10), p(10, 20), p(10, 0), p(18, 17)] {
            let found = run(TemplateShape::Cube { size_ft: 20 }, p(10, 10), Some(target));

            assert_eq!(found.len(), 16);
            assert!(!found.contains(&p(10, 10)));
        }
    }

    #[test]
    fn test_cube_aimed_vertically_touches_the_origin_square() {
        let found = run(
            TemplateShape::Cube { size_ft: 15 },
            p(10, 10),
            Some(p(10, 0)),
        );

        assert!(found.contains(&p(10, 9)) && found.contains(&p(9, 9)) && found.contains(&p(11, 9)));
        assert!(found.iter().all(|q| q.y < 10));
    }

    #[test]
    fn test_origin_must_be_on_the_map() {
        let shape = TemplateShape::Sphere { radius_ft: 10 };

        assert_eq!(
            cells(&shape, p(W, 0), None, W, H),
            Err(TemplateError::OriginOutOfBounds(p(W, 0)))
        );
        assert_eq!(
            cells(&shape, p(-1, 0), None, W, H),
            Err(TemplateError::OriginOutOfBounds(p(-1, 0)))
        );
    }

    #[test]
    fn test_directional_shapes_need_a_target_different_from_the_origin() {
        let shapes = [
            (TemplateShape::Cone { length_ft: 15 }, "cone"),
            (
                TemplateShape::Line {
                    length_ft: 15,
                    width_ft: 5,
                },
                "line",
            ),
            (TemplateShape::Cube { size_ft: 15 }, "cube"),
        ];

        for (shape, name) in shapes {
            assert_eq!(
                cells(&shape, p(5, 5), None, W, H),
                Err(TemplateError::MissingTarget(name))
            );
            assert_eq!(
                cells(&shape, p(5, 5), Some(p(5, 5)), W, H),
                Err(TemplateError::TargetOnOrigin)
            );
        }
    }

    #[test]
    fn test_sizes_are_validated() {
        let bad = [
            TemplateShape::Sphere { radius_ft: 0 },
            TemplateShape::Cone {
                length_ft: MAX_TEMPLATE_FT + 1,
            },
            TemplateShape::Line {
                length_ft: 10,
                width_ft: 0,
            },
        ];

        for shape in bad {
            assert!(matches!(
                cells(&shape, p(5, 5), Some(p(6, 5)), W, H),
                Err(TemplateError::InvalidSize(_))
            ));
        }
        assert_eq!(
            cells(
                &TemplateShape::Cube { size_ft: 12 },
                p(5, 5),
                Some(p(6, 5)),
                W,
                H
            ),
            Err(TemplateError::CubeNotOnGrid)
        );
    }

    #[test]
    fn test_results_are_sorted_and_unique() {
        let found = run(
            TemplateShape::Cone { length_ft: 40 },
            p(10, 10),
            Some(p(18, 14)),
        );
        let mut sorted = found.clone();

        sorted.sort_by_key(|q| (q.y, q.x));
        sorted.dedup();
        assert_eq!(found, sorted);
    }

    #[test]
    fn test_to_runs_merges_consecutive_squares() {
        let found = run(
            TemplateShape::Line {
                length_ft: 20,
                width_ft: 5,
            },
            p(2, 2),
            Some(p(9, 2)),
        );
        let runs = to_runs(&found, W, H);

        assert_eq!(runs, vec![FogRun { y: 2, x1: 3, x2: 6 }]);
    }
}
