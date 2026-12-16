/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** los_bench.rs
 */

use api::{
    grid::{MAX_DIMENSION, MapGrid, Point},
    vision::SightMap,
};
use shared::{MapCellEntry, MapEdge, MapEdgeEntry, MapEdgeOrientation};
use std::time::{Duration, Instant};

const VIEWPOINTS: usize = 300;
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

fn build_grid(rng: &mut Lcg, size: i32, wall_percent: u64, pillar_percent: u64) -> MapGrid {
    let mut cells = Vec::new();
    let mut edges = Vec::new();

    for y in 0..size {
        for x in 0..size {
            if rng.next(100) < pillar_percent {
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
                if rng.next(100) < wall_percent {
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

fn percentile(sorted: &[Duration], percent: usize) -> Duration {
    sorted[(sorted.len() * percent / 100).min(sorted.len() - 1)]
}

fn measure(name: &str, grid: &MapGrid, rng: &mut Lcg, max_distance: Option<u32>) {
    let started = Instant::now();
    let map = SightMap::new(grid);
    let build = started.elapsed();
    let size = grid.width() as u64;
    let mut times = Vec::with_capacity(VIEWPOINTS);
    let mut seen = 0;

    for _ in 0..VIEWPOINTS {
        let origin = Point {
            x: rng.next(size) as i32,
            y: rng.next(size) as i32,
        };
        let started = Instant::now();
        let visibility = map
            .visible_from(origin, max_distance)
            .expect("origin is inside the map");

        times.push(started.elapsed());
        seen += visibility.count();
    }
    times.sort();
    println!(
        "{name:<28} build {:>8.2?}  median {:>8.2?}  p99 {:>8.2?}  max {:>8.2?}  avg visible {}",
        build,
        percentile(&times, 50),
        percentile(&times, 99),
        times[times.len() - 1],
        seen / VIEWPOINTS
    );
}

fn main() {
    let size = MAX_DIMENSION;
    let mut rng = Lcg(SEED);
    let open = build_grid(&mut rng, size, 0, 0);
    let sparse = build_grid(&mut rng, size, 5, 1);
    let dense = build_grid(&mut rng, size, 25, 5);

    println!("{size}x{size} map, {VIEWPOINTS} random viewpoints per scenario, seed {SEED}");
    println!("Run with `cargo run --release -p api --example los_bench`.");
    measure("open map (worst case)", &open, &mut rng, None);
    measure("5% walls, 1% pillars", &sparse, &mut rng, None);
    measure("25% walls, 5% pillars", &dense, &mut rng, None);
    measure("open map, 10 cells vision", &open, &mut rng, Some(10));
}
