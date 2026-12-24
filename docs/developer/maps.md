# Maps and vision

This page describes how maps are modelled and served by the backend today, and what is planned next. For the routes themselves, see the [Backend API](api.md); for the table columns, see the [database schema](../project/database/Schema.md).

## Model

A map belongs to one campaign and is described by:

| Field | Meaning |
|-------|---------|
| `width`, `height` | Size in **cells**. Each side must be between 1 and 200. |
| `grid_size` | Pixels per cell on the background image. Between 10 and 500, default 70. |
| `background_url` | Optional `http://` or `https://` image URL. |
| `cells` | The non-empty cells of the map (see below). |
| `walls` | Sparse wall and door entries on cell edges. |

Each cell has three properties:

| Property | Default | Meaning |
|----------|---------|---------|
| `terrain` | `0` | Terrain identifier. |
| `blocks_movement` | `false` | Whether the cell stops movement. |
| `blocks_sight` | `false` | Whether the cell stops line of sight (used from the line-of-sight step). |

## Sparse storage

Cells are stored **sparsely** in `maps.data`: only cells that differ from the default are listed, and every other cell is an empty floor cell.

```json
{
  "cells": [
    { "x": 4, "y": 7, "terrain": 2, "blocks_movement": true, "blocks_sight": true }
  ]
}
```

- `{}` (the column default) is a valid, empty map.
- A cell listed twice keeps its last value; a cell equal to the default is dropped when the map is saved.
- A cell outside `width` x `height` is rejected with `422`.
- Updating `cells` replaces the whole list. Other keys of `maps.data`, including `walls`, are preserved by the update.

## Walls and doors

Walls and doors are stored on the edges of cells, separately from cell terrain.
Each entry identifies a grid line by its orientation and coordinates:

- A **horizontal** edge uses `x` for the cell column and `y` for the grid line.
  Valid coordinates are `0 <= x < width` and `0 <= y <= height`.
- A **vertical** edge uses `x` for the grid line and `y` for the cell row.
  Valid coordinates are `0 <= x <= width` and `0 <= y < height`.

The outer map boundary is valid. `kind` is either `wall` or `door`; doors have a `state` of `open` or `closed` and default to `closed` when omitted. Walls and closed doors block movement and sight across their edge. Open doors block neither.

Use the map `PATCH` route to replace the complete `walls` list. Omitting `walls` leaves the existing edges unchanged; sending an empty list removes them all. For example:

```json
{
  "walls": [
    { "x": 2, "y": 1, "orientation": "vertical", "kind": "wall" },
    { "x": 2, "y": 1, "orientation": "horizontal", "kind": "door", "state": "closed" }
  ]
}
```

Coordinates identify grid edges rather than cells, so the vertical and horizontal entries above refer to different edges. Edges outside the map or unknown edge kinds/states are rejected with `422 Unprocessable Entity`. When an edge list is saved, duplicate coordinates are normalized to a single entry and the last entry wins.

At runtime the backend expands the list into a dense grid (`MapGrid` in `crates/api/src/grid.rs`), indexed by `y * width + x`. Storage is compact, while algorithms such as line of sight get constant-time access to any cell.

## Pure grid logic

`crates/api/src/grid.rs` contains no database or HTTP code and can be tested on its own. It provides bounds checks, cell access, 4- and 8-direction neighbours, and conversion from a pixel on the background image to a cell. Run its tests with:

```sh
cargo test -p api grid
```

## Line of sight

`crates/api/src/vision/` computes which cells a viewpoint can see. Like `grid.rs`, it contains no database or HTTP code.

| File | Content |
|------|---------|
| `mod.rs` | `VisionError` and `Visibility` (the set of seen cells) |
| `sight_map.rs` | `SightMap` and the shadowcasting helpers |
| `tests.rs` | Unit and property tests |

### What blocks sight

- A **wall** or a **closed door** on a cell edge blocks sight through that edge. An **open door** does not.
- A cell with `blocks_sight` (a pillar, for example) is closed on all four sides: it is visible from outside, but nothing behind it is.
- Sight does not slip diagonally past the end of a wall.

### Algorithm

The map is expanded to a grid of `(2 * width + 1) x (2 * height + 1)` samples. Cell centres sit on odd coordinates, cell edges between an odd and an even one, and cell corners on even coordinates. Walls and doors become opaque edge samples, and a corner is opaque as soon as one of the four edges touching it is. A symmetric shadowcasting then runs on this grid from the centre of the origin cell, one quadrant at a time, using exact fractions (no floating point). Visibility is symmetric between two cells that do not block sight: A sees B exactly when B sees A.

The opacity grid is built once per map by `SightMap::new` and reused for every viewpoint. **Rebuild it when a door changes state or a map is edited.**

```rust
let sight = SightMap::new(&grid);
let seen = sight.visible_from(origin, Some(6))?;   // radius in cells, None = unlimited
sight.can_see(from, to, None)?;                    // one-to-one test
party.union_with(&other)?;                         // merge several viewpoints
```

`max_distance` is a Chebyshev distance: diagonals count as one step.

### Performance

Measured with the `los_bench` example on a maximum-size map (200 x 200), 300 random viewpoints per scenario, fixed seed:

```sh
cargo run --release -p api --example los_bench
```

| Scenario | Build (once) | Median | p99 | Max |
|----------|-------------:|-------:|----:|----:|
| Open map (worst case) | 0.22 ms | 0.48 ms | 1.19 ms | 1.51 ms |
| 5 % walls, 1 % pillars | 3.90 ms | 78 us | 157 us | 180 us |
| 25 % walls, 5 % pillars | 5.52 ms | 70 us | 118 us | 2.47 ms |
| Open map, 10 cells of vision | 0.23 ms | 48 us | 123 us | 1.48 ms |

These figures come from one run in a Linux container with a release build; they vary with the machine, so rerun the example before quoting them elsewhere. The open map is the worst case because every cell is seen. Even there a full view stays around a millisecond, which is well within the budget of a live session.

Run the tests with:

```sh
cargo test -p api vision
```

## Fog of war

`crates/api/src/fog.rs` is the pure model (no database access). A map starts **fully hidden**. The game master reveals or hides cells by hand, and cells seen from a viewpoint are revealed automatically with the line of sight above. Revealing never hides anything: a cell stays revealed until the game master hides it.

| Route | Access | Body |
|-------|--------|------|
| `GET .../fog` | Member | none |
| `POST .../fog/reveal`, `POST .../fog/hide` | Game master | `{ "all": true }`, or `{ "cells": [{ "x", "y" }], "rects": [{ "x1", "y1", "x2", "y2" }] }` |
| `POST .../fog/reveal-from-sight` | Game master | `{ "viewpoints": [{ "x", "y", "max_distance" }] }` |

- Revealed cells are returned as horizontal runs `{ y, x1, x2 }` (both ends included). A fully revealed 200 x 200 map is 200 runs.
- A request is applied entirely or not at all: a cell outside the map answers `422` and changes nothing.
- Limits per request: 1000 cells, 100 rectangles, 50 viewpoints.
- The fog lives in the `fog` layer of `map_layers` (one per map, enforced by migration `0015`) and is created on the first change. Changes lock that row, so two simultaneous reveals are both kept.
- Players only receive what is revealed. Filtering the rest of the map data by role is still planned below.

## Access and visibility

| Action | Who |
|--------|-----|
| List and read maps | Any member of the campaign |
| Create, update and delete maps | The game master |

A map is always looked up **within** the campaign of the URL: asking for a map through another campaign's URL returns `404`, even if the map id is valid.

### Measuring

One square is 5 ft. Two rules for diagonals, chosen per request with `diagonals`:

| Rule | Cost of a diagonal | Distance of `(dx, dy)` in squares |
| --- | --- | --- |
| `simple` (default) | 5 ft like any other square | `max(dx, dy)` |
| `alternate` | 5 ft, then 10 ft, then 5 ft, and so on | `max(dx, dy) + min(dx, dy) / 2` (rounded down) |

### Templates

The shape uses the vocabulary of the effect format (`docs/project/effects.md`), with distances in feet:

| `shape` | Parameters | Origin square | Covered squares |
| --- | --- | --- | --- |
| `sphere` | `radius_ft` | Included | Centers within the radius, straight-line distance, edge included |
| `cone` | `length_ft` | Not included | Aimed at `target`; as wide as it is long, so half-width at distance `t` is `t / 2` |
| `line` | `length_ft`, `width_ft` | Not included | Aimed at `target`; strip of the given length and width |
| `cube` | `size_ft` (multiple of 5) | Not included | `size_ft / 5` squares on a side, one face against the origin square on the side of `target`, centered on the origin's row or column (for an even size, shifted toward `target`) |

A square is covered when its **center** is inside the shape. Cone, line and cube need a `target` different from the origin; only its direction matters, not its distance. Squares outside the map are dropped. Sizes go up to 500 ft.

An area spreads in straight lines from its origin, so with `respect_walls` (default `true`) the squares that walls and closed doors hide from the origin are removed, using the same line-of-sight as the fog of war. Open doors do not block. Set it to `false` to get the bare shape.

The answer is `{ count, runs }`, where `runs` are rows of consecutive squares `{ y, x1, x2 }`, the same format as the fog.

```json
POST /campaigns/{id}/maps/{map_id}/template
{ "shape": "cone", "length_ft": 15, "origin": { "x": 10, "y": 10 }, "target": { "x": 15, "y": 10 } }
```
