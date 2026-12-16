/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** sight_map.rs
 */

use super::{Visibility, VisionError};
use crate::grid::{MapGrid, Point};

#[derive(Debug, Clone, Copy)]
struct Slope {
    num: i64,
    den: i64,
}

impl Slope {
    fn of_tile(depth: i64, col: i64) -> Self {
        Self {
            num: 2 * col - 1,
            den: 2 * depth,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Row {
    depth: i64,
    start: Slope,
    end: Slope,
}

fn round_ties_up(depth: i64, slope: Slope) -> i64 {
    (2 * depth * slope.num + slope.den).div_euclid(2 * slope.den)
}

fn round_ties_down(depth: i64, slope: Slope) -> i64 {
    -(-(2 * depth * slope.num - slope.den)).div_euclid(2 * slope.den)
}

fn is_symmetric(row: Row, start: Slope, col: i64) -> bool {
    col * start.den >= row.depth * start.num && col * row.end.den <= row.depth * row.end.num
}

#[derive(Debug, Clone, Copy)]
enum Quadrant {
    North,
    East,
    South,
    West,
}

const QUADRANTS: [Quadrant; 4] = [
    Quadrant::North,
    Quadrant::East,
    Quadrant::South,
    Quadrant::West,
];

impl Quadrant {
    fn transform(self, origin: (i64, i64), depth: i64, col: i64) -> (i64, i64) {
        let (ox, oy) = origin;

        match self {
            Quadrant::North => (ox + col, oy - depth),
            Quadrant::South => (ox + col, oy + depth),
            Quadrant::East => (ox + depth, oy + col),
            Quadrant::West => (ox - depth, oy + col),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SightMap {
    width: i32,
    height: i32,
    samples_wide: i64,
    samples_high: i64,
    opaque: Vec<bool>,
    blocking_cells: Vec<bool>,
}

impl SightMap {
    #[must_use]
    pub fn new(grid: &MapGrid) -> Self {
        let (width, height) = (grid.width(), grid.height());
        let samples_wide = 2 * i64::from(width) + 1;
        let samples_high = 2 * i64::from(height) + 1;
        let mut map = Self {
            width,
            height,
            samples_wide,
            samples_high,
            opaque: vec![false; samples_wide as usize * samples_high as usize],
            blocking_cells: vec![false; width as usize * height as usize],
        };

        for y in 0..height {
            for x in 0..width {
                map.add_cell(grid, Point { x, y });
            }
        }
        map.close_corners();
        map
    }

    fn sample_index(&self, x: i64, y: i64) -> usize {
        (y * self.samples_wide + x) as usize
    }

    fn set_opaque(&mut self, x: i64, y: i64) {
        let index = self.sample_index(x, y);

        self.opaque[index] = true;
    }

    fn is_opaque(&self, x: i64, y: i64) -> bool {
        if x < 0 || y < 0 || x >= self.samples_wide || y >= self.samples_high {
            return true;
        }
        self.opaque[self.sample_index(x, y)]
    }

    fn add_cell(&mut self, grid: &MapGrid, p: Point) {
        let (x, y) = (i64::from(p.x), i64::from(p.y));

        if grid.cell(p).is_some_and(|cell| cell.blocks_sight) {
            self.blocking_cells[p.y as usize * self.width as usize + p.x as usize] = true;
            for dy in 0..=2 {
                for dx in 0..=2 {
                    if (dx, dy) != (1, 1) {
                        self.set_opaque(2 * x + dx, 2 * y + dy);
                    }
                }
            }
        }
        let right = Point { x: p.x + 1, y: p.y };
        let below = Point { x: p.x, y: p.y + 1 };

        if grid.sight_blocked_between(p, right) {
            self.set_opaque(2 * (x + 1), 2 * y + 1);
        }
        if grid.sight_blocked_between(p, below) {
            self.set_opaque(2 * x + 1, 2 * (y + 1));
        }
    }

    fn close_corners(&mut self) {
        for j in 0..=i64::from(self.height) {
            for i in 0..=i64::from(self.width) {
                let (cx, cy) = (2 * i, 2 * j);
                let touches_edge = [(cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)]
                    .iter()
                    .any(|&(sx, sy)| {
                        sx >= 0
                            && sy >= 0
                            && sx < self.samples_wide
                            && sy < self.samples_high
                            && self.opaque[self.sample_index(sx, sy)]
                    });

                if touches_edge {
                    self.set_opaque(cx, cy);
                }
            }
        }
    }

    pub fn visible_from(
        &self,
        origin: Point,
        max_distance: Option<u32>,
    ) -> Result<Visibility, VisionError> {
        if origin.x < 0 || origin.y < 0 || origin.x >= self.width || origin.y >= self.height {
            return Err(VisionError::OutOfBounds(origin));
        }
        let center = (2 * i64::from(origin.x) + 1, 2 * i64::from(origin.y) + 1);
        let max_depth = max_distance.map_or(i64::MAX, |d| 2 * i64::from(d));
        let mut lit = vec![false; self.opaque.len()];

        lit[self.sample_index(center.0, center.1)] = true;
        for quadrant in QUADRANTS {
            let first = Row {
                depth: 1,
                start: Slope { num: -1, den: 1 },
                end: Slope { num: 1, den: 1 },
            };

            self.scan(quadrant, center, first, max_depth, &mut lit);
        }
        Ok(self.visible_cells(origin, max_distance, &lit))
    }

    pub fn can_see(
        &self,
        from: Point,
        to: Point,
        max_distance: Option<u32>,
    ) -> Result<bool, VisionError> {
        Ok(self.visible_from(from, max_distance)?.contains(to))
    }

    fn scan(
        &self,
        quadrant: Quadrant,
        origin: (i64, i64),
        row: Row,
        max_depth: i64,
        lit: &mut [bool],
    ) {
        if row.depth > max_depth {
            return;
        }
        let mut start = row.start;
        let mut previous_was_wall: Option<bool> = None;

        for col in round_ties_up(row.depth, row.start)..=round_ties_down(row.depth, row.end) {
            let (x, y) = quadrant.transform(origin, row.depth, col);
            let is_wall = self.is_opaque(x, y);

            if (is_wall || is_symmetric(row, start, col))
                && x >= 0
                && y >= 0
                && x < self.samples_wide
                && y < self.samples_high
            {
                lit[self.sample_index(x, y)] = true;
            }
            if previous_was_wall == Some(true) && !is_wall {
                start = Slope::of_tile(row.depth, col);
            }
            if previous_was_wall == Some(false) && is_wall {
                let next = Row {
                    depth: row.depth + 1,
                    start,
                    end: Slope::of_tile(row.depth, col),
                };

                self.scan(quadrant, origin, next, max_depth, lit);
            }
            previous_was_wall = Some(is_wall);
        }
        if previous_was_wall == Some(false) {
            let next = Row {
                depth: row.depth + 1,
                start,
                end: row.end,
            };

            self.scan(quadrant, origin, next, max_depth, lit);
        }
    }

    fn visible_cells(&self, origin: Point, max_distance: Option<u32>, lit: &[bool]) -> Visibility {
        let mut visibility = Visibility::empty(self.width, self.height);

        for y in 0..self.height {
            for x in 0..self.width {
                let p = Point { x, y };
                let distance = (x - origin.x).abs().max((y - origin.y).abs()) as u32;

                if max_distance.is_some_and(|max| distance > max) {
                    continue;
                }
                let (sx, sy) = (2 * i64::from(x) + 1, 2 * i64::from(y) + 1);
                let seen = lit[self.sample_index(sx, sy)]
                    || (self.blocking_cells[visibility.index(p)]
                        && [(sx - 1, sy), (sx + 1, sy), (sx, sy - 1), (sx, sy + 1)]
                            .iter()
                            .any(|&(ex, ey)| lit[self.sample_index(ex, ey)]));

                if seen {
                    let index = visibility.index(p);

                    visibility.visible[index] = true;
                }
            }
        }
        visibility
    }
}
