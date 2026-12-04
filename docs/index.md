# Project documentation

This project is a virtual tabletop for role-playing games. It aims to help a game master prepare and run a campaign while giving players a shared view of the session. The long-term product includes maps, characters, reference rules, dice, and combat tools.

This site documents the **current state of the project**, not only its target vision. The Rust backend and PostgreSQL schema are in this repository; the React/TypeScript frontend is maintained separately. Some database entities and product capabilities are still foundations or planned work rather than complete user-facing features.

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

- [Attribution](ATTRIBUTION.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Changelog](CHANGELOG.md)

## Developer guide

- [Developer introduction and repository map](developer/introduction.md)
- [Local setup and tests](developer/setup.md)
- [Operations and CI/CD](developer/operations.md)
