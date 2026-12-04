# Developer guide

Welcome to the backend repository. This guide is for contributors who need to understand where code belongs, how the application is assembled, and which checks to run before proposing a change.

## Scope of this repository

This repository contains a Rust backend workspace, PostgreSQL migrations, versioned SRD data and its importer, and the MkDocs documentation. The React/TypeScript frontend is a separate client and is not included here; this repository therefore cannot provide frontend installation instructions or verify frontend screens.

## Repository map

| Path | What belongs here |
|------|-------------------|
| `crates/api/` | Axum HTTP server, authentication and permissions, route handlers, persistence models, migrations, and API integration tests. |
| `crates/dice/` | Dice notation lexer/parser, roller, probability analysis, and their tests. |
| `crates/rules/` | Intended rules-engine crate; currently only a placeholder. |
| `crates/shared/` | Serializable request and response types shared by backend code. |
| `crates/srd/` | SRD snapshot fetching, normalization, verification, and PostgreSQL import CLI. |
| `data/srd/` | Committed normalized reference-data snapshots. |
| `docs/` | Project and developer documentation, built with MkDocs. |
| `.github/workflows/` | Rust CI, repository mirroring, and documentation deployment workflows. |

## How a request flows

1. `crates/api/src/main.rs` loads environment configuration, connects to PostgreSQL, applies SQLx migrations, and starts the Axum server.
2. `crates/api/src/lib.rs` assembles route groups and attaches authentication, campaign-member, or game-master middleware.
3. Route handlers validate request data and call the model layer.
4. Models persist data with SQLx; shared DTOs in `crates/shared/` define the JSON shapes crossing API boundaries.

Keep authorization decisions on the server. Hiding a button in a client is not a substitute for checking permissions in an API route.

## Recommended first steps

1. Follow [Local setup](setup.md) and start PostgreSQL plus the API.
2. Read the [project overview](../project/introduction.md) to understand the implemented scope and what remains planned.
3. For an API feature, inspect the matching route, model, migration, and integration test under `crates/api/`.
4. For dice behaviour, inspect `crates/dice/` and its focused tests.
5. For reference-data changes, read the [SRD importer guide](../project/srd/IMPORTER.md) before editing snapshots or running imports.
6. Make a focused change, add or update tests, and run the checks in the [contribution guide](../CONTRIBUTING.md).

## Development resources

- [Local setup and test commands](setup.md)
- [Operations, CI, and repository mirroring](operations.md)
- [Contribution guidelines](../CONTRIBUTING.md)
- [Code of Conduct](../CODE_OF_CONDUCT.md)
- [Changelog](../CHANGELOG.md)
