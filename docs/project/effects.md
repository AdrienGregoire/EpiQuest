# Generic effect format

Rules are data, not code. Every spell, weapon attack, class feature or monster
action is described as an **action** made of a few **generic effects**. The
rules engine interprets these fields; it never parses the natural-language text
of a spell. Anything the format cannot express is added by the game master
with the same effect types, plus a free effect.

The format follows annex A4 of the project brief. It is implemented in
`crates/rules/src/effect/` and every example below is a tested fixture in
`crates/rules/fixtures/`.

!!! info "Scope"
    This page defines and validates the format. Resolving an action in combat
    (rolling, applying resistances, updating hit points, the GM review and the
    journal) is the job of the combat engine and is documented separately when
    implemented.

## Overview

```
Action
├── source        spell / weapon / feature / item / monster (+ SRD slug, spell level)
├── activation    action, bonus_action, reaction…
├── cost          spell slot, uses of a feature
├── range         self, touch, feet, sight, unlimited
├── targeting     self, single, multiple, area (sphere, cone, line, cube, cylinder, emanation)
├── resolution    automatic │ attack vs AC │ saving throw vs DC
│   └── effects   on_hit / on_miss │ on_fail / on_success │ effects
│       └── damage, half_damage, healing, temporary_hit_points,
│           condition, modifier, custom (free effect)
├── duration      instantaneous, rounds, minutes, hours, until rest…
└── concentration true / false
```

## Example: Fireball

```json
{
  "format_version": 1,
  "name": "Fireball",
  "source": { "kind": "spell", "slug": "fireball", "spell_level": 3 },
  "activation": "action",
  "cost": [{ "kind": "spell_slot", "level": 3 }],
  "range": { "kind": "feet", "normal": 150 },
  "targeting": {
    "kind": "area",
    "area": { "shape": "sphere", "radius_ft": 20 },
    "origin": "point"
  },
  "resolution": {
    "kind": "saving_throw",
    "ability": "dex",
    "dc": "@spell_dc",
    "on_fail": [
      { "type": "damage", "formula": "8d6", "damage_type": "fire", "per_slot_level": "1d6" }
    ],
    "on_success": [{ "type": "half_damage" }]
  },
  "duration": { "kind": "instantaneous" },
  "concentration": false,
  "description": "A bright streak flashes from you to a point you choose…"
}
```

Compared with the annex example: the effects are attached to their outcome
inside `resolution` (an attack cannot have `on_fail`), upcasting is carried by
the effect it increases (`per_slot_level`), and distances are in feet like the
SRD data (the interface converts: 1 square = 5 ft = 1.5 m).

## Action fields

| Field | Required | Description |
|-------|----------|-------------|
| `format_version` | yes | `1`. Bumped on breaking changes of the format. |
| `name` | yes | Display name. |
| `source` | yes | `{ kind, slug?, spell_level? }`. `kind`: `spell`, `weapon`, `feature`, `item`, `monster`. `slug` points to the SRD catalog (`spells.slug`…). `spell_level` is required for spells (`0` = cantrip) and forbidden otherwise. |
| `activation` | yes | `action`, `bonus_action`, `reaction`, `legendary_action`, `free`, `minute`, `hour`. |
| `cost` | no | List of `{ "kind": "spell_slot", "level": 3 }` (minimum slot; a higher slot upcasts) `{ "kind": "uses", "resource": "second-wind", "amount": 1 }`, `{ "kind": "recharge", "min_roll": 5 }` (monster "Recharge 5-6") or `{ "kind": "per_day", "uses": 3 }` ("3/Day"). |
| `range` | yes | `{ "kind": "self" }`, `touch`, `{ "kind": "feet", "normal": 80, "long": 320 }`, `sight`, `unlimited`. |
| `targeting` | yes | See [Targeting](#targeting). |
| `resolution` | yes | See [Resolution](#resolution). |
| `duration` | yes | See [Durations](#durations). |
| `concentration` | no | `true` if the spell requires concentration (default `false`). |
| `description` | no | SRD text shown to the players. Never interpreted. |

Unknown fields are rejected, so a typo (`damge_type`) is an error instead of
being silently ignored.

## Targeting

| `kind` | Fields | Example |
|--------|--------|---------|
| `self` | | False Life, Second Wind |
| `single` | `filter?` | Fire Bolt, Cure Wounds |
| `multiple` | `count`, `per_slot_level?`, `same_target_allowed?`, `filter?` | Bless (3, +1 per slot), Magic Missile (3 darts, same target allowed) |
| `area` | `area`, `origin?` | Fireball |

`filter`: `creature` (default), `humanoid` (Hold Person), `ally`, `enemy`.

Area shapes (`area.shape`), sizes in feet: `sphere {radius_ft}`,
`cone {length_ft}`, `line {length_ft, width_ft}`, `cube {size_ft}`,
`cylinder {radius_ft, height_ft}`, `emanation {distance_ft}`.
`origin`: `point` (default, a point in range) or `self` (cones and lines
starting from the user). All creatures in the area are targets, allies
included; the GM can add or remove targets before applying.

## Resolution

| `kind` | Fields | Effect lists |
|--------|--------|--------------|
| `automatic` | | `effects` |
| `attack` | `attack`: `melee_weapon`, `ranged_weapon`, `melee_spell`, `ranged_spell`; `bonus`: formula | `on_hit`, `on_miss` |
| `saving_throw` | `ability`: `str` `dex` `con` `int` `wis` `cha`; `dc`: formula | `on_fail`, `on_success` |

An attack rolls d20 + `bonus` against the target's Armor Class; a natural 20 is
a critical hit and the engine rolls the damage dice twice. `bonus` and `dc`
must be fixed values (no dice): `"@spell_attack"`, `"@prof + @str"`, `"4"`,
`"@spell_dc"`, `"13"`.

## Effects

The seven effect types required by the brief. Each effect is an object with a
`type` field.

| `type` | Fields | Meaning |
|--------|--------|---------|
| `damage` | `formula`, `damage_type`, `per_slot_level?`, `cantrip_scaling?` | Damage of one type. Resistance, vulnerability and immunity of the target are applied by the engine. |
| `half_damage` | | Half of the damage of `on_fail`. Only in `saving_throw.on_success`. |
| `healing` | `formula`, `per_slot_level?` | Hit points regained. |
| `temporary_hit_points` | `formula`, `per_slot_level?` | Temporary hit points (they do not stack: the higher value is kept). |
| `condition` | `condition`, `level?`, `duration?`, `repeat_save?` | An SRD condition. Without `duration`, it lasts as long as the action. `repeat_save`: `start_of_turn` / `end_of_turn`, the target repeats the save and ends the condition on a success. `level`: exhaustion only (1-6). |
| `modifier` | `applies_to`, `ability?`, `value`, `duration?` | Temporary modifier. `applies_to`: `attack_rolls`, `damage_rolls`, `saving_throws`, `ability_checks`, `armor_class`, `speed`. `value`: `{ "kind": "bonus", "formula": "1d4" }`, `advantage`, `disadvantage` (d20 tests only). `ability` restricts saves or checks to one ability. |
| `custom` | `name`, `description?`, `trigger`, `duration?`, `effects?` | Free effect. `trigger`: `on_apply`, `start_of_turn`, `end_of_turn`, `manual`. Nested `effects` are applied on each trigger. |

`damage_type`: `acid`, `bludgeoning`, `cold`, `fire`, `force`, `lightning`,
`necrotic`, `piercing`, `poison`, `psychic`, `radiant`, `slashing`, `thunder`.

`condition`: `blinded`, `charmed`, `deafened`, `exhaustion`, `frightened`,
`grappled`, `incapacitated`, `invisible`, `paralyzed`, `petrified`,
`poisoned`, `prone`, `restrained`, `stunned`, `unconscious` (slugs of the
`conditions` table).

### Upcasting and cantrips

- `per_slot_level` (damage, healing, temporary hit points): added once per
  slot level above the spell level. Fireball `"1d6"`, Cure Wounds `"2d8"`,
  False Life `"5"`.
- `targeting.per_slot_level`: extra targets per slot level (Bless, Hold Person,
  Magic Missile darts).
- `cantrip_scaling: true`: the dice count is multiplied by 2, 3 and 4 at
  character levels 5, 11 and 17 (Fire Bolt `1d10` → `2d10` at level 5).

## Formulas

A formula is a dice expression of the dice engine (`crates/dice`) that
may reference variables of the creature using the action:

| Variable | Value |
|----------|-------|
| `@str` `@dex` `@con` `@int` `@wis` `@cha` | Ability modifiers |
| `@prof` | Proficiency bonus |
| `@level` | Class level for a class feature, character level otherwise |
| `@spell_mod` | Spellcasting ability modifier |
| `@spell_attack` | Spell attack bonus (`@prof + @spell_mod`) |
| `@spell_dc` | Spell save DC (`8 + @prof + @spell_mod`) |
| `@finesse` | Higher of `@str` and `@dex` (Finesse weapons) |

Examples: `"8d6"`, `"2d8 + @spell_mod"`, `"1d10 + @level"`, `"@prof + @str"`.
Validation replaces each variable by `0` and parses the result with the dice
engine, so a formula accepted here is always rollable. An unknown variable
lists the known ones.

## Durations

`{ "kind": … }` with `instantaneous`, `rounds {count}`, `minutes {count}`,
`hours {count}`, `until_rest {rest: short|long}`, `until_dispelled`,
`special`. In combat, 1 round = 6 seconds and 1 minute = 10 rounds.
`special` means the engine cannot tell when it ends: the GM ends it.

The action `duration` is the spell duration. A `condition`, `modifier` or
`custom` effect without its own `duration` lasts as long as the action, and
ends early if concentration is broken.

## Effects added by the GM

The "Add an effect" tool (annexes A1 and A2) uses the same `Effect` objects,
applied by hand to the targets chosen by the GM: a condition, damage, healing,
a temporary modifier, or a free effect. The example of the brief, a creature
hit by a Fireball that "catches fire" and takes 1d4 damage per turn for
2 turns:

```json
{
  "type": "custom",
  "name": "On fire",
  "description": "The target caught fire: it takes 1d4 fire damage at the start of each of its turns.",
  "trigger": "start_of_turn",
  "duration": { "kind": "rounds", "count": 2 },
  "effects": [{ "type": "damage", "formula": "1d4", "damage_type": "fire" }]
}
```

They are checked with `validate_manual_effect`: since there is no action
around them, a turn trigger needs its own duration.

## Validation rules

`Action::from_json` parses and validates; every error carries the path of the
faulty field and all errors are reported at once:

```
invalid action:
  - resolution.on_fail[0].formula: unknown variable @wisdom in '2d8 + @wisdom' (known: @str, @dex, …)
  - concentration: concentration needs a duration longer than instantaneous
```

| Rule | Error path |
|------|------------|
| `format_version` is supported | `format_version` |
| A spell has `spell_level` 0-9, other sources have none | `source.spell_level` |
| A spell slot is 1-9, at least the spell level; cantrips use no slot | `cost[i]` |
| Formulas use known variables and valid dice | `….formula` |
| `dc` and attack `bonus` contain no dice | `resolution.dc`, `resolution.bonus` |
| `half_damage` only in `on_success`, after damage in `on_fail` | `resolution.on_success[i]` |
| `per_slot_level` only for spells of level 1+, `cantrip_scaling` only for cantrips | `….per_slot_level` |
| Known condition; `level` only for exhaustion, 1-6 | `….condition`, `….level` |
| `repeat_save` only with a saving throw resolution | `….repeat_save` |
| Advantage/disadvantage only on attack rolls, saves and checks | `….value` |
| A turn-triggered free effect has a non-instantaneous duration | `….duration` |
| Free effects are not nested | `….effects[i]` |
| Concentration needs a non-instantaneous duration | `concentration` |
| Timed durations, counts, ranges and area sizes are > 0 | various |
| At least one effect on hit / on fail / automatic | `resolution.…` |

## Examples

| Fixture | Shows |
|---------|-------|
| `fireball.json` | Area, saving throw, half damage, upcasting |
| `fire-bolt.json` | Spell attack, cantrip scaling |
| `magic-missile.json` | Automatic hit, several darts on the same target |
| `cure-wounds.json` | Healing with a variable, upcasting |
| `hold-person.json` | Condition, repeated save, concentration, extra targets |
| `bless.json` | Modifiers on attacks and saves, concentration |
| `false-life.json` | Temporary hit points, flat upcasting |
| `longsword.json` | Weapon attack with ability modifiers |
| `goblin-scimitar.json` | Monster attack with fixed bonus |
| `second-wind.json` | Class feature with limited uses |
| `manual/on-fire.json` | GM free effect with a turn trigger |

## Not covered (handled by the GM)

The format targets the large majority of SRD actions, not all of them. These
cases stay in `description` and are applied by the GM with a manual effect:

- conditional extra damage ("+1d4 if the attack roll had Advantage" of the
  Goblin Warrior, Sneak Attack conditions);
- choices made when casting (damage type of Chromatic Orb, ancestry of a
  Dragonborn breath weapon): one action per choice can be defined instead;
- summons, illusions, terrain changes, movement effects (push, teleport);
- effects that depend on the target's state (creature type, current hit points).

See the [decision record](decisions/0001-generic-effect-format.md) for the
reasons behind the main choices.

The SRD entries are converted to this format by the
[SRD mapper](srd/MAPPER.md).
