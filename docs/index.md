# Project documentation

This project is a virtual tabletop for role-playing games. It aims to help a game master prepare and run a campaign while giving players a shared view of the session. The long-term product includes maps, characters, reference rules, dice, and combat tools.

This site documents the **current state of the project**, not only its target vision. The Rust backend and PostgreSQL schema are in this repository; the React/TypeScript frontend is maintained separately. Some database entities and product capabilities are still foundations or planned work rather than complete user-facing features.

## Choose a path

### Learn what this project is

Start with the [project overview](project/introduction.md) for the product goals, current capabilities, and explicit boundaries. Then explore the [architecture](project/architecture.md), [backend API](project/api.md), and [database schema](project/database/Schema.md).

### Run or contribute to this repository

The [developer introduction](developer/introduction.md) explains the repository layout and backend workflow. Follow the [local setup guide](developer/setup.md) to start PostgreSQL and the API, run checks, or preview this documentation.
Contribution and CI guidance is under [Developer](developer/introduction.md).

## Project

- [Project overview](project/introduction.md)
- [Architecture](project/architecture.md)
- [Backend API](project/api.md)
- [Maps and vision](project/maps.md)
- [Rules engine status](project/rules.md)
- [Database schema](project/database/Schema.md)
- [SRD data importer](project/srd/IMPORTER.md)
- [Backend technology comparison](project/benchmarks/backend_benchmark.md)
- [Database technology comparison](project/benchmarks/database_benchmark.md)

## Project Information

- [Attribution](project/ATTRIBUTION.md)
- [Contributing](developer/CONTRIBUTING.md)
- [Code of Conduct](developer/CODE_OF_CONDUCT.md)
- [Changelog](developer/CHANGELOG.md)

## Developer guide

- [Developer introduction and repository map](developer/introduction.md)
- [Local setup and tests](developer/setup.md)
- [Operations and CI/CD](developer/operations.md)
