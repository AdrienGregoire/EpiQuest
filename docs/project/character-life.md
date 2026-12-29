# Character life

During play, a character's sheet changes: hit points and temporary hit points,
Short and Long Rests, expended spell slots, inventory, money and notes. The
rules engine applies these changes with the SRD 5.2 rules.

Code: `crates/rules/src/life/`. Like the rest of the engine it is a pure
library; the API stores the state and calls it.

## State and limits

`CharacterState` is what changes during play:

| Field | Content |
|-------|---------|
| `hit_points` | current hit points, from 0 to the maximum |
| `temporary_hit_points` | buffer lost before the hit points |
| `dead` | killed by massive damage |
| `hit_dice_spent` | Hit Point Dice spent on Short Rests |
| `spell_slots_expended` | expended slots of spell level 1 to 9 |
| `inventory` | `{ item_id?, name, quantity, weight_lb, equipped, armor? }` |
| `currency` | `cp`, `sp`, `ep`, `gp`, `pp` |
| `notes` | `{ title, body }` |

`Limits` is what it depends on, from the character sheet: hit point maximum,
hit die, level (number of Hit Point Dice), Constitution modifier, spell slots
of the level and whether the class uses Pact Magic.
`Limits::for_character` builds them from a created or leveled up character.
After a level up, `CharacterState::clamp` brings the state back within the new
limits.

`status()` gives `unharmed`, `wounded`, `bloodied` (half the hit points or
fewer), `unconscious` (0 hit points) or `dead`; `equipment()` gives the
inventory to the [derived stats](derived-stats.md) (Armor Class from the worn
armor, carried weight).

## Commands

Every change is a command, as JSON, so that clients send them and the session
journal records them:

```json
{ "kind": "take_damage", "amount": 7 }
{ "kind": "short_rest", "hit_die_rolls": [4, 6] }
{ "kind": "pay", "price": { "gp": 2, "sp": 5 } }
```

```rust
let out = rules::life::apply(&state, &limits, &command)?;
// out.state: the new state; out.summary: "Took 7 damage (5 absorbed by temporary hit points): 20 → 18 HP"
```

`apply` **never modifies the state it receives**: it returns a new one and a
line for the journal. The result can be shown to the GM first, then saved or
discarded, as the brief requires for every result.

| Command | Effect |
|---------|--------|
| `take_damage { amount }` | Temporary hit points first, then hit points down to 0. |
| `heal { amount }` | Hit points, up to the maximum. |
| `gain_temporary_hit_points { amount }` | Keeps the higher value (they don't stack). |
| `set_temporary_hit_points { amount }` | Explicit value: keep a lower one, or 0 to remove them. |
| `short_rest { hit_die_rolls }` | One Hit Point Die spent per roll. |
| `long_rest` | Hit points, Hit Point Dice and spell slots restored. |
| `expend_spell_slot { level }` / `recover_spell_slot { level }` | Spell slots. |
| `revive { hit_points }` | Brings a dead character back (e.g. Revivify: 1). |
| `add_item { item }` / `remove_item { index, quantity }` / `set_equipped { index, equipped }` | Inventory. |
| `gain_currency { coins }` / `spend_currency { coins }` / `pay { price }` | Money. |
| `add_note` / `edit_note` / `remove_note` | Notes (title of 1 to 100 characters). |

## Rules applied

From the SRD 5.2 *Damage and Healing* chapter (`rules` table), with its own
examples used as tests:

- **Temporary hit points** are lost first ("5 Temporary Hit Points and 7
  damage: lose those points and then 2 Hit Points"), **don't stack** ("12 or
  10, not 22"), are **not healing** (at 0 hit points they don't restore
  consciousness) and last until a **Long Rest**.
- **Healing** cannot exceed the maximum ("8 healing at 14/20: regain 6").
- **Hit points** never go below 0. At 0, the character is Unconscious.
- **Massive damage**: if the damage left once at 0 is at least the hit point
  maximum, the character dies ("maximum 12, 6 Hit Points, 18 damage: 12
  remains, the character dies"). Damage taken at 0 hit points is one Death
  Saving Throw failure (noted in the journal), or death if it reaches the
  maximum.
- **Bloodied**: half the hit points or fewer.

From the SRD 5.2 *Rules Glossary* (Short Rest, Long Rest) and the class
features:

- **Short Rest**: each Hit Point Die spent gives its roll + Constitution
  modifier, at least 1 hit point; a Hit Point Die per level, rolls between 1
  and the die.
- **Long Rest**: needs at least 1 hit point; restores every hit point, every
  spent Hit Point Die and every spell slot, and ends temporary hit points.
- **Pact Magic** (Warlock): "You regain all expended Pact Magic spell slots
  when you finish a Short or Long Rest." Other casters regain their slots on a
  Long Rest only.

!!! note "Source"
    The Short and Long Rest rules are in the SRD 5.2 *Rules Glossary*, which
    the Open5e snapshot does not include. They are implemented from the
    official SRD 5.2 document; the *Damage and Healing* rules and the class
    features are checked against the snapshot text.

### Money

1 pp = 10 gp = 20 ep = 100 sp = 1,000 cp; 50 coins weigh 1 lb (derived
stats). `spend_currency` removes exact coins. `pay` pays a price: smallest
coins first, then the smallest coin that covers the rest is broken and the
change comes back in gp, sp and cp. The total value always drops by exactly
the price.

### Inventory

An SRD item added again (same `item_id`, not worn) is stacked on the same
line; custom items (`item_id: null`) stay separate. Removing the last unit
removes the line. An item needs a name, a quantity of at least 1 and a finite,
non-negative weight.

## Errors

`LifeError`: invalid amount (0), character dead (`revive` first), Long Rest at
0 hit points, not enough Hit Point Dice, roll outside the die, spell level
outside 1-9, no slot left or none to recover, unknown item or note, not
enough items, coins or money, invalid item or note.

## Tests

`crates/rules/tests/character_life.rs` (19 tests) and the money unit tests in
`life/currency.rs`:

```bash
cargo test -p rules --test character_life
```

## Not covered yet

- Death Saving Throws, concentration and conditions: combat engine.
- Uses of class features (Second Wind, Rage, Channel Divinity…) and their
  recovery on rests.
- Exhaustion reduced by a Long Rest.
- Storage in the database and API routes.
