# Field dictionary

PostgreSQL schema documentation.
Migrations: `crates/api/migrations/0001` → `0016`.

## Conventions
| Rule | Detail |
|------|--------|
| PK | `id UUID PRIMARY KEY DEFAULT gen_random_uuid()` |
| Timestamps | `TIMESTAMPTZ NOT NULL DEFAULT NOW()` |
| Flexible SRD data | `data JSONB NOT NULL DEFAULT '{}'` |
| Naming | English (consistent with `users`, `campaigns`) |
| Cascade | deleting a campaign removes related entities |

## Relations
    users
     └── campaigns (gm_id)
           ├── campaign_members / campaign_invites
           ├── characters
           │     ├── character_spells → spells
           │     └── character_items  → items
           ├── maps
           │     ├── map_layers
           │     └── pawns → characters? / monsters?
           ├── encounters → combats
           ├── campaign_notes ⇄ campaign_note_links
           └── rolls → combats? / characters?
    Global catalog:
      classes
       ├── class_levels (1 → 5)
       ├── subclasses
       └── class_spells → spells
      backgrounds (→ feats by data.feat_slug), species, items, monsters,
      conditions, feats, rules

---

## Existing tables

### `users` `0001`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| username | VARCHAR(50) | UNIQUE NOT NULL | Display name |
| email | TEXT | UNIQUE NOT NULL | Email |
| password_hash | TEXT | NOT NULL | Password hash |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |

### `sessions` `0002`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| user_id | UUID | FK → users CASCADE | Owner |
| token_hash | TEXT | UNIQUE NOT NULL | Session token hash |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| expires_at | TIMESTAMPTZ | NOT NULL | Expiration |
| revoked_at | TIMESTAMPTZ | NULL | Revocation time |

### `campaigns` `0003`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| gm_id | UUID | FK → users CASCADE | Game master |
| name | VARCHAR(100) | NOT NULL | Campaign name |
| description | TEXT | NOT NULL DEFAULT '' | Description |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Updated at |

### `campaign_members` / `campaign_invites` `0004`
Members use a composite PK (`campaign_id` + `user_id`). Invites use a unique `code`.

---

## SRD catalog
### `classes` `0005`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable SRD key (`fighter`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| hit_die | SMALLINT | NOT NULL | Hit die (6/8/10/12) |
| data | JSONB | NOT NULL DEFAULT '{}' | Features, saves… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |

### `species` `0005`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable SRD key (`elf`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| speed | INTEGER | NOT NULL | Movement speed |
| size | VARCHAR(20) | NOT NULL | Medium, Small… |
| data | JSONB | NOT NULL DEFAULT '{}' | Traits, ASI… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |

### `spells` `0006`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(150) | UNIQUE NOT NULL | Stable SRD key |
| name | VARCHAR(150) | NOT NULL | Spell name |
| level | SMALLINT | NOT NULL | 0 = cantrip, 1–9 |
| school | VARCHAR(50) | NOT NULL | Magic school |
| casting_time | TEXT | NOT NULL | Casting time |
| range | TEXT | NOT NULL | Range |
| duration | TEXT | NOT NULL | Duration |
| components | TEXT | NOT NULL DEFAULT '' | V/S/M |
| data | JSONB | NOT NULL DEFAULT '{}' | Description, upcast… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
Index: `spells_level_idx (level)`

### `items` `0006`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(150) | UNIQUE NOT NULL | Stable SRD key |
| name | VARCHAR(150) | NOT NULL | Item name |
| item_type | VARCHAR(50) | NOT NULL | weapon, armor, gear, magic… |
| rarity | VARCHAR(50) | NULL | common, rare… |
| data | JSONB | NOT NULL DEFAULT '{}' | Stats, effects… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
Index: `items_item_type_idx (item_type)`

### `monsters` `0006`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(150) | UNIQUE NOT NULL | Stable SRD key |
| name | VARCHAR(150) | NOT NULL | Monster name |
| challenge_rating | NUMERIC(5,3) | NOT NULL | CR (`0.125` = 1/8, widened in `0011`) |
| size | VARCHAR(20) | NOT NULL | Size |
| monster_type | VARCHAR(50) | NOT NULL | beast, undead… |
| data | JSONB | NOT NULL DEFAULT '{}' | Full stat block |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
Index: `monsters_cr_idx (challenge_rating)`
---
## Character

### `characters` `0007`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| owner_id | UUID | FK → users | Owner player |
| name | VARCHAR(100) | NOT NULL | Character name |
| class_id | UUID | FK → classes | Class |
| species_id | UUID | FK → species | Species |
| level | SMALLINT | NOT NULL DEFAULT 1 | Level |
| hp_current | INTEGER | NOT NULL | Current HP |
| hp_max | INTEGER | NOT NULL | Max HP |
| armor_class | INTEGER | NOT NULL DEFAULT 10 | AC |
| data | JSONB | NOT NULL DEFAULT '{}' | Abilities, skills… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Updated at |
Indexes: `characters_campaign_id_idx`, `characters_owner_id_idx`

### `character_spells` `0007`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| character_id | UUID | FK → characters CASCADE, PK | Character |
| spell_id | UUID | FK → spells CASCADE, PK | Spell |
| prepared | BOOLEAN | NOT NULL DEFAULT false | Prepared |

### `character_items` `0007`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| character_id | UUID | FK → characters CASCADE, PK | Character |
| item_id | UUID | FK → items CASCADE, PK | Item |
| quantity | INTEGER | NOT NULL DEFAULT 1 | Quantity |
---

## Map / VTT

### `maps` `0008`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| name | VARCHAR(100) | NOT NULL | Map name |
| width | INTEGER | NOT NULL | Width (cells) |
| height | INTEGER | NOT NULL | Height (cells) |
| grid_size | INTEGER | NOT NULL DEFAULT 70 | Pixels per cell |
| background_url | TEXT | NULL | Background image |
| data | JSONB | NOT NULL DEFAULT '{}' | Walls, fog… |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Updated at |
Index: `maps_campaign_id_idx`

### `map_layers` `0008`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| map_id | UUID | FK → maps CASCADE | Parent map |
| name | VARCHAR(100) | NOT NULL | Layer name |
| layer_type | VARCHAR(50) | NOT NULL | background, tokens, fog, walls, dm… |
| z_index | INTEGER | NOT NULL DEFAULT 0 | Draw order |
| visible | BOOLEAN | NOT NULL DEFAULT true | Visibility |
| data | JSONB | NOT NULL DEFAULT '{}' | Layer content |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
Index: `map_layers_map_id_idx`
Index: `map_layers_one_fog_per_map` `0015` (unique `map_id` where `layer_type = 'fog'`). The fog layer stores `data = {"revealed": [{"y", "x1", "x2"}]}`.

### `pawns` `0008`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| map_id | UUID | FK → maps CASCADE | Map |
| layer_id | UUID | FK → map_layers SET NULL, NULL | Layer |
| character_id | UUID | FK → characters SET NULL, NULL | Linked character |
| monster_id | UUID | FK → monsters SET NULL, NULL | Linked monster |
| name | VARCHAR(100) | NOT NULL | Token label |
| x | INTEGER | NOT NULL DEFAULT 0 | Grid X |
| y | INTEGER | NOT NULL DEFAULT 0 | Grid Y |
| rotation | REAL | NOT NULL DEFAULT 0 | Degrees |
| size | SMALLINT | NOT NULL DEFAULT 1 | Cells occupied |
| visible_to_players | BOOLEAN | NOT NULL DEFAULT true | Player visibility |
| data | JSONB | NOT NULL DEFAULT '{}' | Metadata |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Updated at |
Index: `pawns_map_id_idx`
---

## Encounter / combat / roll

### `encounters` `0009`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| map_id | UUID | FK → maps SET NULL, NULL | Linked map |
| name | VARCHAR(100) | NOT NULL | Name |
| status | VARCHAR(20) | NOT NULL DEFAULT 'draft' | draft / placed (dropped on `map_id`) / ready / active / completed |
| data | JSONB | NOT NULL DEFAULT '{}' | `monsters` (`slug`, `count`) and `party_levels` (empty: the campaign's characters) |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Created at |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Updated at |
Index: `encounters_campaign_id_idx`

### `combats` `0009`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| encounter_id | UUID | FK → encounters CASCADE | Encounter |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| map_id | UUID | FK → maps SET NULL, NULL | Map |
| status | VARCHAR(20) | NOT NULL DEFAULT 'active' | active / paused / ended |
| round | INTEGER | NOT NULL DEFAULT 1 | Current round |
| current_turn_index | INTEGER | NOT NULL DEFAULT 0 | Initiative index |
| started_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Start time |
| ended_at | TIMESTAMPTZ | NULL | End time |
| data | JSONB | NOT NULL DEFAULT '{}' | Initiative order, state |
Indexes: `combats_campaign_id_idx`, `combats_encounter_id_idx`

### `rolls` `0009`, `0010`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| combat_id | UUID | FK → combats SET NULL, NULL | Linked combat |
| user_id | UUID | FK → users | Who rolled |
| character_id | UUID | FK → characters SET NULL, NULL | Linked character |
| formula | TEXT | NOT NULL | e.g. `1d20+5` |
| total | INTEGER | NOT NULL | Final result |
| roll_type | VARCHAR(50) | NOT NULL | attack, save, check, damage, custom |
| visibility | VARCHAR(10) | NOT NULL DEFAULT 'public', CHECK IN ('public', 'private', 'hidden') | public: everyone, private: roller + GM, hidden: GM only (blind roll) |
| data | JSONB | NOT NULL DEFAULT '{}' | Dice breakdown |
| created_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Roll time |
Indexes: `rolls_campaign_id_idx`, `rolls_combat_id_idx`, `rolls_campaign_history_idx` (campaign_id, created_at DESC, id DESC)
---

## SRD import `0011`

### `srd_imports` `0011`
One row per successful import (see `docs/srd/IMPORTER.md`).
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| document | VARCHAR(50) | NOT NULL | SRD document key (`srd-2024`) |
| format_version | INTEGER | NOT NULL | Snapshot format version |
| checksum | VARCHAR(64) | NOT NULL | Snapshot checksum (sha256) |
| source | TEXT | NOT NULL | `open5e` or `manual` |
| counts | JSONB | NOT NULL DEFAULT '{}' | inserted / updated / unchanged / stale per table |
| imported_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Import time |
Index: `srd_imports_document_idx (document, imported_at DESC)`

### Columns added to `classes`, `species`, `spells`, `items`, `monsters` `0011`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| source_document | VARCHAR(50) | NULL | SRD document that produced the row (NULL = not imported) |
| content_hash | VARCHAR(64) | NULL | sha256 of the normalized entry, used to skip unchanged rows |
| updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Last change by the importer |

---

## Character creation data `0012`
Filled by the SRD importer (see `docs/srd/IMPORTER.md`), levels 1 → 5.
JSON shapes are the structs of `crates/srd/src/model.rs`.

### `backgrounds` `0012`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable SRD key (`acolyte`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| data | JSONB | NOT NULL DEFAULT '{}' | `BackgroundData`: ability_scores, skills, tool_proficiency, feat, starting_equipment |
| source_document | VARCHAR(50) | NULL | SRD document |
| content_hash | VARCHAR(64) | NULL | Importer hash |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |

### `subclasses` `0012`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| class_id | UUID | FK → classes CASCADE | Parent class |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable SRD key (`champion`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| data | JSONB | NOT NULL DEFAULT '{}' | `SubclassData`: desc, features `[{level, name, desc}]` (level ≤ 5) |
| source_document | VARCHAR(50) | NULL | SRD document |
| content_hash | VARCHAR(64) | NULL | Importer hash |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |
Index: `subclasses_class_id_idx (class_id)`

### `class_levels` `0012`
Class progression table, PK (`class_id`, `level`).
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| class_id | UUID | FK → classes CASCADE | Class |
| level | SMALLINT | NOT NULL, 1-20 | Character level (imported: 1 → 5) |
| proficiency_bonus | SMALLINT | NOT NULL | +2 … +3 |
| spell_slots | SMALLINT[] | NOT NULL DEFAULT '{}' | 9 values: slots of spell level 1 … 9 (Pact Magic included) |
| columns | JSONB | NOT NULL DEFAULT '{}' | Class columns: `rages`, `cantrips`, `prepared-spells`, `sneak-attack`… |
| features | JSONB | NOT NULL DEFAULT '[]' | Features gained at this level `[{name, desc, detail?}]` |

### `classes.data` / `species.data` since `0012`
- `classes.data` = `ClassData`: caster_type, primary_ability, saving_throws,
  skills `{count, from}`, weapon_proficiencies, armor_training, tool_proficiencies,
  hit points text, starting_equipment, feature_options.
- `species.data` = `SpeciesData`: sizes (`["Medium", "Small"]`), traits `[{name, desc}]`.
- `starting_equipment` = `[{label: "A", gold: 4, items: [{name, quantity, item_slug, choices?}]}]`;
  `item_slug` → `items.slug`, `choices` = items to pick from ("Holy Symbol").

---

## Remaining SRD `0013`
Filled by the SRD importer (see `docs/srd/IMPORTER.md`).

### `conditions` `0013`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable key (`grappled`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| description | TEXT | NOT NULL DEFAULT '' | SRD 5.2 rules text (markdown) |
| data | JSONB | NOT NULL DEFAULT '{}' | Extra fields (`icon`) |
| source_document / content_hash | VARCHAR | NULL | Importer metadata |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |

### `feats` `0013`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(100) | UNIQUE NOT NULL | Stable SRD key (`alert`) |
| name | VARCHAR(100) | NOT NULL | Display name |
| feat_type | VARCHAR(30) | NOT NULL | `Origin`, `General`, `Fighting Style`, `Epic Boon` |
| prerequisite | TEXT | NULL | `Level 4+`… (NULL = none) |
| data | JSONB | NOT NULL DEFAULT '{}' | `FeatData`: desc, benefits[], repeatable |
| source_document / content_hash | VARCHAR | NULL | Importer metadata |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |
Index: `feats_feat_type_idx (feat_type)`

### `rules` `0013`
Rules glossary, one row per section. `position` 0 = chapter introduction.
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(150) | UNIQUE NOT NULL | `combat_the-order-of-combat` |
| chapter_slug | VARCHAR(100) | NOT NULL | `combat` |
| chapter | VARCHAR(100) | NOT NULL | `Combat` |
| position | SMALLINT | NOT NULL | Order inside the chapter |
| name | VARCHAR(150) | NOT NULL | Section title |
| description | TEXT | NOT NULL DEFAULT '' | Rules text (markdown) |
| source_document / content_hash | VARCHAR | NULL | Importer metadata |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |
Index: `rules_chapter_idx (chapter_slug, position)`

### `class_spells` `0013`
Spell lists. PK (`class_id`, `spell_id`).
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| class_id | UUID | FK → classes CASCADE | Class |
| spell_id | UUID | FK → spells CASCADE | Spell |
Index: `class_spells_spell_id_idx (spell_id)`

### Columns added in `0013`
| Table | Field | Type | Description |
|-------|-------|------|-------------|
| spells | concentration | BOOLEAN NOT NULL DEFAULT false | Requires concentration |
| spells | ritual | BOOLEAN NOT NULL DEFAULT false | Can be cast as a ritual |
| items | is_magic | BOOLEAN NOT NULL DEFAULT false | Magic item |
| items | requires_attunement | BOOLEAN NOT NULL DEFAULT false | Needs attunement |
| monsters | armor_class | INTEGER NOT NULL DEFAULT 10 | AC |
| monsters | hit_points | INTEGER NOT NULL DEFAULT 1 | Average HP |
| monsters | hit_dice | TEXT NOT NULL DEFAULT '' | `20d10 + 40` |
| monsters | experience_points | INTEGER NOT NULL DEFAULT 0 | XP (0 for CR 0) |

Indexes: `spells_school_idx`, `items_is_magic_rarity_idx (is_magic, rarity)`, `monsters_monster_type_idx`.

---

## SRD actions `0014`

### `srd_actions` `0014`
Spells, weapons and monster actions in the [generic effect format](../effects.md),
produced by the [SRD mapper](../srd/MAPPER.md).
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| slug | VARCHAR(200) | UNIQUE NOT NULL | `spell:fireball`, `weapon:dagger:thrown`, `monster:goblin-warrior:scimitar` |
| source_kind | VARCHAR(20) | NOT NULL | `spell`, `weapon`, `monster` |
| source_slug | VARCHAR(150) | NOT NULL | Slug in `spells`, `items` or `monsters` |
| name | VARCHAR(150) | NOT NULL | Display name |
| coverage | VARCHAR(10) | NOT NULL, CHECK | `full`, `partial`, `manual`, `curated` |
| action | JSONB | NULL exactly when `manual` | The action (effect format) |
| notes | JSONB | NOT NULL DEFAULT '[]' | What is not modelled, and why |
| source_document / content_hash | VARCHAR | NULL | Importer metadata |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |
Index: `srd_actions_source_idx (source_kind, source_slug)`

---

## Campaign notes

Private records of the game master. No player route reads them.

### `campaign_notes` `0016`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| id | UUID | PK | Identifier |
| campaign_id | UUID | FK → campaigns CASCADE | Campaign |
| kind | VARCHAR(10) | NOT NULL, CHECK note / npc / place / quest | What the record describes |
| title | VARCHAR(150) | NOT NULL | Title |
| body | TEXT | NOT NULL DEFAULT '' | Free text, up to 20,000 characters |
| tags | TEXT[] | NOT NULL DEFAULT '{}' | Lowercase tags |
| data | JSONB | NOT NULL DEFAULT '{}' | Fields of the kind: npc `role`, `attitude`; place `region`; quest `status`, `reward` |
| created_at / updated_at | TIMESTAMPTZ | NOT NULL DEFAULT NOW() | Timestamps |
Indexes: `campaign_notes_campaign_kind_idx (campaign_id, kind)`, `campaign_notes_tags_idx` (GIN on `tags`)

### `campaign_note_links` `0016`
| Field | Type | Constraints | Description |
|-------|------|-------------|-------------|
| note_id | UUID | PK, FK → campaign_notes CASCADE | Record holding the link |
| linked_id | UUID | PK, FK → campaign_notes CASCADE | Record it points to, never itself |
Index: `campaign_note_links_linked_id_idx`, for the backlinks

---

## Ticket entity → table mapping
| Entity | Table |
|--------|-------|
| campaign | `campaigns` |
| character | `characters` |
| class | `classes`, `class_levels` |
| subclass | `subclasses` |
| background | `backgrounds` |
| species | `species` |
| spell | `spells`, `class_spells` |
| item / magic item | `items` (`is_magic`) |
| monster | `monsters` |
| action (spell, attack, monster action) | `srd_actions` |
| condition | `conditions` |
| feat | `feats` |
| rule | `rules` |
| map | `maps` |
| layer | `map_layers` |
| pawn | `pawns` |
| encounter | `encounters` |
| combat | `combats` |
| roll | `rolls` |
| note, NPC, place, quest | `campaign_notes`, `campaign_note_links` |
