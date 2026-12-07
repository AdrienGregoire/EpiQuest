# SRD importer

Fills the global catalog (`classes`, `class_levels`, `subclasses`, `backgrounds`,
`species`, `spells`, `class_spells`, `items`, `monsters`, `conditions`, `feats`,
`rules`) from the SRD 5.2 (CC-BY-4.0, see `docs/ATTRIBUTION.md`).

## Principle: two separate phases

```
             (network, rare)                    (offline, any time)
Open5e v2 ──── srd-import fetch ────▶ data/srd/srd-2024/ ──── srd-import import ────▶ PostgreSQL
                                      ├── manifest.json        (upsert by slug,
                                      ├── classes.json          one transaction)
                                      ├── subclasses.json
                                      ├── backgrounds.json
                                      ├── species.json
                                      ├── spells.json
                                      ├── items.json
                                      ├── monsters.json
                                      ├── conditions.json
                                      ├── feats.json
                                      ├── rules.json
                                      └── actions.json         (effect format, see MAPPER.md)
```

- **`fetch`** is the only command that touches the network. It normalizes
  Open5e data into **our own format** (`crates/srd/src/model.rs`) and writes it
  to `data/srd/<document>/`. These files are **committed to git**.
- **`import`** reads only these files. Once the snapshot is committed, the
  project no longer depends on Open5e (CI, docker, fresh install, offline).

## Commands

```bash
cargo run -p srd -- fetch            # refresh snapshot from Open5e
cargo run -p srd -- verify           # check checksums + content (no DB)
cargo run -p srd -- import           # import into $DATABASE_URL
cargo run -p srd -- import --dry-run # report what would change, then roll back
cargo run -p srd -- import --force   # re-run even if checksum already imported
cargo run -p srd -- status           # snapshot checksum vs last DB import
cargo run -p srd -- rehash           # after hand-editing SRD files
cargo run -p srd -- map              # re-map spells, weapons, monster actions (offline)
```

Options: `--document srd-2024` (default), `--dir <path>`, `--base-url <url>`.

## Versioned

| Level | Mechanism |
|-------|-----------|
| SRD version | One directory per document key: `srd-2014` (5.1), `srd-2024` (5.2) |
| Snapshot content | `manifest.json` → sha256 per file + global `checksum` |
| Snapshot format | `format_version` (`FORMAT_VERSION` in `model.rs`), checked on read |
| Code history | Snapshot is in git: a re-fetch shows up as a reviewable diff |
| DB history | Table `srd_imports`: document, checksum, counts, date of each import |
| Row origin | `source_document` + `content_hash` columns on each catalog table |

The checksum only depends on the content (never on dates), so re-fetching
unchanged data gives the same checksum and **writes nothing**.

## Replayable

- **Idempotent**: if the latest `srd_imports` row for the document has the same
  checksum, `import` is a no-op ("already up to date").
- **Upsert on `slug`**: `ON CONFLICT (slug) DO UPDATE ... WHERE content_hash IS DISTINCT FROM`.
  UUIDs never change, so `characters.class_id` etc. keep pointing to the right row.
  Unchanged rows are not rewritten.
- **All or nothing**: a single transaction; an error leaves the DB untouched.
- **Concurrency-safe**: `pg_advisory_xact_lock` serializes simultaneous imports.
- **Never deletes**: entries removed from the snapshot are reported as `stale`
  (they may be referenced by characters).

## Importing from SRD files instead of Open5e

The importer does not care where the files come from. To use another source
(SRD PDF conversion, homebrew, fixes):

1. Write the JSON files in the format of `model.rs` into `data/srd/<document>/`
   (copy `manifest.json` and set `"source": "manual"`).
2. `cargo run -p srd -- rehash` to recompute checksums.
3. `cargo run -p srd -- import --dir data/srd/<document>`.

Any edit made without `rehash` is rejected by `verify` / `import` (checksum mismatch).

## Open5e mapping notes

- Endpoints: `classes`, `species`, `spells`, `items` + `magicitems` (merged into `items`), `creatures` → `monsters`.
- Filter `document__key__in=<document>` **plus** a client-side filter on
  `document.key`: `magicitems` ignores `document__key` and returns SRD 5.1 entries.
- Slug = Open5e key without the `<document>_` prefix (`srd-2024_fireball` → `fireball`).
- Endpoints for character creation: `classes` (classes + subclasses), `backgrounds`, `species`.
- Spells, items, monsters: `data` keeps the full Open5e entry, minus `key`, `document`, `crossreferences`;
  the fields needed for queries are also real columns (see below).
- Classes, subclasses, backgrounds, species: `data` is **our typed format**
  (`ClassData`, `SubclassData`, `BackgroundData`, `SpeciesData`), not the raw entry.
- Species `speed` / `sizes` are parsed from the `SPEED` / `SIZE` traits.

## Character creation data (levels 1 → 5)

`MAX_LEVEL` (`crates/srd/src/model.rs`) sets how many levels are imported (5).

| Data | Source in Open5e | Result |
|------|------------------|--------|
| Proficiencies, saves, skills, starting equipment | `CORE_TRAITS_TABLE` (markdown table) | `classes.data` |
| Features per level | `CLASS_LEVEL_FEATURE` + `gained_at` | `class_levels.features` |
| Proficiency bonus | `PROFICIENCY_BONUS` | `class_levels.proficiency_bonus` |
| Spell slots | `SPELL_SLOTS` (`1st`…`9th`), Warlock: `Spell Slots` + `Slot Level` | `class_levels.spell_slots` |
| Rages, cantrips, sneak attack… | `CLASS_TABLE_DATA` | `class_levels.columns` |
| Subclass features (level 3) | subclass entries (`subclass_of`) | `subclasses.data.features` |
| Ability scores, skills, tool, feat, equipment | background `benefits` | `backgrounds.data` |

Parsing lives in `crates/srd/src/creation.rs`:

- **Canonical comparison**: the SRD text comes from a PDF extraction
  (`Leather Ar mor`, `Na ture`), so names are compared lowercase without spaces
  or punctuation.
- **Saving throws** come from the core table: Open5e's `saving_throws` field is
  wrong for some classes (Fighter).
- **Starting equipment** `"(A) Chain Mail, 8 Javelins, and 4 GP; or (B) 155 GP"`
  → options `A`/`B` with gold, and each line linked to `items.slug`
  (plural, `"X, Y"` ↔ `"Y X"` and bundle forms handled: `20 Arrows` = 1 × `Arrows (20)`).
  Generic lines (`Holy Symbol`, `Musical Instrument of your choice`) get `choices`.
- `srd-import fetch` lists the lines that could not be linked. With SRD 5.2 there
  are 5, all missing from the Open5e catalog (`Spellbook`, `Arcane Focus (orb)`…).

## Spells, magic items, monsters, conditions, feats, rules

| Data | Source in Open5e | Result |
|------|------------------|--------|
| Spell lists | spell `classes` | `class_spells` (8 classes, e.g. 218 Wizard spells) |
| Concentration / ritual | spell flags | `spells.concentration`, `spells.ritual` |
| Magic items | `magicitems` (760, including variants such as `+1 Longsword`) | `items` with `is_magic`, `rarity`, `requires_attunement` |
| Monster stats | `armor_class`, `hit_points`, `hit_dice`, `experience_points` | `monsters` columns (full stat block stays in `data`) |
| Conditions | `conditions` of the **`core`** document, description of `srd-2024` | `conditions` (15) |
| Feats | `feats` | `feats` (17), linked from `backgrounds.data.feat_slug` |
| Rules glossary | `rulesets` and their nested `rules` | `rules` (11 chapters, 67 sections) |

- Conditions are not attached to `srd-2024` in Open5e: they belong to its `core`
  document with one description per source. Only those with a `srd-2024`
  description are kept.
- Rule order uses the position in the list, because Open5e `index` values are
  not unique (`Exploration` has two sections with index 3).
- `class_spells` follows the same rule as `class_levels`: rewritten for a spell
  only when the spell changed (or on `--force`).
- Validation rejects a spell referencing an unknown class, a background
  referencing an unknown feat and attunement on a mundane item.

## Actions in the effect format

`fetch` and `map` convert spells, weapons and monster actions into the
[generic effect format](../effects.md) (`actions.json`, table `srd_actions`).
See the [SRD mapper](MAPPER.md).

## Known limits

- Open5e gaps are imported as is: no `Bard Subclass` feature at level 3, typo
  `Unarmoed Movement` (Monk), no Arcane Focus / Spellbook items. Fix them by
  hand in the JSON files + `rehash` if needed.

- `slug` is globally unique: importing `srd-2014` **and** `srd-2024` would make
  their common slugs (`fireball`...) overwrite each other. A multi-document
  catalog needs a `UNIQUE (source_document, slug)` constraint instead.
