# Project documentation

This project is a virtual tabletop for role-playing games. It aims to help a game master prepare and run a campaign while giving players a shared view of the session. The long-term product includes maps, characters, reference rules, dice, and combat tools.

This site documents the **current state of the project**, not only its target vision. The Rust backend, the PostgreSQL schema, the React/TypeScript web client (`web/`) and the Kotlin Multiplatform mobile client (`mobile/`) are all in this repository. Some database entities and product capabilities are still foundations or planned work rather than complete user-facing features.

## User guide

- [Player's guide](project/user/player-guide.md)
- [Game master's guide](project/user/gm-guide.md)
- [Character creation tutorial](project/user/character-creation-tutorial.md)
- [Game session tutorial](project/user/game-session-tutorial.md)
- [Dice notation reference](project/user/dice-notation.md)
- [FAQ](project/user/faq.md)

## Project

- [Project overview](project/introduction.md)
- [Architecture](project/architecture.md)
- [UML diagrams](project/uml.md)
- [Backend API](developer/api.md)
- [Maps and vision](developer/maps.md)
- [Rules engine status](project/rules.md)
- [Derived stats](project/derived-stats.md)
- [Generic effect format](project/effects.md)
- [Database schema](project/database/Schema.md)
- [SRD data importer](project/srd/IMPORTER.md)
- [SRD to effect mapper](project/srd/MAPPER.md)
- [Backend technology comparison](project/benchmarks/backend_benchmark.md)
- [Database technology comparison](project/benchmarks/database_benchmark.md)

## Project Information

- [Attribution](ATTRIBUTION.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Changelog](CHANGELOG.md)

## Developer guide

- [Developer introduction and repository map](developer/introduction.md)
- [Development workflow and operations](developer/build.md)
