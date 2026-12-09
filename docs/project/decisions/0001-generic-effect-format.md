# ADR 0001: Generic effect format

- **Status:** accepted
- **Date:** 2026-12-06
- **Ticket:** 2.5 Generic effect format design

## Context

The brief requires a data-driven rules engine: "the engine does not interpret
the text of spells; each action is described with a few generic effect types
(attack, saving throw, damage, healing, condition, modifier), in a format
designed and documented by the group" (annex A4). The GM must also be able to
add the same effects by hand, plus a free effect (name, description, trigger,
duration).

The SRD data imported from Open5e is not reliable enough to be used as the
format itself (for example, Bless is flagged as an attack roll), and its
natural-language text cannot be interpreted.

## Options

1. **Code per spell**: one function per spell. Forbidden by the brief and does
   not scale to 339 spells.
2. **Free JSON, interpreted dynamically** (`serde_json::Value`): flexible, but
   typos and invalid combinations are only found during a game.
3. **Typed format**: Rust types (serde) define the JSON, a validator checks the
   rules that types cannot express, and fixtures document real cases.

## Decision

Option 3, in `crates/rules/src/effect/`:

- **Outcomes own their effects**: `resolution` is `automatic`, `attack`
  (`on_hit` / `on_miss`) or `saving_throw` (`on_fail` / `on_success`).
  Impossible combinations such as an attack with `on_fail` cannot be written.
- **Seven effect types**: `damage`, `half_damage`, `healing`,
  `temporary_hit_points`, `condition`, `modifier`, `custom` (free effect, the
  only one that can nest effects, one level deep).
- **Formulas are dice expressions with `@variables`** (`"2d8 + @spell_mod"`),
  validated by the existing dice engine, so that every accepted formula can be
  rolled and authors keep the notation they know.
- **Upcasting lives on the effect it increases** (`per_slot_level`), because a
  spell can deal several kinds of damage that do not all scale.
- **Feet, like the SRD**: no conversion in the data, the interface converts.
- **Strict parsing** (`deny_unknown_fields`) and **all errors at once**, each
  with the JSON path of the faulty field.
- **Versioned** (`format_version`), like the SRD snapshots.

## Consequences

- Authors get precise errors before a game, and tests guarantee that the
  documented examples stay valid.
- Adding a field is a code change (new type, validation, documentation), which
  is intended: the engine must understand every field it accepts.
- Some SRD mechanics are out of scope (conditional damage, choices at casting
  time, summons); they stay in the description and are applied by the GM, as
  the brief allows.
- Converting the 339 SRD spells and the monster actions into this format, and
  resolving actions in combat, are separate tickets.
