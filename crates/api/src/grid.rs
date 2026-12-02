/*
 ** EPITECH PROJECT, 2026
 ** grid.rs
 ** File description:
 ** map grid - pure domain model (no database access)
 */

use shared::{MapCell, MapCellEntry};
use thiserror::Error;

pub const MAX_DIMENSION: i32 = 200;
pub const DEFAULT_GRID_SIZE: i32 = 70;
pub const MIN_GRID_SIZE: i32 = 10;
pub const MAX_GRID_SIZE: i32 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GridError {
    #[error("Invalid dimensions {0}x{1}: each side must be between 1 and {MAX_DIMENSION}")]
    InvalidDimensions(i32, i32),

    #[error("Invalid grid size {0}: must be between {MIN_GRID_SIZE} and {MAX_GRID_SIZE} pixels")]
    InvalidGridSize(i32),

    #[error("Cell ({}, {}) is outside the map", .0.x, .0.y)]
    OutOfBounds(Point),
}

pub fn validate_dimensions(width: i32, height: i32, grid_size: i32) -> Result<(), GridError> {
    let side_ok = |side: i32| (1..=MAX_DIMENSION).contains(&side);

    if !side_ok(width) || !side_ok(height) {
        return Err(GridError::InvalidDimensions(width, height));
    }
    if !(MIN_GRID_SIZE..=MAX_GRID_SIZE).contains(&grid_size) {
        return Err(GridError::InvalidGridSize(grid_size));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapGrid {
    width: i32,
    height: i32,
    grid_size: i32,
    cells: Vec<MapCell>,
}

impl MapGrid {
    pub fn new(width: i32, height: i32, grid_size: i32) -> Result<Self, GridError> {
        validate_dimensions(width, height, grid_size)?;
        Ok(Self {
            width,
            height,
            grid_size,
            cells: vec![MapCell::default(); width as usize * height as usize],
        })
    }

    pub fn from_entries(
        width: i32,
        height: i32,
        grid_size: i32,
        entries: &[MapCellEntry],
    ) -> Result<Self, GridError> {
        let mut grid = Self::new(width, height, grid_size)?;

        for entry in entries {
            grid.set_cell(
                Point {
                    x: entry.x,
                    y: entry.y,
                },
                entry.cell,
            )?;
        }
        Ok(grid)
    }

    #[must_use]
    pub fn to_entries(&self) -> Vec<MapCellEntry> {
        let mut entries = Vec::new();

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[self.index(Point { x, y })];

                if !cell.is_default() {
                    entries.push(MapCellEntry { x, y, cell });
                }
            }
        }
        entries
    }

    #[must_use]
    pub fn width(&self) -> i32 {
        self.width
    }

    #[must_use]
    pub fn height(&self) -> i32 {
        self.height
    }

    #[must_use]
    pub fn grid_size(&self) -> i32 {
        self.grid_size
    }

    #[must_use]
    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    fn index(&self, p: Point) -> usize {
        p.y as usize * self.width as usize + p.x as usize
    }

    #[must_use]
    pub fn cell(&self, p: Point) -> Option<MapCell> {
        self.in_bounds(p).then(|| self.cells[self.index(p)])
    }

    pub fn set_cell(&mut self, p: Point, cell: MapCell) -> Result<(), GridError> {
        if !self.in_bounds(p) {
            return Err(GridError::OutOfBounds(p));
        }
        let index = self.index(p);

        self.cells[index] = cell;
        Ok(())
    }

    #[must_use]
    pub fn neighbors(&self, p: Point, diagonals: bool) -> Vec<Point> {
        const ORTHOGONAL: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        const DIAGONAL: [(i32, i32); 4] = [(1, -1), (1, 1), (-1, 1), (-1, -1)];
        let diagonal: &[(i32, i32)] = if diagonals { &DIAGONAL } else { &[] };

        ORTHOGONAL
            .iter()
            .chain(diagonal)
            .map(|&(dx, dy)| Point {
                x: p.x + dx,
                y: p.y + dy,
            })
            .filter(|&q| self.in_bounds(q))
            .collect()
    }

    #[must_use]
    pub fn pixel_to_cell(&self, px: f64, py: f64) -> Option<Point> {
        if px < 0.0 || py < 0.0 {
            return None;
        }
        let size = f64::from(self.grid_size);
        let p = Point {
            x: (px / size) as i32,
            y: (py / size) as i32,
        };

        self.in_bounds(p).then_some(p)
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    fn wall() -> MapCell {
        MapCell {
            blocks_movement: true,
            blocks_sight: true,
            ..MapCell::default()
        }
    }

    #[test]
    fn test_rejects_invalid_dimensions() {
        assert_eq!(
            MapGrid::new(0, 5, 70),
            Err(GridError::InvalidDimensions(0, 5))
        );
        assert_eq!(
            MapGrid::new(5, MAX_DIMENSION + 1, 70),
            Err(GridError::InvalidDimensions(5, MAX_DIMENSION + 1))
        );
        assert_eq!(
            MapGrid::new(5, 5, MIN_GRID_SIZE - 1),
            Err(GridError::InvalidGridSize(MIN_GRID_SIZE - 1))
        );
    }

    #[test]
    fn test_bounds_are_checked() {
        let grid = MapGrid::new(3, 2, 70).unwrap();

        assert!(grid.in_bounds(p(2, 1)));
        assert!(!grid.in_bounds(p(3, 0)));
        assert!(!grid.in_bounds(p(-1, 0)));
        assert!(grid.cell(p(0, 2)).is_none());
    }

    #[test]
    fn test_cell_can_be_modified() {
        let mut grid = MapGrid::new(3, 3, 70).unwrap();

        grid.set_cell(p(1, 1), wall()).unwrap();
        assert_eq!(grid.cell(p(1, 1)), Some(wall()));
        assert_eq!(
            grid.set_cell(p(5, 5), wall()),
            Err(GridError::OutOfBounds(p(5, 5)))
        );
    }

    #[test]
    fn test_neighbors_in_corner_and_center() {
        let grid = MapGrid::new(3, 3, 70).unwrap();

        assert_eq!(grid.neighbors(p(0, 0), false).len(), 2);
        assert_eq!(grid.neighbors(p(0, 0), true).len(), 3);
        assert_eq!(grid.neighbors(p(1, 1), false).len(), 4);
        assert_eq!(grid.neighbors(p(1, 1), true).len(), 8);
    }

    #[test]
    fn test_pixel_to_cell_uses_grid_size() {
        let grid = MapGrid::new(10, 10, 70).unwrap();

        assert_eq!(grid.pixel_to_cell(0.0, 0.0), Some(p(0, 0)));
        assert_eq!(grid.pixel_to_cell(139.9, 70.0), Some(p(1, 1)));
        assert_eq!(grid.pixel_to_cell(700.0, 0.0), None);
        assert_eq!(grid.pixel_to_cell(-1.0, 5.0), None);
    }

    #[test]
    fn test_entries_round_trip_and_stay_sparse() {
        let mut grid = MapGrid::new(4, 3, 70).unwrap();

        grid.set_cell(p(2, 1), wall()).unwrap();
        let entries = grid.to_entries();

        assert_eq!(entries.len(), 1);
        assert_eq!(MapGrid::from_entries(4, 3, 70, &entries).unwrap(), grid);
    }

    #[test]
    fn test_entries_outside_the_map_are_rejected() {
        let entries = [MapCellEntry {
            x: 9,
            y: 0,
            cell: wall(),
        }];

        assert_eq!(
            MapGrid::from_entries(4, 3, 70, &entries),
            Err(GridError::OutOfBounds(p(9, 0)))
        );
    }

    #[test]
    fn test_last_duplicate_entry_wins() {
        let entries = [
            MapCellEntry {
                x: 0,
                y: 0,
                cell: wall(),
            },
            MapCellEntry {
                x: 0,
                y: 0,
                cell: MapCell::default(),
            },
        ];
        let grid = MapGrid::from_entries(2, 2, 70, &entries).unwrap();

        assert!(grid.to_entries().is_empty());
    }
}
