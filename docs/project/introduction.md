# Project overview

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

## Technology

- **Backend:** Rust workspace using Axum, Tokio, and SQLx.
- **Database:** PostgreSQL, including JSONB fields for flexible game and reference data.
- **Frontend:** React and TypeScript, maintained outside this repository.
- **Documentation:** Markdown built with MkDocs Material.

The [backend](benchmarks/backend_benchmark.md) and [database](benchmarks/database_benchmark.md) technology comparisons capture project rationale. They are qualitative unless a page explicitly provides a reproducible measurement procedure.

## Suggested reading

- **Evaluating the current backend:** start with the [architecture](architecture.md), then the [API overview](../developer/api.md).
- **Understanding the data model:** read the [database schema](database/Schema.md) and [SRD importer guide](srd/IMPORTER.md).
- **Working on the repository:** follow the [developer introduction](../developer/introduction.md) and [local setup](../developer/build.md).
- **Understanding scope and limitations:** review the status sections in the architecture, rules, and benchmark pages before assuming a product feature is available.
