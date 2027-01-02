# Maps and vision

This page describes how maps are modelled and served by the backend today, and what is planned next. For the routes themselves, see the [Backend API](api.md); for the table columns, see the [database schema](../project/database/Schema.md).

## Model

A map belongs to one campaign and is described by:

| Field | Meaning |
|-------|---------|
| `width`, `height` | Size in **cells**. Each side must be between 1 and 200. |
| `grid_size` | Pixels per cell on the background image. Between 10 and 500, default 70. |
| `background_url` | Optional. Either an `http://` or `https://` image URL set by hand (the game master only sees it), or the server route of an [uploaded background](#background-image). |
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
- The shadow is **conservative**: the corners of a wall or pillar are opaque, so the cells diagonally behind a pillar are hidden too (see the golden tests in `vision/tests.rs`). It can hide a cell that a thin ray would reach, which is the safe side for a fog of war.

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
| Open map (worst case) | 0.24 ms | 0.46 ms | 0.64 ms | 0.67 ms |
| 5 % walls, 1 % pillars | 3.06 ms | 80 us | 147 us | 152 us |
| 25 % walls, 5 % pillars | 5.33 ms | 69 us | 91 us | 103 us |
| Open map, 10 cells of vision | 0.23 ms | 42 us | 59 us | 60 us |

These figures come from one run in a Linux container with a release build; they vary with the machine, so rerun the example before quoting them elsewhere. The open map is the worst case because every cell is seen. Even there a full view stays around a millisecond, which is well within the budget of a live session.

### Tests

```sh
cargo test -p api vision
```

- **Cases**: open map, wall, closed and open door, pillar, corridor, room with a doorway, diagonal slip, wall ends, radius, union of viewpoints, out-of-bounds.
- **Golden maps**: the view of a pillar and of a doorway is drawn in ASCII (`.` seen, `#` seen pillar, `?` hidden) and compared as is, so a change in the shadows shows up as a readable diff.
- **Properties on random maps**: A sees B exactly when B sees A; a clear neighbour is always seen; a larger radius never shows less and never goes past the radius; a radius only cuts the view and never changes it inside; opening a door never hides a cell; the union of viewpoints does not depend on their order; the same map always gives the same view.
- **Time budget**: a debug build handles the largest map with 30 viewpoints in well under 10 s (it takes about a quarter of a second), which only catches an accidental blow-up. It is not a benchmark.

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
- Players only receive what is revealed: see [Player view](#player-view).

### Performance

Pure model, measured with the `fog_bench` example on a 200 x 200 map (5 % walls, 1 % pillars), 200 rounds, fixed seed, release build:

```sh
cargo run --release -p api --example fog_bench
```

| Operation | Median | p99 |
|-----------|-------:|----:|
| Auto-reveal, 1 viewpoint | 90 us | 152 us |
| Auto-reveal, 6 viewpoints (a party) | 0.57 ms | 0.84 ms |
| Auto-reveal, 50 viewpoints (request limit) | 4.3 ms | 4.7 ms |
| `runs()` / `from_runs()`, any fog | 20-110 us | under 150 us |
| JSON round trip, fully revealed (200 runs, 5 KB) | 15 us | 30 us |
| JSON round trip, 50 viewpoints (3 777 runs, 100 KB) | 0.31 ms | 0.36 ms |
| JSON round trip, checkerboard (20 000 runs, 527 KB, worst case) | 1.6 ms | 1.7 ms |

Auto-reveal includes the line of sight of each viewpoint, their union and the reveal. Each viewpoint costs roughly 85 us here, and a request is capped at 50. The checkerboard is the worst case for the stored size, but a fog drawn from sight or rectangles stays close to the first two lines.

The routes were also timed end to end (HTTP layer, authentication and Postgres included) on the same map with 20 requests each, in a release build:

```sh
cargo test --release -p api --test fog_perf -- --ignored --nocapture
```

| Request | Median in this run |
|---------|-------------------:|
| `reveal-from-sight`, 6 viewpoints | 24-56 ms |
| `reveal-from-sight`, 50 viewpoints | 22-65 ms |
| `GET .../fog` | 7-9 ms |
| `reveal`, one 100 x 100 rectangle | 11-16 ms |

The spread between runs is large (the same request moved between 22 and 56 ms from one run to the next on a 2-core container, with Postgres on the same machine). The geometry is a small part of it: 50 viewpoints cost at most 5 ms of computing, the rest is loading the map, locking and saving the fog row and the JSON. Everything stays far under the 100 ms that feels instant for a click, and the test fails only above a 2 s budget. Measure again on the target machine before quoting these numbers.

Fog tests: `cargo test -p api fog` runs the unit tests (runs are canonical: sorted, disjoint and never touching; reveal and hide twice change nothing more; auto-reveal counts exactly the new cells; the JSON format round trips) and the integration tests in `crates/api/tests/fog.rs`.

## Player view

What a player may know of a map is decided on the server, in `crates/api/src/projection.rs`. Nothing hidden is sent and then masked by the client.

| Data | What a player receives |
|------|------------------------|
| Cells (`cells`) | Only the revealed ones |
| Walls and doors | An edge is sent if at least one of its two sides is revealed |
| Fog | The revealed runs |
| Pawns | Only pawns with `visible_to_players`, on a visible layer, with at least one cell not under the fog. They come as `PlayerPawn` (`id`, `name`, `x`, `y`, `size`), without layer or visibility fields |
| `background_url` | Only the route of an [uploaded background](#background-image), with a `?v=` version. An external URL is never sent to players |
| Game master notes, NPCs, places, quests | Never: the notes routes are game master only |

`GET /campaigns/{id}/maps/{map_id}/player-view` returns the whole projection (`{ map, fog, pawns }`) in one call. `GET /campaigns/{id}/maps/{map_id}` applies the same filter to players; the game master always gets everything. The same projection is pushed over the WebSocket, see [Real-time connection](../project/realtime.md).

### Background image

The server cannot hide an image it does not own, so an external `background_url` stays a game master tool: players are never told about it. To show a background to players, the game master uploads it.

| Method | Route | Access | Purpose |
|---|---|---|---|
| `PUT` | `/campaigns/{id}/maps/{map_id}/background` | Game master | Upload the raw bytes of a PNG or JPEG (at most 8 MiB and 4096 x 4096 px, recognized by content, not by `Content-Type`). Sets `background_url` to the route below and returns the map. |
| `GET` | `/campaigns/{id}/maps/{map_id}/background` | Campaign member | The game master gets the image as uploaded. A player gets a PNG where every cell still under the fog is painted black, so no pixel of a hidden area leaves the server. `404` without a background. |
| `DELETE` | `/campaigns/{id}/maps/{map_id}/background` | Game master | Remove the image and clear `background_url`. |

- The image is stretched over the grid, each cell covering the same share of it. Pixels are cut per cell, so the mask follows the fog exactly.
- The image is stored in `map_backgrounds` (migration `0017`). Setting `background_url` by `PATCH` replaces an uploaded image.
- The players' `background_url` ends with `?v=<fog version>`. It changes whenever a cell is revealed or hidden, so a client knows when to download the image again. It is sent in the `map_view` event after each fog, door, layer or background change.
- The answer is `Cache-Control: private, no-store`. Masking a 4096 x 4096 image takes about 0.2 s (release build), and the route is rate limited like the PDF export.
- The logic (validation, masking, version) is in `crates/api/src/background.rs`, without database access.

## Access and visibility

| Action | Who |
|--------|-----|
| List and read maps | Any member of the campaign (players get the [player view](#player-view) of a map) |
| Create, update and delete maps | The game master |

A map is always looked up **within** the campaign of the URL: asking for a map through another campaign's URL returns `404`, even if the map id is valid.
