/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** fog_bench.rs
 */

use api::{
    fog::Fog,
    grid::{MAX_DIMENSION, MapGrid, Point},
    vision::{SightMap, Visibility},
};
use shared::{MapCellEntry, MapEdge, MapEdgeEntry, MapEdgeOrientation};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

const ROUNDS: usize = 200;
const SEED: u64 = 42;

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

fn build_grid(rng: &mut Lcg, size: i32) -> MapGrid {
    let mut cells = Vec::new();
    let mut edges = Vec::new();

    for y in 0..size {
        for x in 0..size {
            if rng.next(100) < 1 {
                cells.push(MapCellEntry {
                    x,
                    y,
                    cell: shared::MapCell {
                        blocks_sight: true,
                        ..shared::MapCell::default()
                    },
                });
            }
            for orientation in [MapEdgeOrientation::Vertical, MapEdgeOrientation::Horizontal] {
                if rng.next(100) < 5 {
                    edges.push(MapEdgeEntry {
                        x,
                        y,
                        orientation,
                        edge: MapEdge::Wall,
                    });
                }
            }
        }
    }
    MapGrid::from_map_data(size, size, 70, &cells, &edges).expect("generated map is valid")
}

fn viewpoints(rng: &mut Lcg, size: i32, count: usize) -> Vec<Point> {
    (0..count)
        .map(|_| Point {
            x: rng.next(size as u64) as i32,
            y: rng.next(size as u64) as i32,
        })
        .collect()
}

fn combined(sight: &SightMap, points: &[Point]) -> Visibility {
    let mut all: Option<Visibility> = None;

    for &origin in points {
        let view = sight.visible_from(origin, None).expect("inside the map");

        match all.as_mut() {
            Some(total) => total.union_with(&view).expect("same map"),
            None => all = Some(view),
        }
    }
    all.expect("at least one viewpoint")
}

fn timed<T>(name: &str, mut work: impl FnMut() -> T) {
    let mut times = Vec::with_capacity(ROUNDS);

    for _ in 0..ROUNDS {
        let started = Instant::now();

        black_box(work());
        times.push(started.elapsed());
    }
    times.sort();
    let at = |percent: usize| times[(times.len() * percent / 100).min(times.len() - 1)];
    let show = |d: Duration| format!("{d:.2?}");

    println!(
        "{name:<46} median {:>9}  p99 {:>9}  max {:>9}",
        show(at(50)),
        show(at(99)),
        show(times[times.len() - 1])
    );
}

fn main() {
    let size = MAX_DIMENSION;
    let mut rng = Lcg(SEED);
    let grid = build_grid(&mut rng, size);
    let sight = SightMap::new(&grid);
    let one = viewpoints(&mut rng, size, 1);
    let party = viewpoints(&mut rng, size, 6);
    let maximum = viewpoints(&mut rng, size, 50);

    println!("{size}x{size} map (5 % walls, 1 % pillars), {ROUNDS} rounds, seed {SEED}");
    println!("Run with `cargo run --release -p api --example fog_bench`.\n");

    println!("Auto-reveal (line of sight + union + reveal):");
    timed("  1 viewpoint", || {
        let mut fog = Fog::new(size, size).unwrap();

        fog.reveal_visibility(&combined(&sight, &one)).unwrap()
    });
    timed("  6 viewpoints (a party)", || {
        let mut fog = Fog::new(size, size).unwrap();

        fog.reveal_visibility(&combined(&sight, &party)).unwrap()
    });
    timed("  50 viewpoints (request limit)", || {
        let mut fog = Fog::new(size, size).unwrap();

        fog.reveal_visibility(&combined(&sight, &maximum)).unwrap()
    });

    let mut half = Fog::new(size, size).unwrap();
    let mut checker = Fog::new(size, size).unwrap();
    let mut full = Fog::new(size, size).unwrap();

    half.reveal_visibility(&combined(&sight, &maximum)).unwrap();
    full.reveal_all();
    for y in 0..size {
        for x in 0..size {
            if (x + y) % 2 == 0 {
                checker.reveal_cell(Point { x, y }).unwrap();
            }
        }
    }
    println!("\nStorage format (runs):");
    for (name, fog) in [
        ("revealed by 50 viewpoints", &half),
        ("fully revealed", &full),
        ("checkerboard (worst case)", &checker),
    ] {
        let runs = fog.runs();
        let json = serde_json::to_string(&runs).unwrap();

        println!(
            "  {name:<28} {:>6} cells -> {:>6} runs, {:>7} bytes of JSON",
            fog.count(),
            runs.len(),
            json.len()
        );
        timed(&format!("    runs() for {name}"), || fog.runs());
        timed(&format!("    from_runs() for {name}"), || {
            Fog::from_runs(size, size, &runs).unwrap()
        });
        timed(&format!("    JSON round trip for {name}"), || {
            let text = serde_json::to_string(&runs).unwrap();

            serde_json::from_str::<Vec<shared::FogRun>>(&text).unwrap()
        });
    }
}
