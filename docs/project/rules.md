# Rules data and game engine

The project brief calls for a data-driven engine for rules compatible with the 5th edition of the game. This page separates that target from what this repository implements today: importing reference data and evaluating dice are available foundations, but character-rule evaluation and assisted combat are not yet implemented.

## Design principles in the project brief

### Rules are structured data

Reference entries such as classes, spells, equipment, monsters, and character progression should be stored in a versioned, structured format. The engine should interpret supported generic rule fields; it should not try to infer mechanics by parsing a spell's natural-language description or require hand-written code for each individual spell.

An action's structured description is expected to cover:

- its source, action cost, resource cost, and range;
- targeting: self, one or more creatures, or an area such as a cone, line,
  sphere, or cube;
- resolution: automatic, an attack against Armor Class, or a saving throw
  against a difficulty class;
- conditional effects on a hit, miss, or successful/failed save;
- damage and damage type, healing, conditions and their duration, temporary
  modifiers, and half damage where applicable;
- duration and whether concentration is required.

This schema is defined in the [generic effect format](effects.md) (see also [ADR 0001](decisions/0001-generic-effect-format.md)). Unusual or unsupported effects must remain available for the game master to handle manually rather than being silently misinterpreted.

### The server is authoritative

The project brief requires the server to validate game actions and calculate their outcomes. A client may request an action, but it must not be trusted to choose its own result, bypass prerequisites, or decide which private state a player can access. The game master must be able to review a proposed combat result before applying, editing, or cancelling it, and the session journal must preserve the outcome and its history.

The player-facing response must be filtered before it leaves the server: hidden map data, game-master-only notes, unrevealed areas, hidden rolls, and other private state must not be sent to a player's client.

**Current limitation:** a player can receive a redacted history entry for their own hidden dice roll, including its id, author, visibility, and timestamp. The roll's notation and result are hidden, but the record itself is still disclosed. This does not satisfy the stricter requirement above; see the [API guide](../developer/api.md).

## Required gameplay scope

The project brief describes the following target behaviour. This is a requirements summary, **not a statement that these features are currently available**.

### Character creation and progression

- Guide character creation through species, class, background, ability scores, proficiencies, starting equipment, and spells.
- Validate choices and prerequisites, including choice counts and permitted spells.
- Calculate derived values, including ability modifiers, proficiency bonus, Armor Class, hit points, saving throws, spell slots, and carried weight.
- Support progression from level 1 through level 5 for all classes in the selected SRD, applying new features, subclass choices, ability improvements, and spells.
- Track mutable session state such as hit points, temporary hit points, expended spell slots, inventory, currency, rests, and notes.

### Assisted combat

The product is expected to automate structured mechanics such as initiative, attack and saving-throw resolution, damage, damage-type interactions, healing, area targeting, resource consumption, and standard conditions. The game master remains in control: show the result before application and allow it to be changed or cancelled. The game master must also be able to add effects—conditions, damage, healing, temporary modifiers, or a documented free-form effect—to chosen targets.

The brief additionally calls out concentration, death saving throws, and temporary hit points. These need explicit rule behaviour and tests when the engine is implemented.

## What exists in this repository

| Component | Current implementation |
|---|---|
| `crates/srd` | Fetches and normalizes SRD 5.2 snapshots, verifies their checksums, and imports committed snapshots into PostgreSQL. Import can run offline, is versioned, and is replayable. |
| SRD character data | The importer includes class and subclass data, backgrounds, species, and class progression data through level 5. Having this data in the database does not itself validate a character or apply level-up rules. |
| `crates/dice` | Implements dice-expression parsing, rolling, and probability analysis. This is a dice engine, not a character or combat rules engine. |
| `crates/api` | Exposes account, campaign, map, dice-roll, and dice-probability operations. It does not expose character-creation, level-up, encounter, or combat-resolution operations. |
| `crates/rules` | Defines and validates the [generic effect format](effects.md) (actions, targeting, resolution, effects, formulas) with tested examples, computes the [derived stats](derived-stats.md) of a character (modifiers, proficiency bonus, AC, hit points, saving throws, spellcasting, carried weight), validates character creation and applies the [level up](level-up.md) from 1 to 5 for every SRD class, and applies the [character life](character-life.md) changes (hit points, rests, spell slots, inventory, money, notes). Reference characters across levels 1–5 (`crates/rules/fixtures/characters/*.json`) and end-to-end creation → level-up → stats → life tests are verified in `reference_characters.rs` and `level_up_integration.rs`. It does not resolve actions yet. |

Consequently, encounter difficulty, generic effect interpretation, combat previews and cancellation, and a combat journal are not implemented by this repository. Database tables for characters, encounters, and combats are persistence foundations; they do not imply those gameplay workflows exist.

## Dice, rules, and imported data are separate

These components have different responsibilities:

1. **SRD importer:** brings versioned reference data into the local database. The application can use a committed snapshot without calling the upstream data source at runtime. See the [SRD importer guide](srd/IMPORTER.md).
2. **Dice engine:** parses and evaluates supported dice expressions and computes their probability distributions. The API persists campaign rolls and applies visibility controls, though hidden-roll record filtering is incomplete; see the [backend API](../developer/api.md).
3. **Rules engine:** still to be implemented. It must validate choices and interpret structured game mechanics using the imported data.

Importing a spell entry is not the same as implementing that spell's effects; rolling its damage dice is not the same as resolving an attack, applying resistance, consuming a resource, or updating combat state.

## Required verification when the engine is built

The project brief requires tests that make mechanics reproducible and inspectable. At minimum, add:

- reference characters whose derived values are checked at each supported level;
- valid and invalid character choices, prerequisites, and level-up paths;
- action-resolution tests for attacks, saves, hit/miss effects, damage types, healing, conditions, durations, concentration, and resource use;
- tests for game-master review, edits, cancellation, and combat history;
- tests proving private state is excluded from player responses;
- encounter-difficulty tests against the selected rules data.

Document the rule-data format, supported generic effect types, unsupported cases, SRD version, error behaviour, and any deliberate rules interpretations alongside the implementation. Keep these tests distinct from dice parser and probability tests.
