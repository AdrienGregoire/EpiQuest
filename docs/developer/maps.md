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

## Access and visibility

| Action | Who |
|--------|-----|
| List and read maps | Any member of the campaign |
| Create, update and delete maps | The game master |

A map is always looked up **within** the campaign of the URL: asking for a map through another campaign's URL returns `404`, even if the map id is valid.

## Planned

- **Hexagonal grids.** Offset coordinates would keep `width` x `height` rectangular, with a grid type stored in `maps.data` (defaulting to square) so existing maps stay valid.
- **Line of sight and fog of war**, with the calculation time measured and documented.
- **Distances and area-of-effect templates**, which depend on the grid type.
- **Server-side filtering** of map data per role.
