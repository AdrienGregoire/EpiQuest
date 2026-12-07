# ADR 0002: Generic SRD to effect format mapper

- **Status:** accepted
- **Date:** 2026-12-07
- **Ticket:** 2.6 SRD -> effect format mapper

## Context

The [effect format](../effects.md) (ADR 0001) must describe the SRD spells,
attacks and monster actions "without specific code for each spell". The SRD
data from Open5e has structured fields (attack, saving throw, damage roll and
types, area, upcasting values), but some are wrong or incomplete, and part of
the mechanics only exists in the text.

## Options

1. **Hand-write every action**: 339 spells and about 1,000 monster actions,
   impossible to maintain and to keep consistent.
2. **Code per spell** for the cases the data does not cover: forbidden by the
   brief.
3. **Generic rules + data corrections**: rules over the structured fields and
   the standard SRD 5.2 wording; what they cannot express is either a
   hand-written override (a JSON file) or left to the GM, with an explicit
   coverage level.

## Decision

Option 3 (`crates/srd/src/mapper/`):

- rules work on **field values and standard phrases** ("10 (3d6) Fire
  damage", "has the Prone condition", "Dexterity Saving Throw: DC 18"), never
  on a name;
- each result is **validated by the rules crate** and gets a coverage:
  `full`, `partial` (with notes), `manual` (GM only), `curated` (override);
- the mapping runs when the snapshot is built and its output
  (`actions.json`) is **committed and versioned** with the snapshot, so every
  change of the mapper is a reviewable diff;
- **overrides are data** in `data/srd/overrides/`, validated like the
  generated actions;
- Open5e fields known to be wrong are cross-checked with the text instead of
  being trusted.

## Consequences

- About two thirds of the spells with mechanics and more than half of the
  monster actions are resolvable automatically; the rest is explicit (notes)
  instead of silently wrong.
- A test checks that the generic rules reproduce the hand-written examples of
  ADR 0001, and another that `actions.json` matches the code.
- Improving coverage means adding a generic rule (benefits every entry using
  that wording) or an override, never a branch on a spell name.
- The effect format gained what monsters need: `recharge` and `per_day` costs,
  the `legendary_action` activation and the `@finesse` variable.
