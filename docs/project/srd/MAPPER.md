# SRD to effect format mapper

The mapper converts the imported SRD entries into the
[generic effect format](../effects.md): spells, weapon attacks and monster
actions. It has **no code for a specific spell or monster**. It only applies
generic rules to the structured fields of the SRD data and to the standard
wording of the SRD 5.2. What these rules cannot express is either corrected
by hand **as data** (overrides) or left to the game master.

Code: `crates/srd/src/mapper/`. Output: `data/srd/<document>/actions.json`
(part of the versioned snapshot), imported into the `srd_actions` table.

## Pipeline

```
spells.json ─┐
items.json  ─┼─ generic rules ─▶ validation (rules crate) ─▶ coverage ─┐
monsters.json┘                                                        ├─▶ actions.json ─▶ srd_actions
                     data/srd/overrides/<document>/actions/*.json ─────┘
```

```bash
cargo run -p srd -- fetch   # download, normalize, map (network)
cargo run -p srd -- map     # re-map the committed snapshot (offline)
cargo run -p srd -- import  # import everything, srd_actions included
```

`map` prints the coverage per source:

```
actions      full  partial  manual  curated  total
monster       288      241     460        0    989
spell         109       36     192        2    339
weapon         52        0       0        0     52
```

## Coverage

Every mapped entry has a coverage level and, unless it is `full`, notes that
explain what is missing.

| Coverage | Meaning | In play |
|----------|---------|---------|
| `full` | Every mechanic of the entry is in the action. | Resolved by the engine. |
| `partial` | The action is valid but part of the text is not modelled (conditional rider, extra damage type, upcasting...). | Resolved by the engine; the GM completes the rest with a manual effect. |
| `manual` | No attack, saving throw, damage, healing or condition to resolve (utility spells, multiattack, spellcasting...). `action` is empty. | Description only, handled by the GM. |
| `curated` | Written by hand in an override. | Resolved by the engine. |

Every action is validated by the rules crate before being stored: an invalid
mapping is dropped (coverage `manual`) with the validation errors as notes.

## Generic rules

### Spells

| Source | Result |
|--------|--------|
| `saving_throw_ability` | `saving_throw` against `@spell_dc` |
| text "spell attack" | `attack` with `@spell_attack` (melee for touch/self range, ranged otherwise) |
| neither | `automatic` |
| `damage_roll` + `damage_types` | `damage` |
| `damage_roll` without type + "regains … Hit Points" | `healing` |
| `damage_roll` without type + "Temporary Hit Points" | `temporary_hit_points` |
| "plus your spellcasting ability modifier" | `+ @spell_mod` added to the roll |
| "half as much damage" | `half_damage` on a successful save |
| "has / have the X condition" | `condition` (X among the SRD conditions) |
| "repeats the save at the end of each of its turns" | `repeat_save` |
| `casting_options` per slot level ("8d6", "9d6"…) | `per_slot_level` (increment checked on every level) |
| `casting_options` at levels 5/11/17 (×2/×3/×4) | `cantrip_scaling` |
| "one additional creature/Humanoid for each slot level" | `targeting.multiple` with `per_slot_level` ("up to three creatures" gives the base count) |
| `shape_type` + `shape_size`, or "N-foot-long, N-foot-wide Line" | `targeting.area` (from the caster for a Self range) |
| `range_text`, `duration`, `casting_time`, `concentration`, level | range, duration, activation, concentration, spell slot cost |

### Weapons

One attack per way of using the weapon, bonus `@prof + @str` (melee),
`@dex` (Ammunition) or `@finesse` (Finesse):

| Property | Result |
|----------|--------|
| Ammunition `Range 150/600` | ranged attack, `range.normal` / `range.long` |
| Thrown `Range 20/60` | extra action `weapon:<slug>:thrown` |
| Versatile `1d10` | extra action `weapon:<slug>:two-handed` |
| Reach | melee range 10 ft instead of 5 |

Mastery properties (Topple, Sap…) and Heavy, Light, Loading… are rules of the
character sheet and the class features; they are listed in the notes.

### Monster actions

| Source | Result |
|--------|--------|
| `attacks[0]` (`to_hit_mod`, dice, bonus, type, reach / range) | `attack` with fixed bonus and damage, extra damage included |
| "Ability Saving Throw: DC n, targets. Failure: … Success: …" | `saving_throw` with fixed DC |
| targets "60-foot-long, 5-foot-wide Line", "15-foot Cone", "Emanation" | area from the monster |
| targets "20-foot-radius Sphere … within N feet", "Cube", "Cylinder" | area on a point in range |
| targets "one creature … within N feet" | single target, range N |
| Failure "N (XdY) Type damage", "has the X condition" | `damage`, `condition` |
| condition "until the end/start of …", "for 1 minute" | condition duration (1 round, 1 minute), otherwise `special` |
| Success "Half damage." | `half_damage` |
| `usage_limits` Recharge 5-6 / 3/Day | `cost` `recharge` / `per_day` |
| `action_type` bonus, reaction, legendary (+ `legendary_action_cost`) | activation, `uses` of `legendary-actions` |

An action is `partial` when a sentence of its text is not explained by the
mapped effects, when the text has more damage phrases than mapped, or when a
sentence is conditional ("if", "unless", "instead", "while", "whenever").

## Open5e data that is not trusted

- `attack_roll` is wrong for 24 spells (Bless, Hex, Faerie Fire…): an attack
  is only mapped when the text describes a spell attack.
- `damage_types` also lists resistances (Stoneskin, Aura of Life): without a
  `damage_roll`, no damage is mapped.
- `target_count` is always 1: target counts come from the upcasting text.
- `shape_size` of a line is its width (Lightning Bolt: 5): the text gives both
  sizes.
- Monster attacks: when there is no extra damage, the main damage type is in
  `extra_damage_type` (350 attacks).

## Overrides

When the data cannot give the right result, the fix is a JSON file, never
code. One file per action in `data/srd/overrides/<document>/actions/`:

```json
{
  "slug": "spell:bless",
  "note": "Why the generic mapping is not enough.",
  "action": { "format_version": 1, "name": "Bless", "...": "..." }
}
```

The action is validated like any other; an override whose slug does not exist
any more is an error. Current overrides: `spell:bless` (wrong Open5e data),
`spell:magic-missile` (number of darts only in the text). Then run
`cargo run -p srd -- map` and commit `actions.json`.

## Tests

`crates/srd/tests/mapper.rs` runs the mapper on the committed snapshot:

- the generic rules reproduce **exactly** the hand-written examples of the
  format (Fireball, Fire Bolt, Cure Wounds, Hold Person, Longsword, Goblin
  Warrior scimitar);
- every mapped action is valid, every `partial` / `manual` entry has a note;
- the mapping is deterministic and `actions.json` is up to date with the code
  and the overrides (`map` must be run after a change);
- minimum coverage: every weapon, every spell with a typed damage roll.

Unit tests cover the SRD wording readers, the upcasting computation and the
monster stat block grammar.
