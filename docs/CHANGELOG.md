# Changelog

All notable changes to the project are listed here, most recent first. The project has no tagged releases yet, so entries are grouped by period. Dates come from the Git history of the `develop` branch.

## Unreleased

### 1 January 2027

- **Bestiary:** the game master searches the SRD monsters by name, type, size and challenge rating range, with pagination, reads a monster's full stat block, and gets the values each filter can take (`/campaigns/{id}/monsters`). See [Backend API](developer/api.md#bestiary).
- **Encounters:** the game master builds encounters from bestiary monsters and gets their difficulty (easy, medium, hard or deadly) for the party, computed from the SRD 5.2 XP budget per character. The party is the campaign's characters unless levels are given, and a preview route rates monsters without saving them. See [Backend API](developer/api.md#encounters).
- **Encounter placement:** one request drops every monster of an encounter on a map around the clicked square. Pawns take the size of their creature, fill the nearest free squares without crossing walls or overlapping other pawns, and start hidden from players. See [Placing an encounter on a map](developer/api.md#placing-an-encounter-on-a-map).
- **Game master notes:** private records of the campaign: free notes, NPCs (role, attitude), places (region) and quests (status, reward), with tags, links between records and their backlinks, and filters by kind, text, tag and quest status. Only the game master reaches them. See [Game master notes](developer/api.md#game-master-notes).

### 30 December 2026

- **Real time:** WebSocket connection per campaign (`GET /campaigns/{id}/ws`). The server keeps one room per campaign, tells every client who is online, and can broadcast an event to the whole room. The connection is refused for non-members and foreign origins, and it is closed when the session ends. See [Real-time connection](project/realtime.md).

### 15 to 16 December 2026

- **Rules:** derived stats computation: ability modifiers, proficiency bonus, Armor Class, hit point maximum, saving throws, initiative, spellcasting (slots, save DC, attack bonus) and carried weight. Every value comes with the terms it is made of, and stat-changing SRD features are described as data. See [Derived stats](project/derived-stats.md).
- **Maps:** line of sight from walls, closed doors and sight-blocking cells, as symmetric shadowcasting with an optional distance limit and a way to merge several viewpoints. A timing example (`los_bench`) measures it on 200 x 200 maps. See [Maps and vision](developer/maps.md).

### 7 to 9 December 2026

- **Rules:** generic effect format for spells, attacks and features (`Action`, `Effect`, targeting, areas of effect, durations, dice formulas with variables), with JSON validation and tests. Recharge and per-day costs, legendary actions and the `@finesse` variable were added for monsters. See [Generic effect format](project/effects.md) and decision 0001.
- **SRD:** mapper that converts spells, weapons and monster actions to the effect format, with upcasting deduction and curated overrides. Mapped actions are stored in the snapshot and imported into the new `srd_actions` table. See [SRD effect mapper](project/srd/MAPPER.md) and decision 0002.
- **Maps:** walls and doors on cell edges. Doors are open or closed; walls and closed doors block movement and sight. See [Maps and vision](developer/maps.md).
- **Documentation:** the documentation site was reorganized, and the effect format, the SRD mapper, the decision records and the UML diagrams were added to the navigation.

### 3 to 6 December 2026

- **Web client:** React and TypeScript app in `web/` with an app shell, light and dark themes, a design system, sign-up and sign-in (with a "stay signed in" option), the campaign list and detail, campaign creation, invites and joining a campaign. TypeScript types follow the Rust DTOs, and unit tests run with Vitest.
- **Mobile client:** Kotlin Multiplatform project in `mobile/` (Android and iOS) with an API client, DTOs and login, register and home screens.
- **SRD:** conditions, feats, rules and class spell lists are imported; the snapshot was regenerated.
- **Documentation:** project overview, API, maps, rules and developer build guides, brand guidelines, and publication on GitHub Pages.

### 26 November to 2 December 2026

- **SRD importer:** normalized SRD 5.2 model, Open5e client, versioned snapshot with checksums, and the replayable `srd-import` command.
- **Character creation data:** class levels 1 to 5, subclasses, backgrounds and species, with parsers for core traits, skill choices and starting equipment.
- **Dice:** roll history route with visibility (public, private, hidden) and a probability distribution route.
- **Maps:** campaign-scoped map routes with square grids, background URL and sparse cells, and the pure `MapGrid` logic in `crates/api/src/grid.rs`.

### 29 October to 25 November 2026

- **Foundations:** Cargo workspace, Docker Compose development environment, Rust CI and mirror workflows.
- **Accounts:** registration, login, logout, and the current-user route, with hashed passwords and hashed session tokens in an HTTP-only cookie.
- **Campaigns:** campaign management, memberships, invite codes created by the game master, and the member and game-master permission middleware.
- **Database:** initial schema for users, sessions, campaigns, SRD catalog tables, characters, maps, layers, pawns, encounters, combats and rolls.
- **Dice engine:** lexer, parser and roller for expressions such as `2d6+3`, `4d6kh3` and `2d20kl1`, with limits and explanatory errors.
- **Documentation:** project documentation, code of conduct, and the backend and database benchmarks.
