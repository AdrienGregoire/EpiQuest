# Level up (1 to 5)

The rules engine takes a character from one level to the next for every class
of the SRD 5.2: hit points, proficiency bonus, new features, subclass,
Ability Score Improvement or feat, new spells.

Code: `crates/rules/src/levelup/`. Like the rest of the engine it is a pure
library: it receives the character (the `Character` produced by the creation
step), the class progression and the feats, and returns the character at the
next level, or every invalid choice at once.

```rust
let req = levelup::requirements(&character, &progression, &feats)?; // what to ask
let out = levelup::level_up(&character, &progression, &feats, &choices)?; // apply
```

## Two steps

1. **`requirements`** tells the interface what the next level needs: hit die
   and average, features gained, subclasses to choose from, whether an
   Ability Score Improvement is due and which feats the character qualifies
   for, the new number of cantrips and prepared spells, the highest castable
   spell level and the allowed spells.
2. **`level_up`** checks the choices against the same rules and returns the
   updated character, the hit points gained and the features gained.

```json
{
  "hit_points": { "method": "rolled", "roll": 8 },
  "subclass": "champion",
  "ability_improvement": { "kind": "plus_one_each", "first": "con", "second": "dex" },
  "cantrips": ["fire-bolt", "light", "mage-hand", "shocking-grasp"],
  "spells": ["magic-missile", "shield", "..."]
}
```

`ability_improvement` is `{ "kind": "plus_two", "ability": "str" }`,
`{ "kind": "plus_one_each", "first": …, "second": … }` or
`{ "kind": "feat", "feat": "grappler", "ability": "str" }`. `cantrips` and
`spells` are the complete new lists; leave them out to keep the current ones
when the counts do not change.

## Rules applied

| Topic | Rule |
|-------|------|
| Hit points | Average (`die / 2 + 1`) or a roll of the hit die (1 to die), + CON modifier, **at least 1**. If the Constitution modifier changes (Ability Score Improvement), every previous level gains or loses the difference too. The die value is stored in `hit_point_gains` so the [derived stats](derived-stats.md) can recompute the maximum. |
| Proficiency bonus | Recomputed for the new level (+3 at level 5). |
| Features | Class features of the new level, plus the subclass features of that level (`class_levels`, `subclasses`). |
| Subclass | Required at the subclass level (3 for every SRD 5.2 class), refused at any other level, must belong to the class. |
| Ability Score Improvement | Required at its level (4 for every class), refused otherwise: +2 to one ability, +1 to two different abilities, or a feat. A score cannot go above 20. The increase is recorded as the `ability-score-improvement` feat. |
| Feats | The character must qualify: category Origin, General or Fighting Style, `Level N+`, ability prerequisite (`Strength or Dexterity 13+`), feature prerequisite (`Fighting Style Feature`: only classes that have it). A feat that increases an ability needs that ability among its options. A non-repeatable feat cannot be taken twice. |
| Cantrips and spells | Exactly the counts of the class table for the new level, no duplicates, only spells of the class list, cantrips are level 0, spells at most the highest level of the character's slots (Pact Magic included). At most one cantrip is replaced per level. |

Errors are `LevelUpError` values, all reported together (`SubclassRequired`,
`ScoreTooHigh`, `FeatNotAvailable`, `SpellLevelTooHigh`, `MaxLevel`…).

## Built from the SRD data

`levelup::srd` builds the progression of a class and the feats from the
imported data, with the same rules for every class:

| Data | Source |
|------|--------|
| Features per level | `class_levels.features` |
| Ability Score Improvement | a feature named "Ability Score Improvement" at that level |
| Subclass level | the level of the "… Subclass" feature (3 by default: the Open5e Bard has no such feature) |
| Cantrips / prepared spells | `class_levels.columns` `cantrips` / `prepared-spells` (0 when absent: paladin and ranger have no cantrips) |
| Highest spell level | highest level with a slot in `class_levels.spell_slots` |
| Subclasses and their features | `subclasses` of the class |
| Class spell list | `class_spells` (spells whose `classes` contain the class) |
| Feats | `feats`: category, prerequisite wording, "+1 to X or Y" options, repeatable |

## Tests

`crates/rules/tests/level_up.rs` uses the real SRD 5.2 snapshot:

- **every class of the SRD goes from level 1 to 5** with choices built from
  `requirements`, and ends with the right level, proficiency bonus, subclass,
  feat, hit points and number of cantrips and spells;
- Fighter features at each level match the SRD (Action Surge, Champion
  features, Extra Attack…);
- hit points: retroactive Constitution increase, rolled values, minimum 1,
  roll outside the die;
- subclass, Ability Score Improvement and feat rules and errors;
- spells: Wizard table at level 5, level too high, missing lists, cantrip
  replacement, class list, non-caster.

```bash
cargo test -p rules --test level_up
```

End-to-end integration tests in `crates/rules/tests/level_up_integration.rs`
also verify consistency across `creation`, `level_up` (1 to 5 for all 12 SRD
classes), `stats::compute` (including rolled hit points with retroactive
Constitution increases and half-caster slot progression) and `life` (`Limits`,
`CharacterState::clamp`, Short and Long Rests):

```bash
cargo test -p rules --test level_up_integration
```

## Not covered yet

- Choices inside features: Fighting Style, Expertise, Weapon Mastery,
  Metamagic, Eldritch Invocations, the cantrips of Magic Initiate. The
  features are gained, the option is chosen by the player outside the engine.
- Wizard spellbook (the engine checks prepared spells only).
- Multiclassing and levels above 5 (the imported progression stops at 5).
