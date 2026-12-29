# Character creation tutorial

This tutorial builds a level 1 character, choice by choice, with the rules the server checks. It follows the **SRD 5.2**.

## The idea in one minute

A level 1 character is made of three picks and a handful of details:

1. A **species**: who your character is (Human, Elf, Dwarf...). It gives traits such as senses and size.
2. A **class**: what your character does (Fighter, Wizard, Rogue...). It gives hit points, proficiencies and features.
3. A **background**: where your character comes from. In the SRD 5.2 it also gives your **ability score bonuses**, a feat and two skills.

Then you set your **ability scores**, choose **skills**, **equipment** and, for spellcasters, **spells**.

## Step 1: Name and concept

Pick a name and a one-line concept ("a veteran soldier who talks too little"). The concept helps every other choice. The only check is the length: a name needs between 1 and 100 characters.

## Step 2: Species, class and background

Choose one of each from the SRD lists. Some species ask for a follow-up choice, and the wizard will ask for it when needed:

| Species | Follow-up choice |
|---------|------------------|
| Human | A skill (Skillful), an Origin feat (Versatile), and a size: medium or small |
| Elf | A lineage (Drow, High Elf, Wood Elf), the ability of its spells, and one skill (Keen Senses: Insight, Perception or Survival) |
| Gnome | A lineage (Forest Gnome, Rock Gnome) and the ability of its spells |
| Tiefling | A fiendish legacy (Abyssal, Chthonic, Infernal), the ability of its spells, and a size |
| Dragonborn | A draconic ancestry (the dragon colour) |
| Goliath | A giant ancestry |

The server also refuses a choice that does not apply: giving a lineage to a Dwarf is an error, not something ignored.

## Step 3: Ability scores

Your six abilities are Strength, Dexterity, Constitution, Intelligence, Wisdom and Charisma. Choose **one** method:

| Method | How it works |
|--------|--------------|
| **Standard array** | Assign 15, 14, 13, 12, 10 and 8 to the six abilities, one each. |
| **Point buy** | Start every ability at 8 and spend **27 points**. A score costs: 8 = 0, 9 = 1, 10 = 2, 11 = 3, 12 = 4, 13 = 5, 14 = 7, 15 = 9. No score can go above 15 here. |
| **Rolled** | The **server** rolls `4d6dl1` six times (four dice, drop the lowest) and gives you the six results to assign. You cannot bring your own numbers: the server checks that your scores are exactly the values it rolled, and asks you to roll first if you did not. The notation is explained in the [dice reference](dice-notation.md). |

Example of point buy: 15, 14, 13, 12, 10, 8 costs 9 + 7 + 5 + 4 + 2 + 0 = 27 points. This is the same set as the standard array.

### Background bonuses

After choosing the method, your background raises your scores. Pick one pattern, only on abilities that your background lists:

- **+2 and +1**: one ability gets +2, another gets +1.
- **+1, +1 and +1**: three abilities get +1 each.

A score never goes above **20**. The **modifier** of a score is `(score - 10) / 2`, rounded down: a 15 gives +2, a 10 gives +0, an 8 gives -1.

## Step 4: Skills

The class gives you a number of skills to pick from its own list (a Fighter picks 2, for example). Your background already gives you skills, so you cannot take them again: the server refuses a skill you would have twice. Species and feats can add skills, which must be new as well. A Rogue also picks **Expertise** in two of the skills it knows, which doubles the proficiency bonus for them.

## Step 5: Class choices

Some classes ask for a choice at level 1:

| Class | Choice |
|-------|--------|
| Fighter | A Fighting Style, and Weapon Mastery for 3 weapons |
| Barbarian | Weapon Mastery (melee weapons only) |
| Paladin, Ranger | Weapon Mastery (the class says for how many weapons) |
| Rogue | Weapon Mastery, and Expertise in two skills |
| Cleric | A Divine Order: Protector or Thaumaturge |
| Druid | A Primal Order: Magician or Warden |
| Warlock | An Eldritch Invocation without prerequisite |
| Wizard | A spellbook of 6 level 1 Wizard spells |

## Step 6: Spells

Casters pick cantrips and spells from their class list, in the number given by the level 1 table. A Wizard prepares spells **from the spellbook**. The Magic Initiate feat (given by the Acolyte and Sage backgrounds, or taken through Versatile) adds 2 cantrips and 1 level 1 spell from the Cleric, Druid or Wizard list. A second Magic Initiate must use another list.

## Step 7: Equipment

Take either the **starting package** of your class and background, or **gold** to buy your own gear.

## Step 8: Check the sheet

When the choices are accepted, the engine computes the sheet and explains every value: Armor Class, hit points, saving throws, initiative, spell save DC and attack bonus, carried weight. Each number shows what it is made of, so you can check it with your GM. See [Derived stats](../../project/derived-stats.md).

## When the server says no

The creation checks collect **all** the errors at once, so you can fix them in one go. The most common ones:

| Error | What to do |
|-------|------------|
| A choice is missing | Your species, class or background asks for a choice you did not make |
| A choice does not apply | You gave a choice that your picks do not allow, remove it |
| The point buy budget is exceeded | You spent more than 27 points: lower a score |
| Not the standard array | The six scores are not exactly 15, 14, 13, 12, 10 and 8 |
| Not the rolled values | With the rolled method, the scores must be the ones the server rolled |
| Bonus not allowed | Your background does not list that ability, or the +2 and the +1 go to the same ability |
| A skill is taken twice | Choose another skill |
| A spell is not in the list | Pick it from the class list (or from the spellbook for a Wizard) |

## After level 1

Your character can grow up to level 5 with the [level up](../../project/level-up.md) rules: more hit points, new features, a subclass at level 3, Ability Score Improvements or feats, and new spells.
