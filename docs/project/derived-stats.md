# Derived stats

The rules engine computes the values of a character sheet from the choices of
the player and the imported SRD data: ability modifiers, proficiency bonus,
Armor Class, hit point maximum, saving throws, initiative, spellcasting (slots,
save DC, attack bonus) and carried weight.

Code: `crates/rules/src/stats/`. It is a pure library: no database, no
network. The API builds the input from the character and the SRD tables, calls
`rules::compute`, and returns the result.

```rust
let stats = rules::compute(&input)?; // Result<DerivedStats, Vec<StatsError>>
```

## Every value is explained

Each computed value comes with the terms it is made of, so the interface can
show how it was obtained and the GM can check it:

```json
"armor_class": {
  "total": 19,
  "parts": [
    { "source": "Chain Mail", "value": 16 },
    { "source": "Shield", "value": 2 },
    { "source": "Defense", "value": 1 }
  ]
}
```

## Input

| Field | Content | Comes from |
|-------|---------|------------|
| `level` | 1-20 | character |
| `abilities` | final scores (`str` … `cha`), 1-30 | character (species, background, ability score improvements applied) |
| `class` | `hit_die`, `saving_throws`, `armor_training`, `spellcasting` (`ability`, 9 slot counts) | `classes`, `class_levels`, feature rules |
| `hit_points` | `{ "method": "average" }` or `{ "method": "rolled", "rolls": [5, 2] }` (one roll per level after the 1st) | character |
| `size` | `tiny` … `gargantuan` (default `medium`) | species |
| `equipment` | `name`, `quantity`, `weight_lb`, `equipped`, `armor?` (`category`, `base_ac`, `adds_dex`, `dex_cap`, `strength_required`, `stealth_disadvantage`) | `items` |
| `currency` | `cp`, `sp`, `ep`, `gp`, `pp` | character |
| `modifiers` | features that change stats, with their `source` | feature rules |

`rules::stats::srd` converts the SRD rows (`classes.data`,
`class_levels.spell_slots`, `items`) into this input; it also fixes the Open5e
Shield, listed there as heavy armor.

## Rules applied (SRD 5.2)

| Value | Rule |
|-------|------|
| Ability modifier | `floor((score - 10) / 2)` |
| Proficiency bonus | `2 + (level - 1) / 4`: +2 (1-4), +3 (5-8), +4 (9-12), +5 (13-16), +6 (17-20) |
| Armor Class | Best base among: worn armor (`base_ac` + DEX, capped for medium armor, none for heavy), or without armor `10 + DEX` and the `armor_class_formula` features (Unarmored Defense…, only if their shield condition is met). Then + shield + `armor_class_bonus` (Defense only while wearing armor). Formulas never stack. |
| Hit point maximum | Level 1: hit die maximum + CON. Each next level: fixed value (`die / 2 + 1`) or the roll, + CON, **at least 1 per level**. + `hit_points_per_level` × level. The current CON applies to every level. |
| Saving throws | ability modifier + proficiency bonus if proficient (class or `saving_throw_proficiency`) + `saving_throw_bonus` |
| Initiative | DEX + `initiative_bonus` (+ proficiency bonus with `initiative_proficiency`, Alert) |
| Spellcasting | save DC `8 + proficiency + modifier`, attack bonus `proficiency + modifier`, slots of the class at this level (Pact Magic included) |
| Carried weight | items × quantity + coins / 50 (lb) |
| Carrying capacity | STR × 15, push / drag / lift STR × 30; × 0.5 for Tiny, × 2 per size above Medium |

### Warnings

Not errors: the stats are computed, and `warnings` tells the player what the
rules imply.

- Heavy armor without the required Strength: `speed_penalty_ft` = 10.
- Armor or shield without training: Disadvantage on Strength and Dexterity d20
  tests, no spellcasting.
- Carried weight above the capacity.
- `stealth_disadvantage` is set by the worn armor.

### Errors

The input is rejected, with the faulty field: level outside 1-20, score
outside 1-30, hit die other than d6/d8/d10/d12, wrong number of rolled hit
points or a roll above the die, several armors worn, several shields wielded,
spell slots not given for the 9 levels, negative weight.

## Feature rules are data

The SRD data has no structured field for the spellcasting ability of a class,
nor for the features that change derived stats. They are described in
`crates/rules/data/srd-2024-features.json` (embedded in the binary), with the
same stat modifiers as the input:

| Source | Feature | Modifier |
|--------|---------|----------|
| Barbarian 1 | Unarmored Defense | `armor_class_formula` 10 + DEX + CON, shield allowed |
| Monk 1 | Unarmored Defense | `armor_class_formula` 10 + DEX + WIS, no shield |
| Draconic Sorcery 3 | Draconic Resilience | `armor_class_formula` 10 + DEX + CHA, `hit_points_per_level` 1 |
| Dwarf | Dwarven Toughness | `hit_points_per_level` 1 |
| Feat | Defense | `armor_class_bonus` +1 while wearing armor |
| Feat | Alert | `initiative_proficiency` |
| Casters | Spellcasting | `spellcasting_ability`: INT (wizard), WIS (cleric, druid, ranger), CHA (bard, paladin, sorcerer, warlock) |

`FeatureRules::modifiers` selects what applies to a character (class,
subclass, species, feats, level). Adding a feature is a change of this file,
not of the engine.

## Reference characters

`crates/rules/tests/derived_stats.rs` builds characters from the real SRD 5.2
snapshot and checks every value against a hand calculation written next to
it:

| Character | Checks |
|-----------|--------|
| Fighter 1, human, Defense | Heavy armor + shield + Defense (AC 19), weight with coins |
| Wizard 5, elf | Unarmored AC, average hit points, spell DC 15 / +7, slots 4/3/2 |
| Barbarian 3, dwarf | Unarmored Defense with shield (AC 17), Dwarven Toughness (HP 38) |
| Monk 2 | Unarmored Defense lost with a shield, untrained shield warning |
| Cleric 1, dwarf | Medium armor Dexterity cap (AC 18), Wisdom spellcasting |
| Sorcerer 3, Draconic | Draconic Resilience AC and HP, rolled hit points |
| Warlock 5 | Pact Magic slots (two 3rd-level slots) |

Plus heavy armor without Strength or training, Alert, over capacity, the
"1 hit point per level" minimum, invalid inputs and reading the input from
JSON.

```bash
cargo test -p rules --test derived_stats
```

Multi-level reference fixtures (levels 1 through 5 for Fighter, Wizard, Rogue,
Paladin, Warlock, Ranger, Bard and Druid) live in
`crates/rules/fixtures/characters/*.json` and are checked against every
computed value and breakdown invariant by `crates/rules/tests/reference_characters.rs`:

```bash
cargo test -p rules --test reference_characters
```

## Not covered yet

- Multiclassing (one class per character, like the `characters` table).
- Skills and passive Perception (they need the chosen proficiencies).
- Magic item bonuses: they use the same `modifiers` once items declare them.
