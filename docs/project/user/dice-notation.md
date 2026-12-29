# Dice notation reference

Every roll in the app is written in a short notation, like `1d20+5`. The server rolls the dice and keeps the result, so nobody can choose it. This page is the complete syntax.

## The basics

| Write | Meaning | Range | Average |
|-------|---------|------:|--------:|
| `d20` or `1d20` | One twenty-sided die | 1 to 20 | 10.5 |
| `2d6` | Two six-sided dice, added | 2 to 12 | 7 |
| `2d6+3` | Two six-sided dice plus 3 | 5 to 15 | 10 |
| `1d20-2` | One d20 minus 2 | -1 to 18 | 8.5 |
| `5` | A plain number | 5 | 5 |

The format is *number of dice*, the letter `d`, *number of sides*. When you roll a single die, the number of dice can be left out: `d20` is `1d20`. Spaces and capital letters are accepted: `1D20 + 5` works.

## Adding things up

Join terms with `+` or `-`. Every term is either dice or a whole number:

| Write | Typical use |
|-------|-------------|
| `1d20+5` | An attack: the d20 and a bonus of +5 |
| `8d6` | A fireball's damage |
| `2d8+1d6+4` | A weapon plus an extra die plus a bonus |
| `1d20+1d4` | A d20 with a bless-like extra die |
| `1d6-1d4` | One die minus another (the total can be negative) |
| `3+d6` | The number can come first |

Only addition and subtraction exist. There is **no** multiplication, division, parentheses or percentile die: `2d6*2`, `(1d6)` and `d%` are refused. To double a roll, write the dice twice (`4d6`), or roll twice.

## Modifiers

A modifier follows a group of dice and changes how it counts. **One modifier per group.**

| Modifier | Name | What it does | Example |
|----------|------|--------------|---------|
| `khN` | Keep highest | Keeps the `N` highest dice | `4d6kh3` |
| `klN` | Keep lowest | Keeps the `N` lowest dice | `2d20kl1` |
| `dhN` | Drop highest | Throws away the `N` highest dice | `4d6dh1` |
| `dlN` | Drop lowest | Throws away the `N` lowest dice | `4d6dl1` |
| `!` | Exploding | A die that shows its maximum is rolled again and added | `1d6!` |
| `rN` | Reroll | Every die showing `N` or less is rerolled **once**, and the new result stands | `1d6r1` |

Details worth knowing:

- **Advantage and disadvantage.** Roll two d20 and keep the best or the worst: `2d20kh1` (advantage), `2d20kl1` (disadvantage). Add your bonus after: `2d20kh1+5`.
- **Ability scores.** `4d6dl1` and `4d6kh3` are the same thing: four dice, the lowest one is ignored.
- **Exploding dice** can chain: a 6 on a d6 gives another roll, and if that is a 6 again, another one. The chain stops with an error after 100 explosions in a row, which is practically never. A die with 1 side cannot explode.
- **Reroll** applies to each die once. `1d6r1` rerolls a 1 and keeps whatever comes next, even another 1.
- You cannot keep or drop everything: `kh` and `kl` need between 1 and the number of dice, `dh` and `dl` must leave at least one die.

## Limits

| Limit | Value |
|-------|------:|
| Dice in one group | 100 |
| Sides of one die | 1000 |
| A plain number | 1 000 000 |
| Length of a notation | 100 characters |

## Examples and their odds

The minimum, maximum and average come from the server's own probability calculation.

| Notation | Minimum | Maximum | Average |
|----------|--------:|--------:|--------:|
| `1d20` | 1 | 20 | 10.5 |
| `2d20kh1` (advantage) | 1 | 20 | 13.825 |
| `2d20kl1` (disadvantage) | 1 | 20 | 7.175 |
| `2d20kh1+5` | 6 | 25 | 18.825 |
| `4d6dl1` (ability score) | 3 | 18 | 12.245 |
| `4d6dh1` | 3 | 18 | 8.755 |
| `1d6r1` | 1 | 6 | 3.917 |
| `1d6!` | 1 | none | 4.2 |
| `2d6!` | 2 | none | 8.4 |
| `8d6` | 8 | 48 | 28 |
| `1d8+3` | 4 | 11 | 7.5 |

For an exploding die the maximum does not exist, since the chain has no fixed end.

## When a notation is refused

The message always says what is wrong and where (the character number).

| Message | Why | Fix |
|---------|-----|-----|
| Unexpected character `*` | Only digits, `d`, `+`, `-`, `kh`, `kl`, `dh`, `dl`, `!` and `r` exist | `2d6+3`, not `2d6*2` |
| Expected a number or a dice roll | The expression ends or has a gap (`1d6+`) | Finish the term |
| Missing `+` or `-` before... | Two terms are glued together | `2d6+3`, not `2d6 3` |
| You must roll at least 1 die | `0d6` | `1d6` |
| A die needs at least 1 side | `1d0` | `1d6` |
| Cannot roll 101 dice at once (maximum 100) | Too many dice | `100d6` at most |
| A die cannot have 1001 sides (maximum 1000) | Too many sides | `1d1000` at most |
| Cannot keep 5 dice when only rolling 4 | `4d6kh5` | Keep at most 4 |
| Cannot drop 4 dice when only rolling 4 | `4d6dl4` | Leave at least one die |
| You must keep at least 1 die | `4d6kh0` | `4d6kh1` or more |
| Only one modifier is allowed per dice group | `1d6!r1` | Pick one |
| Exploding dice need at least 2 sides | `1d1!` | Use a die with 2 sides or more |
| Notation cannot be empty | Nothing was typed | Type a roll |
| Notation too long (max 100 characters) | Very long expression | Shorten it |

## Rolling in a campaign

Each roll belongs to a campaign, is stored with the name of the person who rolled it, and has a **visibility**:

| Visibility | Who reads the result |
|------------|----------------------|
| `public` (default) | Everyone in the campaign |
| `private` | The roller and the game master |
| `hidden` | The game master only, even the roller does not see the result |

The game master always reads every roll. A player's history holds the **public** rolls of everyone and **their own** rolls. The private and hidden rolls of other players are not in it at all. A player's own hidden roll appears in the list without its notation or result, as a trace that the roll happened.

Example with `curl`, once signed in (see the [API guide](../../developer/api.md) for the cookie jar):

```sh
curl -b session-cookies.txt -X POST http://127.0.0.1:8080/campaigns/{campaign_id}/rolls \
  -H 'content-type: application/json' \
  -d '{"notation": "2d20kh1+5", "visibility": "public"}'
```

The answer holds the `total` and, for each group of dice, the dice rolled (`rolls`) and the dice kept (`kept`):

```json
{
  "notation": "4d6kh3+2",
  "details": [
    ["Add", { "Dice": { "rolls": [1, 2, 5, 3], "kept": [5, 3, 2], "subtotal": 10 } }],
    ["Add", { "Constant": 2 }]
  ],
  "total": 12
}
```

`GET /campaigns/{campaign_id}/rolls` returns the history you may read, 50 rolls by default (`limit` up to 200, `before` to page back).

To see the odds of a notation without rolling, `POST /dice/probability` with `{"notation": "..."}` returns the minimum, maximum, average and the probability of each total.
