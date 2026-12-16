/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** tests.rs
 */

use super::{SightMap, Visibility, VisionError};
use crate::grid::{MapGrid, Point};
use shared::{DoorState, MapCell, MapCellEntry, MapEdge, MapEdgeEntry, MapEdgeOrientation};

fn p(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn vertical(x: i32, y: i32, edge: MapEdge) -> MapEdgeEntry {
    MapEdgeEntry {
        x,
        y,
        orientation: MapEdgeOrientation::Vertical,
        edge,
    }
}

fn horizontal(x: i32, y: i32, edge: MapEdge) -> MapEdgeEntry {
    MapEdgeEntry {
        x,
        y,
        orientation: MapEdgeOrientation::Horizontal,
        edge,
    }
}

fn door(state: DoorState) -> MapEdge {
    MapEdge::Door { state }
}

fn pillar(x: i32, y: i32) -> MapCellEntry {
    MapCellEntry {
        x,
        y,
        cell: MapCell {
            blocks_sight: true,
            ..MapCell::default()
        },
    }
}

fn sight(width: i32, height: i32, cells: &[MapCellEntry], edges: &[MapEdgeEntry]) -> SightMap {
    SightMap::new(&MapGrid::from_map_data(width, height, 70, cells, edges).unwrap())
}

fn seen(map: &SightMap, from: Point) -> Visibility {
    map.visible_from(from, None).unwrap()
}

#[test]
fn test_open_map_is_fully_visible_from_any_cell() {
    let map = sight(7, 5, &[], &[]);

    for y in 0..5 {
        for x in 0..7 {
            assert_eq!(seen(&map, p(x, y)).count(), 35, "from ({x}, {y})");
        }
    }
}

#[test]
fn test_origin_is_always_visible() {
    let map = sight(3, 3, &[pillar(1, 1)], &[]);

    assert!(seen(&map, p(1, 1)).contains(p(1, 1)));
    assert!(seen(&map, p(0, 0)).contains(p(0, 0)));
}

#[test]
fn test_origin_outside_the_map_is_rejected() {
    let map = sight(3, 3, &[], &[]);

    assert_eq!(
        map.visible_from(p(3, 0), None),
        Err(VisionError::OutOfBounds(p(3, 0)))
    );
    assert_eq!(
        map.can_see(p(-1, 0), p(0, 0), None),
        Err(VisionError::OutOfBounds(p(-1, 0)))
    );
}

#[test]
fn test_wall_hides_the_cells_behind_it() {
    let map = sight(5, 1, &[], &[vertical(2, 0, MapEdge::Wall)]);
    let visible = seen(&map, p(0, 0));

    assert!(visible.contains(p(0, 0)) && visible.contains(p(1, 0)));
    assert!(!visible.contains(p(2, 0)));
    assert!(!visible.contains(p(3, 0)));
    assert!(!visible.contains(p(4, 0)));
}

#[test]
fn test_closed_door_blocks_and_open_door_lets_sight_through() {
    let closed = sight(5, 1, &[], &[vertical(2, 0, door(DoorState::Closed))]);
    let open = sight(5, 1, &[], &[vertical(2, 0, door(DoorState::Open))]);

    assert_eq!(seen(&closed, p(0, 0)).count(), 2);
    assert_eq!(seen(&open, p(0, 0)).count(), 5);
}

#[test]
fn test_door_state_change_updates_the_view() {
    let walls = [vertical(2, 0, door(DoorState::Closed))];
    let before = sight(5, 1, &[], &walls);
    let after = sight(5, 1, &[], &[vertical(2, 0, door(DoorState::Open))]);

    assert!(!before.can_see(p(0, 0), p(4, 0), None).unwrap());
    assert!(after.can_see(p(0, 0), p(4, 0), None).unwrap());
}

#[test]
fn test_blocking_cell_is_seen_but_hides_what_is_behind_it() {
    let map = sight(5, 1, &[pillar(2, 0)], &[]);
    let visible = seen(&map, p(0, 0));

    assert!(visible.contains(p(1, 0)));
    assert!(visible.contains(p(2, 0)));
    assert!(!visible.contains(p(3, 0)));
    assert!(!visible.contains(p(4, 0)));
}

#[test]
fn test_pillar_in_open_room_leaves_the_sides_visible() {
    let map = sight(5, 5, &[pillar(2, 2)], &[]);
    let visible = seen(&map, p(0, 2));

    assert!(visible.contains(p(2, 2)));
    assert!(!visible.contains(p(4, 2)));
    assert!(visible.contains(p(4, 0)));
    assert!(visible.contains(p(4, 4)));
    assert!(visible.contains(p(2, 0)));
}

#[test]
fn test_corridor_is_visible_end_to_end() {
    let mut edges = Vec::new();
    for x in 0..6 {
        edges.push(horizontal(x, 1, MapEdge::Wall));
        edges.push(horizontal(x, 2, MapEdge::Wall));
    }
    let map = sight(6, 3, &[], &edges);
    let visible = seen(&map, p(0, 1));

    assert!((0..6).all(|x| visible.contains(p(x, 1))));
    assert!((0..6).all(|x| !visible.contains(p(x, 0))));
    assert!((0..6).all(|x| !visible.contains(p(x, 2))));
}

#[test]
fn test_room_with_one_doorway_shows_only_what_the_gap_allows() {
    let mut edges = Vec::new();
    for y in 0..5 {
        if y != 2 {
            edges.push(vertical(2, y, MapEdge::Wall));
        }
    }
    let map = sight(5, 5, &[], &edges);
    let visible = seen(&map, p(0, 2));

    assert!(visible.contains(p(1, 2)));
    assert!(visible.contains(p(2, 2)));
    assert!(visible.contains(p(4, 2)));
    assert!(!visible.contains(p(2, 0)));
    assert!(!visible.contains(p(2, 4)));
}

#[test]
fn test_sight_does_not_slip_diagonally_between_two_walls() {
    let edges = [
        vertical(1, 0, MapEdge::Wall),
        horizontal(0, 1, MapEdge::Wall),
    ];
    let map = sight(2, 2, &[], &edges);
    let visible = seen(&map, p(0, 0));

    assert!(!visible.contains(p(1, 0)));
    assert!(!visible.contains(p(0, 1)));
    assert!(!visible.contains(p(1, 1)));
}

#[test]
fn test_sight_is_blocked_through_the_end_of_a_wall() {
    let map = sight(3, 3, &[], &[vertical(1, 0, MapEdge::Wall)]);
    let visible = seen(&map, p(0, 0));

    assert!(visible.contains(p(0, 1)));
    assert!(visible.contains(p(0, 2)));
    assert!(!visible.contains(p(1, 0)));
    assert!(!visible.contains(p(2, 0)));
    assert!(!visible.contains(p(1, 1)));
}

#[test]
fn test_max_distance_is_measured_in_cells_with_diagonals_as_one_step() {
    let map = sight(9, 9, &[], &[]);
    let center = p(4, 4);

    assert_eq!(map.visible_from(center, Some(0)).unwrap().count(), 1);
    assert_eq!(map.visible_from(center, Some(1)).unwrap().count(), 9);
    assert_eq!(map.visible_from(center, Some(2)).unwrap().count(), 25);
    assert_eq!(map.visible_from(center, None).unwrap().count(), 81);
    assert!(!map.can_see(center, p(7, 4), Some(2)).unwrap());
    assert!(map.can_see(center, p(6, 6), Some(2)).unwrap());
}

#[test]
fn test_max_distance_larger_than_the_map_matches_unlimited() {
    let edges = [vertical(2, 0, MapEdge::Wall)];
    let map = sight(5, 3, &[pillar(3, 1)], &edges);

    assert_eq!(
        map.visible_from(p(0, 1), Some(500)).unwrap(),
        map.visible_from(p(0, 1), None).unwrap()
    );
}

#[test]
fn test_union_combines_several_viewpoints() {
    let map = sight(5, 1, &[], &[vertical(2, 0, MapEdge::Wall)]);
    let mut party = seen(&map, p(0, 0));

    assert_eq!(party.count(), 2);
    party.union_with(&seen(&map, p(4, 0))).unwrap();
    assert_eq!(party.count(), 5);
    assert_eq!(party.cells().len(), 5);
}

#[test]
fn test_union_rejects_maps_of_different_sizes() {
    let mut small = seen(&sight(2, 2, &[], &[]), p(0, 0));
    let large = seen(&sight(3, 3, &[], &[]), p(0, 0));

    assert_eq!(
        small.union_with(&large),
        Err(VisionError::SizeMismatch(2, 2, 3, 3))
    );
}

#[test]
fn test_cells_outside_the_map_are_never_visible() {
    let visible = seen(&sight(3, 3, &[], &[]), p(1, 1));

    assert!(!visible.contains(p(-1, 0)));
    assert!(!visible.contains(p(3, 0)));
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

fn random_grid(seed: u64, size: i32) -> (MapGrid, Vec<Point>) {
    let mut rng = Lcg(seed);
    let mut cells = Vec::new();
    let mut edges = Vec::new();
    let mut floor = Vec::new();

    for y in 0..size {
        for x in 0..size {
            if rng.next(100) < 6 {
                cells.push(pillar(x, y));
            } else {
                floor.push(p(x, y));
            }
            match rng.next(100) {
                0..=14 => edges.push(vertical(x, y, MapEdge::Wall)),
                15..=18 => edges.push(vertical(x, y, door(DoorState::Closed))),
                19..=21 => edges.push(vertical(x, y, door(DoorState::Open))),
                _ => {}
            }
            match rng.next(100) {
                0..=14 => edges.push(horizontal(x, y, MapEdge::Wall)),
                15..=18 => edges.push(horizontal(x, y, door(DoorState::Closed))),
                19..=21 => edges.push(horizontal(x, y, door(DoorState::Open))),
                _ => {}
            }
        }
    }
    let grid = MapGrid::from_map_data(size, size, 70, &cells, &edges).unwrap();

    (grid, floor)
}

#[test]
fn test_visibility_is_symmetric_on_random_maps() {
    for seed in 0..40 {
        let (grid, floor) = random_grid(seed, 10);
        let map = SightMap::new(&grid);
        let views: Vec<Visibility> = floor.iter().map(|&from| seen(&map, from)).collect();

        for (i, &a) in floor.iter().enumerate() {
            for (j, &b) in floor.iter().enumerate() {
                assert_eq!(
                    views[i].contains(b),
                    views[j].contains(a),
                    "seed {seed}: ({}, {}) and ({}, {}) disagree",
                    a.x,
                    a.y,
                    b.x,
                    b.y
                );
            }
        }
    }
}

#[test]
fn test_a_neighbour_with_a_clear_edge_between_is_always_visible() {
    for seed in 0..20 {
        let (grid, floor) = random_grid(seed, 8);
        let map = SightMap::new(&grid);

        for &a in &floor {
            let visible = seen(&map, a);

            assert!(visible.contains(a));
            for b in grid.neighbors(a, false) {
                if floor.contains(&b) && !grid.sight_blocked_between(a, b) {
                    assert!(
                        visible.contains(b),
                        "seed {seed}: ({}, {}) should see its neighbour ({}, {})",
                        a.x,
                        a.y,
                        b.x,
                        b.y
                    );
                }
            }
        }
    }
}
