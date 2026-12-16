/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

mod sight_map;
#[cfg(test)]
mod tests;

pub use sight_map::SightMap;

use crate::grid::Point;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VisionError {
    #[error("Cell ({}, {}) is outside the map", .0.x, .0.y)]
    OutOfBounds(Point),

    #[error("Visibility maps have different sizes: {0}x{1} and {2}x{3}")]
    SizeMismatch(i32, i32, i32, i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Visibility {
    width: i32,
    height: i32,
    visible: Vec<bool>,
}

impl Visibility {
    fn empty(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            visible: vec![false; width as usize * height as usize],
        }
    }

    fn index(&self, p: Point) -> usize {
        p.y as usize * self.width as usize + p.x as usize
    }

    fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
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
    pub fn contains(&self, p: Point) -> bool {
        self.in_bounds(p) && self.visible[self.index(p)]
    }

    #[must_use]
    pub fn count(&self) -> usize {
        self.visible.iter().filter(|&&seen| seen).count()
    }

    #[must_use]
    pub fn cells(&self) -> Vec<Point> {
        let mut cells = Vec::with_capacity(self.count());

        for y in 0..self.height {
            for x in 0..self.width {
                let p = Point { x, y };

                if self.visible[self.index(p)] {
                    cells.push(p);
                }
            }
        }
        cells
    }

    pub fn union_with(&mut self, other: &Visibility) -> Result<(), VisionError> {
        if self.width != other.width || self.height != other.height {
            return Err(VisionError::SizeMismatch(
                self.width,
                self.height,
                other.width,
                other.height,
            ));
        }
        for (seen, other_seen) in self.visible.iter_mut().zip(&other.visible) {
            *seen |= *other_seen;
        }
        Ok(())
    }
}
