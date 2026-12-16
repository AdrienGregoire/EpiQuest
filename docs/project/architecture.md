# Architecture

The project is a client-server application. Two clients, a React web app and a Kotlin Multiplatform mobile app, talk to one Rust backend over HTTP using JSON. The backend stores its data in PostgreSQL. All of this lives in the same repository.

![Global architecture](diagrams/01-architecture.svg)

More diagrams (API layers, data model, rules engine, SRD import, clients, a request flow) are on the [UML diagrams](uml.md) page.

## Backend

The backend is a Cargo workspace under `crates/`:

| Crate | Responsibility |
|-------|----------------|
| `api` | Axum HTTP API, authentication, campaign, map and dice routes, persistence models, the pure map grid logic, and database migrations. |
| `shared` | Request and response types (DTOs) shared by the API and used as the reference for client types. |
| `dice` | Dice notation parsing, rolling, and probability analysis. |
| `rules` | Rules engine: the [generic effect format](effects.md) for spells, attacks and features, and the [derived stats](derived-stats.md) computation. Depends on `dice` to validate formulas. Not used by the API yet. |
| `srd` | `srd-import` command for fetching, verifying, importing and mapping SRD snapshots. Depends on `rules` and `dice`. |

The API uses Tokio for asynchronous execution and SQLx to connect to PostgreSQL. Database migrations are stored in `crates/api/migrations` and are applied when the API starts; the `srd` crate reuses the same migrations.

### Requests and permissions

Routes are grouped by the middleware that protects them (see `crates/api/src/lib.rs`):

| Group | Middleware | Who can call it |
|-------|------------|-----------------|
| Public | none | Anyone: register and login. |
| Authenticated | `require_auth` | Any logged-in account: current user, logout, campaign creation and listing, joining by invite, dice probability. |
| Members | `require_member` | The game master and the players of the campaign in the URL. |
| Game master | `require_gm` | Only the game master of the campaign in the URL. |

The member and game-master middleware load the campaign from the URL, work out the caller's role (`Gm` or `Player`), and pass a `CampaignContext` to the handler. A request from someone outside the campaign gets `403`. See the [layers](uml.md#api-layers) and the [request flow](uml.md#request-flow-updating-a-map) diagrams.

## Clients

### Web client (`web/`)

A React 19 and TypeScript single-page app built with Vite. It uses React Router for routing, TanStack Query for server state, and Tailwind CSS for styling. Its pages cover sign-up, sign-in, the campaign list, creating a campaign, and the campaign detail with members, invites and joining by invite code. Routes are guarded so that guests only see the login and register pages.

In development, Vite proxies `/api/*` to the Axum server and strips the prefix. The browser therefore stays on one origin, which the `SameSite=Lax` session cookie needs because the API has no CORS layer.

### Mobile client (`mobile/`)

A Kotlin Multiplatform project (`composeApp`) using Compose Multiplatform for the UI and Ktor for HTTP, targeting Android and iOS. It currently covers registration, login, session check and logout, through an `ApiClient`, an `AuthRepository` and an `AuthController` that exposes the screen state.

Neither client contains game logic. Permissions and rules are enforced by the API, never by hiding a button.

## Database

PostgreSQL is the system of record. Relational tables represent users, campaigns, memberships, characters, maps and rolls; JSONB is used where game data has a flexible structure, such as map cells and walls, class data and imported actions. See the [database schema](database/Schema.md) and the [database benchmark](benchmarks/database_benchmark.md) for more detail.

## Reference data pipeline

SRD reference data does not come from an external API at runtime. The `srd-import` command downloads the SRD from Open5e into a versioned snapshot under `data/srd/`, verifies its checksums, and imports it into PostgreSQL. A mapper converts spells, weapons and monster actions into the generic effect format, with curated overrides for the cases it cannot deduce. See the [SRD importer](srd/IMPORTER.md) and the [SRD mapper](srd/MAPPER.md).
