/*
 ** EPITECH PROJECT, 2026
 ** fog.rs
 ** File description:
 ** fog of war - pure domain model (no database access)
 */

use shared::FogRun;
use thiserror::Error;

use crate::grid::{MAX_DIMENSION, Point};
use crate::vision::Visibility;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FogError {
    #[error("Invalid dimensions {0}x{1}: each side must be between 1 and {MAX_DIMENSION}")]
    InvalidDimensions(i32, i32),

    #[error("Cell ({}, {}) is outside the map", .0.x, .0.y)]
    OutOfBounds(Point),

    #[error("Fog run on row {y} from {x1} to {x2} is invalid or outside the map")]
    InvalidRun { y: i32, x1: i32, x2: i32 },

    #[error("Visibility is {2}x{3} but the fog covers {0}x{1}")]
    SizeMismatch(i32, i32, i32, i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fog {
    width: i32,
    height: i32,
    revealed: Vec<bool>,
}

impl Fog {
    pub fn new(width: i32, height: i32) -> Result<Self, FogError> {
        let side_ok = |side: i32| (1..=MAX_DIMENSION).contains(&side);

        if !side_ok(width) || !side_ok(height) {
            return Err(FogError::InvalidDimensions(width, height));
        }
        Ok(Self {
            width,
            height,
            revealed: vec![false; width as usize * height as usize],
        })
    }

    #[must_use]
    pub fn width(&self) -> i32 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> i32 {
        self.height
    }

    fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    fn index(&self, p: Point) -> usize {
        p.y as usize * self.width as usize + p.x as usize
    }

    fn check(&self, p: Point) -> Result<(), FogError> {
        if self.in_bounds(p) {
            Ok(())
        } else {
            Err(FogError::OutOfBounds(p))
        }
    }

    #[must_use]
    pub fn is_revealed(&self, p: Point) -> bool {
        self.in_bounds(p) && self.revealed[self.index(p)]
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.revealed.iter().filter(|&&revealed| revealed).count()
    }

    pub fn reveal_cell(&mut self, p: Point) -> Result<(), FogError> {
        self.set_cell(p, true)
    }

    pub fn hide_cell(&mut self, p: Point) -> Result<(), FogError> {
        self.set_cell(p, false)
    }

    pub fn reveal_rect(&mut self, a: Point, b: Point) -> Result<(), FogError> {
        self.set_rect(a, b, true)
    }

    pub fn hide_rect(&mut self, a: Point, b: Point) -> Result<(), FogError> {
        self.set_rect(a, b, false)
    }

    pub fn reveal_all(&mut self) {
        self.revealed.fill(true);
    }

    pub fn hide_all(&mut self) {
        self.revealed.fill(false);
    }

    fn set_cell(&mut self, p: Point, value: bool) -> Result<(), FogError> {
        self.check(p)?;
        let index = self.index(p);

        self.revealed[index] = value;
        Ok(())
    }

    fn set_rect(&mut self, a: Point, b: Point, value: bool) -> Result<(), FogError> {
        self.check(a)?;
        self.check(b)?;
        for y in a.y.min(b.y)..=a.y.max(b.y) {
            for x in a.x.min(b.x)..=a.x.max(b.x) {
                let index = self.index(Point { x, y });

                self.revealed[index] = value;
            }
        }
        Ok(())
    }

    pub fn reveal_visibility(&mut self, visibility: &Visibility) -> Result<usize, FogError> {
        if visibility.width() != self.width || visibility.height() != self.height {
            return Err(FogError::SizeMismatch(
                self.width,
                self.height,
                visibility.width(),
                visibility.height(),
            ));
        }
        let mut newly_revealed = 0;

        for p in visibility.cells() {
            let index = self.index(p);

            if !self.revealed[index] {
                self.revealed[index] = true;
                newly_revealed += 1;
            }
        }
        Ok(newly_revealed)
    }

    #[must_use]
    pub fn runs(&self) -> Vec<FogRun> {
        let mut runs = Vec::new();

        for y in 0..self.height {
            let mut start: Option<i32> = None;

            for x in 0..=self.width {
                let revealed = x < self.width && self.revealed[self.index(Point { x, y })];

                match (revealed, start) {
                    (true, None) => start = Some(x),
                    (false, Some(x1)) => {
                        runs.push(FogRun { y, x1, x2: x - 1 });
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        runs
    }

    pub fn from_runs(width: i32, height: i32, runs: &[FogRun]) -> Result<Self, FogError> {
        let mut fog = Self::new(width, height)?;

        for &FogRun { y, x1, x2 } in runs {
            if y < 0 || y >= height || x1 < 0 || x2 >= width || x1 > x2 {
                return Err(FogError::InvalidRun { y, x1, x2 });
            }
            for x in x1..=x2 {
                let index = fog.index(Point { x, y });

                fog.revealed[index] = true;
            }
        }
        Ok(fog)
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::MapGrid;
    use crate::vision::SightMap;
    use shared::{DoorState, MapEdge, MapEdgeEntry, MapEdgeOrientation};

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    fn run(y: i32, x1: i32, x2: i32) -> FogRun {
        FogRun { y, x1, x2 }
    }

    fn vertical(x: i32, y: i32, edge: MapEdge) -> MapEdgeEntry {
        MapEdgeEntry {
            x,
            y,
            orientation: MapEdgeOrientation::Vertical,
            edge,
        }
    }

    fn seen(width: i32, height: i32, edges: &[MapEdgeEntry], from: Point) -> Visibility {
        let grid = MapGrid::from_map_data(width, height, 70, &[], edges).unwrap();

        SightMap::new(&grid).visible_from(from, None).unwrap()
    }

    #[test]
    fn test_new_fog_is_fully_hidden() {
        let fog = Fog::new(4, 3).unwrap();

        assert_eq!((fog.width(), fog.height()), (4, 3));
        assert_eq!(fog.count(), 0);
        assert!(fog.runs().is_empty());
        assert!((0..3).all(|y| (0..4).all(|x| !fog.is_revealed(p(x, y)))));
    }

    #[test]
    fn test_dimensions_are_validated() {
        assert_eq!(Fog::new(0, 5), Err(FogError::InvalidDimensions(0, 5)));
        assert_eq!(Fog::new(5, 201), Err(FogError::InvalidDimensions(5, 201)));
        assert_eq!(Fog::new(-1, 5), Err(FogError::InvalidDimensions(-1, 5)));
        assert!(Fog::new(MAX_DIMENSION, MAX_DIMENSION).is_ok());
    }

    #[test]
    fn test_reveal_and_hide_a_cell() {
        let mut fog = Fog::new(4, 3).unwrap();

        fog.reveal_cell(p(2, 1)).unwrap();
        assert!(fog.is_revealed(p(2, 1)));
        assert_eq!(fog.count(), 1);
        fog.reveal_cell(p(2, 1)).unwrap();
        assert_eq!(fog.count(), 1);
        fog.hide_cell(p(2, 1)).unwrap();
        assert!(!fog.is_revealed(p(2, 1)));
        assert_eq!(fog.count(), 0);
    }

    #[test]
    fn test_cells_outside_the_map_are_rejected_and_never_revealed() {
        let mut fog = Fog::new(4, 3).unwrap();

        for outside in [p(-1, 0), p(0, -1), p(4, 0), p(0, 3)] {
            assert_eq!(
                fog.reveal_cell(outside),
                Err(FogError::OutOfBounds(outside))
            );
            assert_eq!(fog.hide_cell(outside), Err(FogError::OutOfBounds(outside)));
            assert!(!fog.is_revealed(outside));
        }
        assert_eq!(fog.count(), 0);
    }

    #[test]
    fn test_rect_accepts_corners_in_any_order() {
        let mut fog = Fog::new(5, 5).unwrap();

        fog.reveal_rect(p(3, 2), p(1, 0)).unwrap();
        assert_eq!(fog.count(), 9);
        assert!(fog.is_revealed(p(1, 0)) && fog.is_revealed(p(3, 2)));
        assert!(!fog.is_revealed(p(0, 0)) && !fog.is_revealed(p(4, 2)));
        assert!(!fog.is_revealed(p(1, 3)));
    }

    #[test]
    fn test_a_rect_with_a_corner_outside_changes_nothing() {
        let mut fog = Fog::new(5, 5).unwrap();

        assert_eq!(
            fog.reveal_rect(p(1, 1), p(9, 9)),
            Err(FogError::OutOfBounds(p(9, 9)))
        );
        assert_eq!(fog.count(), 0);
        fog.reveal_all();
        assert_eq!(
            fog.hide_rect(p(-1, 0), p(2, 2)),
            Err(FogError::OutOfBounds(p(-1, 0)))
        );
        assert_eq!(fog.count(), 25);
    }

    #[test]
    fn test_hide_rect_punches_a_hole() {
        let mut fog = Fog::new(5, 5).unwrap();

        fog.reveal_all();
        fog.hide_rect(p(1, 1), p(3, 2)).unwrap();
        assert_eq!(fog.count(), 25 - 6);
        assert!(!fog.is_revealed(p(2, 2)));
        assert!(fog.is_revealed(p(0, 0)) && fog.is_revealed(p(4, 4)));
    }

    #[test]
    fn test_reveal_all_and_hide_all() {
        let mut fog = Fog::new(6, 4).unwrap();

        fog.reveal_all();
        assert_eq!(fog.count(), 24);
        fog.hide_all();
        assert_eq!(fog.count(), 0);
    }

    #[test]
    fn test_runs_merge_adjacent_cells_of_a_row() {
        let mut fog = Fog::new(8, 3).unwrap();

        fog.reveal_rect(p(1, 0), p(3, 1)).unwrap();
        fog.reveal_cell(p(5, 0)).unwrap();
        fog.reveal_cell(p(4, 1)).unwrap();
        assert_eq!(fog.runs(), [run(0, 1, 3), run(0, 5, 5), run(1, 1, 4)]);
    }

    #[test]
    fn test_runs_reach_the_right_border() {
        let mut fog = Fog::new(4, 2).unwrap();

        fog.reveal_rect(p(2, 1), p(3, 1)).unwrap();
        assert_eq!(fog.runs(), [run(1, 2, 3)]);
    }

    #[test]
    fn test_a_fully_revealed_map_is_one_run_per_row() {
        let mut fog = Fog::new(6, 3).unwrap();

        fog.reveal_all();
        assert_eq!(fog.runs(), [run(0, 0, 5), run(1, 0, 5), run(2, 0, 5)]);
    }

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self, bound: u64) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) % bound
        }
    }

    #[test]
    fn test_runs_round_trip_on_random_fogs() {
        for seed in 0..50 {
            let mut rng = Lcg(seed);
            let (width, height) = (1 + rng.next(30) as i32, 1 + rng.next(30) as i32);
            let density = rng.next(100);
            let mut fog = Fog::new(width, height).unwrap();

            for y in 0..height {
                for x in 0..width {
                    if rng.next(100) < density {
                        fog.reveal_cell(p(x, y)).unwrap();
                    }
                }
            }
            let runs = fog.runs();

            assert_eq!(Fog::from_runs(width, height, &runs).unwrap(), fog);
            assert_eq!(
                runs.iter()
                    .map(|r| (r.x2 - r.x1 + 1) as usize)
                    .sum::<usize>(),
                fog.count()
            );
        }
    }

    #[test]
    fn test_from_runs_rejects_invalid_runs() {
        for bad in [
            run(3, 0, 0),
            run(-1, 0, 0),
            run(0, 0, 4),
            run(0, -1, 2),
            run(0, 3, 2),
        ] {
            assert_eq!(
                Fog::from_runs(4, 3, &[bad]),
                Err(FogError::InvalidRun {
                    y: bad.y,
                    x1: bad.x1,
                    x2: bad.x2
                }),
                "{bad:?}"
            );
        }
        assert_eq!(
            Fog::from_runs(0, 3, &[]),
            Err(FogError::InvalidDimensions(0, 3))
        );
    }

    #[test]
    fn test_from_runs_merges_overlapping_runs() {
        let fog = Fog::from_runs(6, 1, &[run(0, 0, 2), run(0, 2, 4), run(0, 1, 1)]).unwrap();

        assert_eq!(fog.runs(), [run(0, 0, 4)]);
    }

    #[test]
    fn test_auto_reveal_stops_at_a_wall() {
        let mut fog = Fog::new(5, 1).unwrap();
        let visibility = seen(5, 1, &[vertical(2, 0, MapEdge::Wall)], p(0, 0));

        assert_eq!(fog.reveal_visibility(&visibility), Ok(2));
        assert_eq!(fog.runs(), [run(0, 0, 1)]);
        assert!(!fog.is_revealed(p(2, 0)));
    }

    #[test]
    fn test_auto_reveal_goes_through_an_open_door_but_not_a_closed_one() {
        let door = |state| vertical(2, 0, MapEdge::Door { state });
        let mut closed = Fog::new(5, 1).unwrap();
        let mut open = Fog::new(5, 1).unwrap();

        closed
            .reveal_visibility(&seen(5, 1, &[door(DoorState::Closed)], p(0, 0)))
            .unwrap();
        open.reveal_visibility(&seen(5, 1, &[door(DoorState::Open)], p(0, 0)))
            .unwrap();
        assert_eq!(closed.count(), 2);
        assert_eq!(open.count(), 5);
    }

    #[test]
    fn test_auto_reveal_accumulates_and_is_idempotent() {
        let walls = [vertical(2, 0, MapEdge::Wall)];
        let mut fog = Fog::new(5, 1).unwrap();

        assert_eq!(fog.reveal_visibility(&seen(5, 1, &walls, p(0, 0))), Ok(2));
        assert_eq!(fog.reveal_visibility(&seen(5, 1, &walls, p(4, 0))), Ok(3));
        assert_eq!(fog.reveal_visibility(&seen(5, 1, &walls, p(4, 0))), Ok(0));
        assert_eq!(fog.count(), 5);
    }

    #[test]
    fn test_auto_reveal_keeps_what_the_game_master_revealed() {
        let walls = [vertical(2, 0, MapEdge::Wall)];
        let mut fog = Fog::new(5, 1).unwrap();

        fog.reveal_cell(p(4, 0)).unwrap();
        fog.reveal_visibility(&seen(5, 1, &walls, p(0, 0))).unwrap();
        assert!(fog.is_revealed(p(4, 0)));
        assert_eq!(fog.runs(), [run(0, 0, 1), run(0, 4, 4)]);
    }

    #[test]
    fn test_auto_reveal_does_not_undo_a_manual_hide_of_unseen_cells() {
        let mut fog = Fog::new(5, 1).unwrap();

        fog.reveal_all();
        fog.hide_cell(p(3, 0)).unwrap();
        fog.reveal_visibility(&seen(5, 1, &[vertical(2, 0, MapEdge::Wall)], p(0, 0)))
            .unwrap();
        assert!(!fog.is_revealed(p(3, 0)));
    }

    #[test]
    fn test_visibility_of_another_size_is_rejected() {
        let mut fog = Fog::new(3, 3).unwrap();
        let visibility = seen(5, 1, &[], p(0, 0));

        assert_eq!(
            fog.reveal_visibility(&visibility),
            Err(FogError::SizeMismatch(3, 3, 5, 1))
        );
        assert_eq!(fog.count(), 0);
    }

    fn random_fog(seed: u64, size: i32) -> Fog {
        let mut rng = Lcg(seed);
        let density = rng.next(100);
        let mut fog = Fog::new(size, size).unwrap();

        for y in 0..size {
            for x in 0..size {
                if rng.next(100) < density {
                    fog.reveal_cell(p(x, y)).unwrap();
                }
            }
        }
        fog
    }

    #[test]
    fn test_runs_are_canonical_sorted_disjoint_and_never_touching() {
        for seed in 0..50 {
            let runs = random_fog(seed, 20).runs();

            for pair in runs.windows(2) {
                let (a, b) = (pair[0], pair[1]);

                assert!(a.x1 <= a.x2 && b.x1 <= b.x2);
                assert!(
                    a.y < b.y || (a.y == b.y && a.x2 + 1 < b.x1),
                    "seed {seed}: {a:?} and {b:?} overlap, touch or are out of order"
                );
            }
        }
    }

    #[test]
    fn test_revealing_twice_and_hiding_twice_change_nothing_more() {
        for seed in 0..30 {
            let mut fog = random_fog(seed, 12);
            let (a, b) = (p(2, 3), p(9, 8));

            fog.reveal_rect(a, b).unwrap();
            let once = fog.clone();

            fog.reveal_rect(a, b).unwrap();
            assert_eq!(fog, once);
            fog.hide_rect(a, b).unwrap();
            let hidden = fog.clone();

            fog.hide_rect(a, b).unwrap();
            assert_eq!(fog, hidden);
            assert!((2..=9).all(|x| (3..=8).all(|y| !fog.is_revealed(p(x, y)))));
        }
    }

    #[test]
    fn test_auto_reveal_counts_exactly_the_new_cells() {
        for seed in 0..30 {
            let mut fog = random_fog(seed, 15);
            let before = fog.count();
            let visible = seen(15, 15, &[vertical(7, 7, MapEdge::Wall)], p(3, 7));
            let fresh = visible
                .cells()
                .iter()
                .filter(|&&c| !fog.is_revealed(c))
                .count();

            assert_eq!(fog.reveal_visibility(&visible), Ok(fresh));
            assert_eq!(fog.count(), before + fresh);
            assert!(visible.cells().iter().all(|&c| fog.is_revealed(c)));
            assert_eq!(fog.reveal_visibility(&visible), Ok(0));
        }
    }

    #[test]
    fn test_the_wire_format_stays_small_and_survives_json() {
        let mut fog = Fog::new(200, 200).unwrap();

        fog.reveal_all();
        let json = serde_json::to_string(&fog.runs()).unwrap();
        let back: Vec<FogRun> = serde_json::from_str(&json).unwrap();

        assert_eq!(fog.runs().len(), 200);
        assert!(json.len() < 8_000, "{} bytes", json.len());
        assert_eq!(Fog::from_runs(200, 200, &back).unwrap(), fog);
    }
}
