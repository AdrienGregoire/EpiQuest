# Architecture

The project is organized as a client-server application. The React and TypeScript frontend is the player-facing client, while this repository contains the Rust backend and supporting crates. The client communicates with the backend over HTTP using JSON requests and responses.

> The frontend source is maintained separately and is not included in this repository. This page describes its role in the overall project, not its internal implementation.

## Backend

The backend is a Cargo workspace under `crates/`:

| Crate | Responsibility |
|-------|----------------|
| `api` | Axum HTTP API, authentication, campaign and map routes, persistence models, and database migrations. |
| `shared` | Request and response types shared by backend crates. |
| `dice` | Dice notation and rolling logic used by the game. |
| `rules` | Rules engine; currently the [generic effect format](effects.md) for spells, attacks and features, and its validation. |
| `srd` | `srd-import` command for fetching, verifying, and importing SRD snapshots. |

The API uses Tokio for asynchronous execution and SQLx to connect to PostgreSQL. Database migrations are stored in `crates/api/migrations` and are applied when the API starts.

## Frontend

The frontend is built with React and TypeScript. It is responsible for the interactive game interface and consumes backend API endpoints for features such as authentication, campaigns, maps, and dice.

## Database

PostgreSQL is the system of record. Relational tables represent users, campaigns, memberships, and other entities; JSONB is used where game data has a flexible structure. See the [database schema](database/Schema.md) and the [database benchmark](benchmarks/database_benchmark.md) for more detail.
