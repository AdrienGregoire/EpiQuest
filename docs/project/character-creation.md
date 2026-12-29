# Character creation and choice validation

The rules engine validates every choice of a level 1 character against the
SRD 5.2 before the character exists: prerequisites, number of skills, allowed
spells, species traits and class features. The server is the authority: a
client can only propose a draft.

Code: `crates/rules/src/creation/`. The rules data (`RulesData`) is built
from the SRD snapshot by `creation::load`; the API can feed the same shapes
from the database.

```rust
// Every invalid choice at once, for the creation form:
let character = rules::validate_creation_report(&data, &draft, rolled)?; // Err(Vec<CreationError>)
// Same checks, first error only:
let character = rules::validate_creation(&data, &draft, rolled)?;
```

The checks always run in the same order, so the first error is stable.
Unknown species, class or background stop the validation (nothing else can be
checked without them); every other error is collected.

## The draft

```json
{
  "name": "Lia", "species_id": "human", "class_id": "fighter", "background_id": "soldier",
  "method": "standard_array",
  "scores": { "strength": 15, "dexterity": 14, "constitution": 13, "intelligence": 12, "wisdom": 10, "charisma": 8 },
  "bonuses": { "kind": "two_and_one", "plus_two": "str", "plus_one": "dex" },
  "skills": ["perception", "survival"],
  "equipment": { "kind": "gold" },
  "cantrips": [], "spells": [],
  "choices": {
    "size": "medium",
    "species": { "skillful": "insight", "versatile_feat": "alert" },
    "class": { "fighting_style": "defense", "weapon_masteries": ["longsword", "longbow", "dagger"] }
  }
}
```

`choices` is optional in JSON: a draft written before it still reads, and the
validation then reports the choices the character needs.

| `choices` field | For | Value |
|-----------------|-----|-------|
| `size` | species with several sizes (Human, Tiefling) | `medium` / `small` |
| `species.draconic_ancestry` | Dragonborn | `Black` … `White` |
| `species.lineage` | Elf, Gnome | `Drow`, `High Elf`, `Wood Elf` / `Forest Gnome`, `Rock Gnome` |
| `species.fiendish_legacy` | Tiefling | `Abyssal`, `Chthonic`, `Infernal` |
| `species.lineage_ability` | Elf, Gnome, Tiefling | `int`, `wis` or `cha` |
| `species.giant_ancestry` | Goliath | `Cloud Giant` … `Storm Giant` |
| `species.keen_senses` | Elf | `insight`, `perception` or `survival` |
| `species.skillful` | Human | any skill |
| `species.versatile_feat` | Human | an Origin feat |
| `species.skilled` | Skilled feat (via Versatile) | 3 proficiencies |
| `class.weapon_masteries` | Barbarian (melee only), Fighter, Paladin, Ranger, Rogue | weapon item slugs |
| `class.fighting_style` | Fighter | a Fighting Style feat |
| `class.expertise` | Rogue | 2 of the character's skills |
| `class.divine_order` | Cleric | `Protector`, `Thaumaturge` |
| `class.primal_order` | Druid | `Magician`, `Warden` |
| `class.eldritch_invocation` | Warlock | an invocation without prerequisite |
| `spellbook` | Wizard | 6 level 1 Wizard spells |
| `magic_initiate` | Magic Initiate feat (Acolyte, Sage, or Versatile) | `{ class, ability, cantrips, spell }` |

## Rules checked

### Prerequisites

- Each choice is **required** when the species, class or background grants
  it, and **refused** otherwise (`MissingChoice`, `UnexpectedChoice`).
- Versatile: an **Origin** feat (`NotAnOriginFeat`); a non-repeatable feat
  already given by the background cannot be taken again
  (`FeatAlreadyTaken`: Soldier + Savage Attacker, Criminal + Alert).
- Fighting Style: a **Fighting Style** feat (`NotAFightingStyle`).
- Weapon Mastery: items that are weapons (`NotAWeapon`), melee only for the
  Barbarian (`NotAMeleeWeapon`), exactly the class count.
- Lineage and legacy spells use Intelligence, Wisdom or Charisma
  (`InvalidAbility`).

### Number of skills

- Class skills: exactly the class count, from the class list, not already
  given by the background.
- Species and feat skills (Skillful, Keen Senses, Skilled) are added to the
  character, must be real skills (`UnknownSkill`) and must be new: a
  proficiency is never granted twice (`DuplicateSkill`).
- Expertise: exactly the class count, only on the character's own skill
  proficiencies, including those of the species (`ExpertiseWithoutProficiency`).

### Allowed spells

- Class cantrips and spells: the counts of the level 1 class table, from the
  class list, no duplicates.
- Wizard: a spellbook of 6 level 1 Wizard spells; the prepared spells come
  from it (`SpellNotInSpellbook`).
- Magic Initiate: 2 cantrips and 1 level 1 spell of the Cleric, Druid or
  Wizard list, with Intelligence, Wisdom or Charisma. The background fixes the
  list of its own feat (Acolyte: Cleric, Sage: Wizard); a second Magic
  Initiate through Versatile must use another list.

## Result

The validated character keeps its feats (background, Versatile, Fighting
Style), every skill (background, class, species, feats) and its `choices`,
which the [derived stats](derived-stats.md) and the [level up](level-up.md)
use afterwards.

## Data read from the SRD text

`creation::load` reads these choices from the standard SRD wording. Two cases
needed a fallback:

- **Gnomish Lineage** lists its options in bold paragraphs, not in a table
  like Elven Lineage.
- **Weapon Mastery** of the Paladin, Ranger and Rogue has no class table
  column in the snapshot: the count is read from the feature text ("mastery
  properties of two kinds of weapons").

## Tests

`crates/rules/tests/choice_validation.rs` uses the real SRD snapshot: valid
characters covering every species trait and class feature choice (human
fighter, elf rogue, human wizard with two Magic Initiates, dragonborn cleric,
tiefling warlock, goliath barbarian, gnome druid), and one test per rule.

```bash
cargo test -p rules --test choice_validation
```

## Not covered yet

- Background starting equipment packages (only the class package or gold is
  chosen).
- Tool proficiencies are accepted as free text in Skilled.
- Weapon proficiency is not checked for Weapon Mastery (every class with the
  feature is proficient with the weapons offered in practice).
