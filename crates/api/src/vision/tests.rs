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

fn draw(map_pillars: &[Point], visible: &Visibility) -> Vec<String> {
    (0..visible.height())
        .map(|y| {
            (0..visible.width())
                .map(
                    |x| match (visible.contains(p(x, y)), map_pillars.contains(&p(x, y))) {
                        (true, true) => '#',
                        (true, false) => '.',
                        (false, _) => '?',
                    },
                )
                .collect()
        })
        .collect()
}

#[test]
fn test_golden_pillar_casts_a_shadow_in_an_open_room() {
    let pillars = [p(3, 2)];
    let map = sight(7, 5, &[pillar(3, 2)], &[]);
    let visible = seen(&map, p(0, 2));

    assert_eq!(
        draw(&pillars, &visible),
        [".......", "....???", "...#???", "....???", ".......",]
    );
}

#[test]
fn test_golden_room_with_a_doorway_shows_a_cone_through_the_gap() {
    let wall: Vec<MapEdgeEntry> = (0..7)
        .filter(|&x| x != 3)
        .map(|x| horizontal(x, 3, MapEdge::Wall))
        .collect();
    let map = sight(7, 6, &[], &wall);
    let visible = seen(&map, p(3, 0));

    assert_eq!(
        draw(&[], &visible),
        [
            ".......", ".......", ".......", "???.???", "???.???", "???.???",
        ]
    );
}

fn random_parts(seed: u64, size: i32) -> (Vec<MapCellEntry>, Vec<MapEdgeEntry>, Vec<Point>) {
    let mut rng = Lcg(seed);
    let (mut cells, mut edges, mut floor) = (Vec::new(), Vec::new(), Vec::new());

    for y in 0..size {
        for x in 0..size {
            if rng.next(100) < 6 {
                cells.push(pillar(x, y));
            } else {
                floor.push(p(x, y));
            }
            if rng.next(100) < 15 {
                edges.push(vertical(x, y, MapEdge::Wall));
            }
            if rng.next(100) < 15 {
                edges.push(horizontal(x, y, MapEdge::Wall));
            }
        }
    }
    (cells, edges, floor)
}

fn chebyshev(a: Point, b: Point) -> u32 {
    a.x.abs_diff(b.x).max(a.y.abs_diff(b.y))
}

#[test]
fn test_a_larger_vision_radius_never_shows_less_and_respects_the_radius() {
    for seed in 0..20 {
        let (cells, edges, floor) = random_parts(seed, 12);
        let map = sight(12, 12, &cells, &edges);

        for &from in floor.iter().step_by(7) {
            let unlimited = seen(&map, from);
            let mut previous = map.visible_from(from, Some(0)).unwrap();

            assert_eq!(previous.cells(), [from]);
            for radius in 1..=13 {
                let current = map.visible_from(from, Some(radius)).unwrap();

                assert!(
                    current
                        .cells()
                        .iter()
                        .all(|&c| chebyshev(from, c) <= radius),
                    "seed {seed}: a cell is beyond radius {radius}"
                );
                assert!(previous.cells().iter().all(|&c| current.contains(c)));
                assert!(current.cells().iter().all(|&c| unlimited.contains(c)));
                previous = current;
            }
            assert_eq!(previous, unlimited);
        }
    }
}

#[test]
fn test_every_cell_seen_with_a_radius_is_seen_without_one() {
    for seed in 0..20 {
        let (cells, edges, floor) = random_parts(seed, 10);
        let map = sight(10, 10, &cells, &edges);

        for &from in &floor {
            let limited = map.visible_from(from, Some(4)).unwrap();
            let unlimited = seen(&map, from);

            for &c in &floor {
                if chebyshev(from, c) <= 4 {
                    assert_eq!(limited.contains(c), unlimited.contains(c), "seed {seed}");
                }
            }
        }
    }
}

#[test]
fn test_the_union_of_viewpoints_does_not_depend_on_their_order() {
    for seed in 0..20 {
        let (cells, edges, floor) = random_parts(seed, 10);
        let map = sight(10, 10, &cells, &edges);
        let views: Vec<Visibility> = floor.iter().take(6).map(|&f| seen(&map, f)).collect();
        let mut forward = views[0].clone();
        let mut backward = views[views.len() - 1].clone();

        for v in &views[1..] {
            forward.union_with(v).unwrap();
        }
        for v in views[..views.len() - 1].iter().rev() {
            backward.union_with(v).unwrap();
        }
        assert_eq!(forward, backward);
        assert_eq!(forward.count(), forward.cells().len());
    }
}

#[test]
fn test_the_same_map_always_gives_the_same_view() {
    let (cells, edges, floor) = random_parts(7, 15);
    let first = sight(15, 15, &cells, &edges);
    let second = sight(15, 15, &cells, &edges);

    for &from in &floor {
        assert_eq!(seen(&first, from), seen(&second, from));
        assert_eq!(seen(&first, from), seen(&first, from));
    }
}

#[test]
fn test_a_door_only_adds_cells_when_it_opens() {
    for seed in 0..30 {
        let (cells, mut edges, floor) = random_parts(seed, 10);
        let door_at = vertical(5, 5, door(DoorState::Closed));

        edges.retain(|e| !(e.x == 5 && e.y == 5 && e.orientation == MapEdgeOrientation::Vertical));
        let mut with_closed = edges.clone();

        with_closed.push(door_at);
        let mut with_open = edges;

        with_open.push(vertical(5, 5, door(DoorState::Open)));
        let closed = sight(10, 10, &cells, &with_closed);
        let open = sight(10, 10, &cells, &with_open);

        for &from in &floor {
            let (before, after) = (seen(&closed, from), seen(&open, from));

            assert!(
                before.cells().iter().all(|&c| after.contains(c)),
                "seed {seed}: opening a door hid a cell"
            );
        }
    }
}

#[test]
fn test_a_full_size_map_stays_within_a_generous_time_budget() {
    let (cells, edges, floor) = random_parts(1, 200);
    let started = std::time::Instant::now();
    let map = sight(200, 200, &cells, &edges);

    for &from in floor.iter().step_by(floor.len() / 30) {
        assert!(seen(&map, from).count() >= 1);
    }
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "took {:?}",
        started.elapsed()
    );
}
