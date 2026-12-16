# Iron & Spell

> EpiQuest is this project's school-assigned subject name; the product itself is called **Iron & Spell**, a virtual
> tabletop for role-playing games, bringing game masters and players together around shared campaigns.

This project aims to make online sessions easier to prepare and run by bringing campaigns, maps, characters, dice, rules references, and combat tools into one shared experience.

## Overview

This project is a virtual tabletop for groups playing role-playing games online. Its goal is to give a game master and their players a shared place for campaign information and, over time, the tools needed to run a session: characters, maps, reference rules, dice, and combat.

There are two complementary experiences:

- **Game master:** prepares and manages a campaign and controls information intended only for the game master.
- **Player:** joins a campaign, follows the shared session, and interacts with their character and game actions.

## Features

| Capability | Current status |
|------------|----------------|
| Accounts and sessions | Registration, login, current-user lookup, logout, and session revocation. |
| Campaigns and invites | Campaign management, membership, and game-master-created invites that players can use to join. |
| Maps | Campaign-scoped map management with square grids, backgrounds, sparse cell data, and walls and doors on cell edges. Line of sight and fog of war are planned. |
| Dice | Dice-expression parsing, rolling, campaign roll history, visibility controls, and probability analysis. |
| Rules data | Versioned SRD 5.2 snapshot import and storage (classes, species, backgrounds, spells, items, monsters, conditions, feats, rules), a generic effect format for actions with validation, an SRD-to-effect mapper, and derived stats computation (modifiers, proficiency, Armor Class, hit points, saves, spellcasting, weight). Character creation validation and automated combat are not implemented yet. |
| Web client | React app in `web/`: sign-up, sign-in, campaign list and detail, invites and joining a campaign, light and dark themes. Maps, characters and dice screens are not built yet. |
| Mobile client | Kotlin Multiplatform app in `mobile/` (Android and iOS): sign-up, sign-in, and a home screen with logout. |
| Live play | Real-time synchronization is not built yet; clients talk to the API over HTTP/JSON. |

## Tech Stack

- **Backend:** Rust 2024, using Axum and Tokio.
- **Database:** PostgreSQL, accessed with SQLx.
- **Web client:** React 19 and TypeScript, built with Vite, TanStack Query, React Router and Tailwind CSS (`web/`).
- **Mobile client:** Kotlin Multiplatform with Compose Multiplatform and Ktor, for Android and iOS (`mobile/`).
- **Containerization:** Docker Compose.
- **Documentation:** Markdown with MkDocs Material.

## Usage

### Prerequisites

- Rust toolchain with Cargo
- Docker with Docker Compose
- Node.js 22.12 or later, to run the web client
- JDK 17 and Android Studio, to build the mobile client

### Build

Create a local environment file and start the API and PostgreSQL:

```bash
cp .env.example .env
docker compose up --build
```

The API is available at `http://127.0.0.1:8080` with the default settings.

Start the web client in development mode (Vite proxies `/api` to the API):

```bash
cd web
npm ci
npm run dev
```

The mobile client is a Gradle project in `mobile/`; see the [build guide](docs/developer/build.md) for details.

## Architecture

| Component | Responsibility |
|-----------|----------------|
| **Web client (`web/`)** | Interactive campaign experience for game masters and players, built with React and TypeScript. Communicates with the server over HTTP/JSON using the session cookie. |
| **Mobile client (`mobile/`)** | Kotlin Multiplatform app (Compose, Ktor) for Android and iOS. Currently covers authentication. |
| **Application server (`crates/api`)** | Axum HTTP API for accounts, sessions, campaigns, invites, maps, and dice operations. Enforces permissions, persists data, and applies database migrations at startup. |
| **Shared types (`crates/shared`)** | Request and response types shared across backend crates. |
| **Dice engine (`crates/dice`)** | Parses and rolls dice expressions and analyzes probability distributions. |
| **Rules engine (`crates/rules`)** | Generic effect format (`Action`, `Effect`, targeting, durations, formulas) with validation, and the derived stats computation. Character creation validation and combat resolution will build on it. |
| **SRD importer (`crates/srd`, `data/srd`)** | `srd-import` command that fetches, normalizes, verifies, and imports versioned SRD reference data into PostgreSQL, and maps spells, weapons and monster actions to the effect format. |
| **Database (PostgreSQL)** | Stores users, campaigns, memberships, maps, dice history, and imported reference data. Flexible game data uses JSONB where appropriate. |
| **Live synchronization** | Keeps connected clients up to date during a session; clients currently communicate with the server over HTTP/JSON. |
| **Local infrastructure (`docker-compose.yml`, `docker/`)** | Runs the API and PostgreSQL for local development; PostgreSQL data is persisted in a named volume. |
| **Documentation (`docs/`)** | Project, API, architecture, and developer documentation, built with MkDocs Material and published through GitHub Pages. |

## Documentation

The documentation is fully deployed with Github Pages [here](https://adriengregoire.github.io/IronAndSpell/). It includes [UML diagrams](docs/project/uml.md) of the architecture, the API, the data model, the rules engine, the SRD import and the clients.

## License

The project code is licensed under the [MIT License](LICENSE). SRD 5.2 content has separate attribution and licensing terms.

## Contributors

- [Adrien Grégoire](https://github.com/AdrienGregoire)
- [Danny Boireau](https://github.com/daannyy8)
- [Donata Contant](https://github.com/donata-dcz)
- [Marc-Antoine Sadio](https://github.com/kazoookidd)
