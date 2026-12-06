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
| Maps | Campaign-scoped map management with square grids, backgrounds, and sparse cell data. |
| Dice | Dice-expression parsing, rolling, campaign roll history, visibility controls, and probability analysis. |
| Rules data | Versioned SRD snapshot import and storage; character validation and automated combat rules are not implemented yet. |
| Live play and clients | An HTTP API for clients; the frontend source, mobile app, and real-time synchronization are maintained elsewhere or remain to be built. |

## Tech Stack

- **Backend:** Rust 2024, using Axum and Tokio.
- **Database:** PostgreSQL, accessed with SQLx.
- **Frontend:** React and TypeScript; maintained in a separate repository.
- **Containerization:** Docker Compose.
- **Documentation:** Markdown with MkDocs Material.

## Usage

### Prerequisites

- Rust toolchain with Cargo
- Docker with Docker Compose

### Build

Create a local environment file and start the API and PostgreSQL:

```bash
cp .env.example .env
docker compose up --build
```

The API is available at `http://127.0.0.1:8080` with the default settings.

## Architecture

| Component | Responsibility |
|-----------|----------------|
| **Web client** | Interactive campaign and tabletop experience for game masters and players, built with React and TypeScript. Communicates with the server over HTTP/JSON; its source is maintained separately. |
| **Mobile client** | Mobile experience for the wider product. Its specific capabilities and framework are not defined in this repository. |
| **Application server (`crates/api`)** | Axum HTTP API for accounts, sessions, campaigns, invites, maps, and dice operations. Enforces permissions, persists data, and applies database migrations at startup. |
| **Shared types (`crates/shared`)** | Request and response types shared across backend crates. |
| **Dice engine (`crates/dice`)** | Parses and rolls dice expressions and analyzes probability distributions. |
| **Rules engine (`crates/rules`)** | Intended to validate characters and resolve game rules and combat. |
| **SRD importer (`crates/srd`, `data/srd`)** | Fetches, normalizes, verifies, and imports versioned SRD reference data into PostgreSQL. |
| **Database (PostgreSQL)** | Stores users, campaigns, memberships, maps, dice history, and imported reference data. Flexible game data uses JSONB where appropriate. |
| **Live synchronization** | Keeps connected clients up to date during a session; clients currently communicate with the server over HTTP/JSON. |
| **Local infrastructure (`docker-compose.yml`, `docker/`)** | Runs the API and PostgreSQL for local development; PostgreSQL data is persisted in a named volume. |
| **Documentation (`docs/`)** | Project, API, architecture, and developer documentation, built with MkDocs Material and published through GitHub Pages. |

## Documentation

The documentation is fully deployed with Github Pages [here](https://adriengregoire.github.io/EpiQuest/).

## License

The project code is licensed under the [MIT License](LICENSE). SRD 5.2 content has separate attribution and licensing terms.

## Contributors

- [Adrien Grégoire](https://github.com/AdrienGregoire)
- [Danny Boireau](https://github.com/daannyy8)
- [Donata Contant](https://github.com/donata-dcz)
- [Marc-Antoine Sadio](https://github.com/kazoookidd)
