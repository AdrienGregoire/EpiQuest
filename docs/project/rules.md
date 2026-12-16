# Rules data and game engine

The project brief calls for a data-driven engine for rules compatible with the 5th edition of the game. This page separates that target from what this repository implements today: importing reference data, evaluating dice, deriving a character's stats, and validating level 1 character creation are available foundations, but level-up past level 1 and assisted combat are not yet implemented.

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
- Validate choices and prerequisites, including choice counts and permitted spells. **Level 1 is implemented**, see [Character creation validation](#character-creation-validation-level-1) below.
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
| `crates/rules` | Defines and validates the [generic effect format](effects.md) (actions, targeting, resolution, effects, formulas) with tested examples, computes the [derived stats](derived-stats.md) of a character (modifiers, proficiency bonus, AC, hit points, saving throws, spellcasting, carried weight), and validates level 1 character creation (see below). It does not resolve actions yet, and does not validate level-up past level 1. |

Consequently, level-up processing past level 1, encounter difficulty, generic effect interpretation, combat previews and cancellation, and a combat journal are not implemented by this repository. Database tables for characters, encounters, and combats are persistence foundations; they do not imply those gameplay workflows exist.

## Character creation validation (level 1)

Code: `crates/rules/src/creation/`. It is a pure library like the rest of
`crates/rules`: no database, no network. `creation::load` builds a
`RulesData` from the SRD 5.2 (2024) snapshot (`data/srd/srd-2024/*.json`)
and the [feature rules](derived-stats.md#feature-rules-are-data)
(`crates/rules/data/srd-2024-features.json`), so the API can later feed it
from the database using the same JSON shapes. `creation::validate_creation_report`
checks a `CreationDraft` against it and returns a `CreationReport`:

```rust
let data = rules::creation::load(source, features)?; // RulesData
let report = rules::validate_creation_report(&data, &draft, rolled);
// report.issues: every problem found, not just the first
// report.pending_choices: every choice the draft has not made yet
// report.character: Some(...) only once there is nothing left to fix
```

An `Issue` carries `path` (the draft field it concerns, e.g. `"skills[1]"`
or `"species_choices.lineage"`, so a client can show it under the right
field), `code` (a `CreationError` variant), `message` (the rule and how to
fix it) and `severity` (`error` blocks the character; `warning` — an
armor/shield without training, or Heavy armor below its Strength
requirement — does not). `validate_creation` is a compatibility wrapper
for callers that still want a single `Result<Character, CreationError>`.

Identifiers are the SRD's own slugs everywhere one exists (classes, species,
backgrounds, spells, feats, items). Skills have no SRD slug, so the loader
converts every skill name it reads to one canonical kebab-case form (e.g.
`"Animal Handling"` → `"animal-handling"`). A few sub-choices inside a
single trait or feature (Draconic Ancestry's dragons, Divine Order's
"Protector"/"Thaumaturge"…) have no SRD slug either and are kept as the
SRD's own display string.

### The "choice" format

A level 1 choice (a species trait, a background's Origin feat, a class
feature) is read from the SRD snapshot's own text, not invented or
hand-coded per species or class:

- On `SpeciesDef.traits` (`SpeciesTraitChoices`) and `ClassDef`, a trait or
  feature that offers a choice is `Option<Vec<String>>` (`Some(options)`
  when the species/class has it, `None` otherwise) or, for a plain
  yes/no feature (Human's Skillful and Versatile, Fighter's Fighting
  Style), a `bool`. The options are parsed from the trait's own
  description: a markdown table's first column (Draconic Ancestry, Elven
  Lineage, Fiendish Legacy), `"**Name.** ..."` bold headers (Gnomish
  Lineage, Divine/Primal Order), or `"...Insight, Perception, or
  Survival..."` lists (Keen Senses). Weapon Mastery's options are not
  stored on the class: they are every item with a weapon Mastery property
  in `RulesData.items`, filtered to melee-only when the class's own is
  (Barbarian).
- On `CreationDraft`, the matching field (`species_choices`,
  `class_choices`, `magic_initiate`, `background_equipment`) records what
  the player picked, as plain `Vec<String>` of the chosen options (even
  for a pick of 1), with `#[serde(default)]` so older drafts still
  deserialize.
- `creation::choices::validate_choice(path, kind, chosen, options, count)`
  is the one generic rule behind every such choice: nothing chosen yet is
  a `PendingChoice` (not an error — the draft is incomplete, not wrong);
  the wrong number chosen, a duplicate, or a value outside `options` is an
  `Issue` per problem, not just the first one found.

This keeps adding a new choice (a new feat, a subclass at a later level) a
data change — reading the SRD text more precisely, or widening a field —
rather than new per-species or per-class code.

## Dice, rules, and imported data are separate

These components have different responsibilities:

1. **SRD importer:** brings versioned reference data into the local database. The application can use a committed snapshot without calling the upstream data source at runtime. See the [SRD importer guide](srd/IMPORTER.md).
2. **Dice engine:** parses and evaluates supported dice expressions and computes their probability distributions. The API persists campaign rolls and applies visibility controls, though hidden-roll record filtering is incomplete; see the [backend API](../developer/api.md).
3. **Rules engine:** validates level 1 character creation choices and computes derived stats (see above); action resolution and level-up past level 1 are still to be implemented.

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
