/*
 ** EPITECH PROJECT, 2026
 ** placement.rs
 ** File description:
 ** finds free squares around a point to drop the pawns of an encounter
 */

use std::collections::{HashSet, VecDeque};

use thiserror::Error;

use crate::grid::{MapGrid, Point};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum PlacementError {
    #[error("The starting square ({0}, {1}) is outside the map or blocked")]
    BlockedOrigin(i32, i32),

    #[error("Not enough free room around the starting square for {0} more pawns")]
    NotEnoughRoom(usize),
}

/// Side of the square a creature of this SRD size covers, in cells.
pub fn footprint(size: &str) -> i16 {
    match size.to_ascii_lowercase().as_str() {
        "large" => 2,
        "huge" => 3,
        "gargantuan" => 4,
        _ => 1,
    }
}

/// Cells a creature can reach from `origin`, nearest first, without crossing walls,
/// closed doors or blocking cells.
fn reachable(grid: &MapGrid, origin: Point) -> Vec<Point> {
    let mut seen = HashSet::from([origin]);
    let mut queue = VecDeque::from([origin]);
    let mut order = Vec::new();

    while let Some(p) = queue.pop_front() {
        order.push(p);
        for q in grid.neighbors(p, false) {
            let open = grid.cell(q).is_some_and(|cell| !cell.blocks_movement);

            if open && !grid.movement_blocked_between(p, q) && seen.insert(q) {
                queue.push_back(q);
            }
        }
    }
    order
}

/// Whether a `size` x `size` square with its top-left corner at `corner` can hold a pawn.
fn fits(
    grid: &MapGrid,
    reachable: &HashSet<Point>,
    occupied: &HashSet<Point>,
    corner: Point,
    size: i32,
) -> bool {
    let cells = (0..size).flat_map(|dy| {
        (0..size).map(move |dx| Point {
            x: corner.x + dx,
            y: corner.y + dy,
        })
    });

    for p in cells {
        if !reachable.contains(&p) || occupied.contains(&p) {
            return false;
        }
        let right = Point { x: p.x + 1, y: p.y };
        let below = Point { x: p.x, y: p.y + 1 };

        // A wall running through the square would split the creature.
        if (p.x + 1 < corner.x + size && grid.movement_blocked_between(p, right))
            || (p.y + 1 < corner.y + size && grid.movement_blocked_between(p, below))
        {
            return false;
        }
    }
    true
}

/// Top-left corners for pawns of the given `sizes`, in the same order, as close to `origin`
/// as the map allows. `occupied` holds the cells already covered by other pawns.
pub fn place(
    grid: &MapGrid,
    occupied: &HashSet<Point>,
    origin: Point,
    sizes: &[i16],
) -> Result<Vec<Point>, PlacementError> {
    if !grid.cell(origin).is_some_and(|cell| !cell.blocks_movement) {
        return Err(PlacementError::BlockedOrigin(origin.x, origin.y));
    }
    let order = reachable(grid, origin);
    let reachable_set: HashSet<Point> = order.iter().copied().collect();
    let mut occupied = occupied.clone();
    let mut placed = vec![None; sizes.len()];
    // Biggest creatures first, so small ones fill the gaps around them.
    let mut by_size: Vec<usize> = (0..sizes.len()).collect();
    // A corner rejected for a size stays rejected, as cells only get taken.
    let mut cursor = [0usize; 5];

    by_size.sort_by_key(|&i| std::cmp::Reverse(sizes[i]));
    for (done, &i) in by_size.iter().enumerate() {
        let size = sizes[i].clamp(1, 4);
        let start = &mut cursor[size as usize];
        let found = order[*start..]
            .iter()
            .position(|&corner| fits(grid, &reachable_set, &occupied, corner, i32::from(size)))
            .map(|offset| *start + offset);
        let Some(index) = found else {
            return Err(PlacementError::NotEnoughRoom(sizes.len() - done));
        };
        let corner = order[index];

        *start = index + 1;
        for dy in 0..i32::from(size) {
            for dx in 0..i32::from(size) {
                occupied.insert(Point {
                    x: corner.x + dx,
                    y: corner.y + dy,
                });
            }
        }
        placed[i] = Some(corner);
    }
    Ok(placed.into_iter().flatten().collect())
}

/// Cells covered by a pawn of `size` at (`x`, `y`).
pub fn covered(x: i32, y: i32, size: i16) -> impl Iterator<Item = Point> {
    let size = i32::from(size.max(1));

    (0..size).flat_map(move |dy| {
        (0..size).map(move |dx| Point {
            x: x + dx,
            y: y + dy,
        })
    })
}

// Unit Tests
#[cfg(test)]
mod tests {
    use shared::{MapCell, MapCellEntry, MapEdge, MapEdgeEntry, MapEdgeOrientation};

    use super::*;

    fn grid(width: i32, height: i32) -> MapGrid {
        MapGrid::new(width, height, 70).unwrap()
    }

    fn at(x: i32, y: i32) -> Point {
        Point { x, y }
    }

    #[test]
    fn test_footprint_follows_the_srd_sizes() {
        assert_eq!(footprint("Tiny"), 1);
        assert_eq!(footprint("medium"), 1);
        assert_eq!(footprint("Large"), 2);
        assert_eq!(footprint("HUGE"), 3);
        assert_eq!(footprint("Gargantuan"), 4);
    }

    #[test]
    fn test_first_pawn_goes_on_the_origin() {
        let placed = place(&grid(5, 5), &HashSet::new(), at(2, 2), &[1]).unwrap();

        assert_eq!(placed, [at(2, 2)]);
    }

    #[test]
    fn test_pawns_do_not_overlap_and_stay_close() {
        let placed = place(&grid(10, 10), &HashSet::new(), at(5, 5), &[1; 5]).unwrap();
        let unique: HashSet<Point> = placed.iter().copied().collect();

        assert_eq!(unique.len(), 5);
        for p in &placed {
            assert!((p.x - 5).abs() + (p.y - 5).abs() <= 2, "{p:?} is too far");
        }
    }

    #[test]
    fn test_large_pawns_do_not_overlap_small_ones() {
        let sizes = [1, 2, 1, 3];
        let placed = place(&grid(12, 12), &HashSet::new(), at(6, 6), &sizes).unwrap();
        let mut cells = HashSet::new();

        for (corner, &size) in placed.iter().zip(&sizes) {
            for p in covered(corner.x, corner.y, size) {
                assert!(p.x < 12 && p.y < 12, "{p:?} is outside the map");
                assert!(cells.insert(p), "{p:?} is covered twice");
            }
        }
    }

    #[test]
    fn test_occupied_cells_are_avoided() {
        let occupied = HashSet::from([at(2, 2)]);
        let placed = place(&grid(5, 5), &occupied, at(2, 2), &[1]).unwrap();

        assert_ne!(placed[0], at(2, 2));
    }

    #[test]
    fn test_pawns_never_cross_walls() {
        // A vertical wall along x = 2 splits the map; only the left part is reachable.
        let walls: Vec<MapEdgeEntry> = (0..4)
            .map(|y| MapEdgeEntry {
                x: 2,
                y,
                orientation: MapEdgeOrientation::Vertical,
                edge: MapEdge::Wall,
            })
            .collect();
        let grid = MapGrid::from_map_data(4, 4, 70, &[], &walls).unwrap();
        let placed = place(&grid, &HashSet::new(), at(0, 0), &[1; 8]).unwrap();

        assert!(placed.iter().all(|p| p.x < 2));
        assert_eq!(
            place(&grid, &HashSet::new(), at(0, 0), &[1; 9]),
            Err(PlacementError::NotEnoughRoom(1))
        );
    }

    #[test]
    fn test_blocking_cells_are_skipped() {
        let cells = [MapCellEntry {
            x: 1,
            y: 0,
            cell: MapCell {
                blocks_movement: true,
                ..MapCell::default()
            },
        }];
        let grid = MapGrid::from_map_data(3, 1, 70, &cells, &[]).unwrap();

        assert_eq!(
            place(&grid, &HashSet::new(), at(0, 0), &[1, 1]),
            Err(PlacementError::NotEnoughRoom(1))
        );
        assert_eq!(
            place(&grid, &HashSet::new(), at(1, 0), &[1]),
            Err(PlacementError::BlockedOrigin(1, 0))
        );
    }

    #[test]
    fn test_origin_outside_the_map_is_rejected() {
        assert_eq!(
            place(&grid(3, 3), &HashSet::new(), at(3, 0), &[1]),
            Err(PlacementError::BlockedOrigin(3, 0))
        );
    }

    #[test]
    fn test_too_big_for_the_map() {
        assert_eq!(
            place(&grid(3, 3), &HashSet::new(), at(0, 0), &[4]),
            Err(PlacementError::NotEnoughRoom(1))
        );
    }
}
