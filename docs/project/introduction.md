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
| Maps | Campaign-scoped map management with square grids, backgrounds, sparse cell data, and walls and doors on cell edges. Line of sight and fog of war are planned. |
| Dice | Dice-expression parsing, rolling, campaign roll history, visibility controls, and probability analysis. |
| Rules data | Versioned SRD 5.2 snapshot import and storage (classes, species, backgrounds, spells, items, monsters, conditions, feats, rules), a generic effect format for actions with validation, an SRD-to-effect mapper, and derived stats computation (modifiers, proficiency, Armor Class, hit points, saves, spellcasting, weight). Character creation validation and automated combat are not implemented yet. |
| Web client | Sign-up, sign-in, campaign list and detail, invites, and joining a campaign. Maps, characters and dice screens are not built yet. |
| Mobile client | Android and iOS app with sign-up, sign-in and a home screen with logout. |
| Live play | A WebSocket connection per campaign exists (who is online); game updates are not synchronized yet, clients still use HTTP/JSON. |

## Technology

- **Backend:** Rust workspace using Axum, Tokio, and SQLx.
- **Database:** PostgreSQL, including JSONB fields for flexible game and reference data.
- **Web client:** React 19 and TypeScript with Vite, TanStack Query, React Router and Tailwind CSS, in `web/`.
- **Mobile client:** Kotlin Multiplatform with Compose Multiplatform and Ktor, in `mobile/`.
- **Documentation:** Markdown built with MkDocs Material.

The [backend](benchmarks/backend_benchmark.md) and [database](benchmarks/database_benchmark.md) technology comparisons capture project rationale. They are qualitative unless a page explicitly provides a reproducible measurement procedure.

## Suggested reading

- **Evaluating the current backend:** start with the [architecture](architecture.md) and the [UML diagrams](uml.md), then the [API overview](../developer/api.md).
- **Understanding the data model:** read the [database schema](database/Schema.md) and [SRD importer guide](srd/IMPORTER.md).
- **Working on the repository:** follow the [developer introduction](../developer/introduction.md) and [local setup](../developer/build.md).
- **Understanding scope and limitations:** review the status sections in the architecture, rules, and benchmark pages before assuming a product feature is available.
