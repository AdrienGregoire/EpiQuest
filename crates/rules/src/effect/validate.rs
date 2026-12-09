/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** validate.rs
 */

use super::action::{Action, Cost, EFFECT_FORMAT_VERSION, Resolution, SourceKind};
use super::duration::Duration;
use super::formula::Formula;
use super::kinds::{
    CONDITIONS, Effect, MAX_EXHAUSTION_LEVEL, ModifierTarget, ModifierValue, Trigger,
};
use super::targeting::{Range, Targeting};
use std::fmt;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub path: String,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

fn join(errors: &[ValidationError]) -> String {
    errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n  - ")
}

#[derive(Debug, Error)]
pub enum EffectError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid action:\n  - {}", join(.0))]
    Invalid(Vec<ValidationError>),
}

#[derive(Clone, Copy)]
struct Scope {
    spell_level: Option<u8>,
    has_save: bool,
    action_is_instantaneous: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Branch {
    Main,
    SaveSuccess(bool),
    Nested,
}

struct Checker {
    errors: Vec<ValidationError>,
}

impl Checker {
    fn error(&mut self, path: &str, message: impl Into<String>) {
        self.errors.push(ValidationError {
            path: path.to_string(),
            message: message.into(),
        });
    }

    fn formula(&mut self, path: &str, formula: &Formula, dice_allowed: bool) {
        match formula.check() {
            Err(message) => self.error(path, message),
            Ok(info) if info.has_dice && !dice_allowed => self.error(
                path,
                format!("'{formula}' must be a fixed value, not a dice roll"),
            ),
            Ok(_) => {}
        }
    }

    fn duration(&mut self, path: &str, duration: &Duration) {
        if let Err(message) = duration.check() {
            self.error(path, message);
        }
    }

    fn per_slot(&mut self, path: &str, per_slot: &Option<Formula>, scope: Scope) {
        let Some(formula) = per_slot else {
            return;
        };
        if !matches!(scope.spell_level, Some(1..)) {
            self.error(
                path,
                "per_slot_level only applies to spells of level 1 or more",
            );
        }
        self.formula(path, formula, true);
    }

    fn effects(&mut self, path: &str, effects: &[Effect], scope: Scope, branch: Branch) {
        for (i, effect) in effects.iter().enumerate() {
            self.effect(&format!("{path}[{i}]"), effect, scope, branch);
        }
    }

    fn effect(&mut self, path: &str, effect: &Effect, scope: Scope, branch: Branch) {
        match effect {
            Effect::Damage {
                formula,
                per_slot_level,
                cantrip_scaling,
                ..
            } => {
                self.formula(&format!("{path}.formula"), formula, true);
                self.per_slot(&format!("{path}.per_slot_level"), per_slot_level, scope);
                if *cantrip_scaling && scope.spell_level != Some(0) {
                    self.error(
                        path,
                        "cantrip_scaling only applies to cantrips (spell_level 0)",
                    );
                }
            }
            Effect::HalfDamage => match branch {
                Branch::SaveSuccess(true) => {}
                Branch::SaveSuccess(false) => {
                    self.error(path, "half_damage needs a damage effect in on_fail")
                }
                _ => self.error(
                    path,
                    "half_damage is only allowed in saving_throw.on_success",
                ),
            },
            Effect::Healing {
                formula,
                per_slot_level,
            }
            | Effect::TemporaryHitPoints {
                formula,
                per_slot_level,
            } => {
                self.formula(&format!("{path}.formula"), formula, true);
                self.per_slot(&format!("{path}.per_slot_level"), per_slot_level, scope);
            }
            Effect::Condition {
                condition,
                level,
                duration,
                repeat_save,
            } => {
                if !CONDITIONS.contains(&condition.as_str()) {
                    self.error(
                        &format!("{path}.condition"),
                        format!(
                            "unknown condition '{condition}' (known: {})",
                            CONDITIONS.join(", ")
                        ),
                    );
                }
                match level {
                    Some(_) if condition != "exhaustion" => {
                        self.error(&format!("{path}.level"), "only exhaustion has levels")
                    }
                    Some(l) if !(1..=MAX_EXHAUSTION_LEVEL).contains(l) => self.error(
                        &format!("{path}.level"),
                        format!("exhaustion level must be between 1 and {MAX_EXHAUSTION_LEVEL}"),
                    ),
                    _ => {}
                }
                if let Some(d) = duration {
                    self.duration(&format!("{path}.duration"), d);
                }
                if repeat_save.is_some() && !scope.has_save {
                    self.error(
                        &format!("{path}.repeat_save"),
                        "repeat_save needs a saving_throw resolution",
                    );
                }
            }
            Effect::Modifier {
                applies_to,
                ability,
                value,
                duration,
            } => {
                let ability_allowed = matches!(
                    applies_to,
                    ModifierTarget::SavingThrows | ModifierTarget::AbilityChecks
                );

                if ability.is_some() && !ability_allowed {
                    self.error(
                        &format!("{path}.ability"),
                        "ability only applies to saving_throws or ability_checks",
                    );
                }
                match value {
                    ModifierValue::Bonus { formula } => {
                        self.formula(&format!("{path}.value.formula"), formula, true)
                    }
                    _ if !applies_to.is_d20_test() => self.error(
                        &format!("{path}.value"),
                        "advantage and disadvantage only apply to attack rolls, saving throws and ability checks",
                    ),
                    _ => {}
                }
                if let Some(d) = duration {
                    self.duration(&format!("{path}.duration"), d);
                }
            }
            Effect::Custom {
                name,
                trigger,
                duration,
                effects,
                ..
            } => {
                if name.trim().is_empty() {
                    self.error(&format!("{path}.name"), "a free effect needs a name");
                }
                if let Some(d) = duration {
                    self.duration(&format!("{path}.duration"), d);
                }
                let lasting = duration
                    .as_ref()
                    .map_or(!scope.action_is_instantaneous, |d| !d.is_instantaneous());
                if matches!(trigger, Trigger::StartOfTurn | Trigger::EndOfTurn) && !lasting {
                    self.error(
                        &format!("{path}.duration"),
                        "a turn trigger needs a duration longer than instantaneous",
                    );
                }
                if branch == Branch::Nested {
                    self.error(path, "custom effects cannot be nested");
                }
                self.effects(&format!("{path}.effects"), effects, scope, Branch::Nested);
            }
        }
    }

    fn spell_and_cost(&mut self, action: &Action) {
        let level = action.source.spell_level;

        match (action.source.kind, level) {
            (SourceKind::Spell, None) => self.error(
                "source.spell_level",
                "a spell needs spell_level (0 for a cantrip)",
            ),
            (SourceKind::Spell, Some(l)) if l > 9 => {
                self.error("source.spell_level", "spell_level must be between 0 and 9")
            }
            (kind, Some(_)) if kind != SourceKind::Spell => {
                self.error("source.spell_level", "only spells have a spell_level")
            }
            _ => {}
        }
        for (i, cost) in action.cost.iter().enumerate() {
            let path = format!("cost[{i}]");
            match cost {
                Cost::SpellSlot { level: slot } => {
                    if !(1..=9).contains(slot) {
                        self.error(&path, "a spell slot level is between 1 and 9");
                    }
                    match level {
                        Some(0) => self.error(&path, "a cantrip does not use a spell slot"),
                        Some(l) if *slot < l => self.error(
                            &path,
                            format!("a level {l} spell needs a slot of level {l} or more"),
                        ),
                        _ => {}
                    }
                }
                Cost::Uses { resource, amount } => {
                    if resource.trim().is_empty() || *amount == 0 {
                        self.error(&path, "uses need a resource and an amount of at least 1");
                    }
                }
                Cost::Recharge { min_roll } => {
                    if !(2..=6).contains(min_roll) {
                        self.error(&path, "recharge min_roll must be between 2 and 6");
                    }
                }
                Cost::PerDay { uses } => {
                    if *uses == 0 {
                        self.error(&path, "per_day uses must be at least 1");
                    }
                }
            }
        }
    }

    fn range_and_targeting(&mut self, action: &Action, scope: Scope) {
        if let Range::Feet { normal, long } = &action.range
            && (*normal == 0 || long.is_some_and(|l| l < *normal))
        {
            self.error("range", "range must be > 0 and long range >= normal range");
        }
        match &action.targeting {
            Targeting::Multiple {
                count,
                per_slot_level,
                ..
            } => {
                if *count == 0 {
                    self.error("targeting.count", "count must be at least 1");
                }
                if *per_slot_level > 0 && !matches!(scope.spell_level, Some(1..)) {
                    self.error(
                        "targeting.per_slot_level",
                        "per_slot_level only applies to spells of level 1 or more",
                    );
                }
            }
            Targeting::Area { area, .. } if area.sizes().contains(&0) => {
                self.error("targeting.area", "area sizes must be greater than 0")
            }
            _ => {}
        }
    }

    fn resolution(&mut self, action: &Action, scope: Scope) {
        match &action.resolution {
            Resolution::Automatic { effects } => {
                if effects.is_empty() {
                    self.error("resolution.effects", "an action needs at least one effect");
                }
                self.effects("resolution.effects", effects, scope, Branch::Main);
            }
            Resolution::Attack {
                bonus,
                on_hit,
                on_miss,
                ..
            } => {
                self.formula("resolution.bonus", bonus, false);
                if on_hit.is_empty() {
                    self.error(
                        "resolution.on_hit",
                        "an attack needs at least one effect on hit",
                    );
                }
                self.effects("resolution.on_hit", on_hit, scope, Branch::Main);
                self.effects("resolution.on_miss", on_miss, scope, Branch::Main);
            }
            Resolution::SavingThrow {
                dc,
                on_fail,
                on_success,
                ..
            } => {
                let fail_has_damage = on_fail.iter().any(|e| matches!(e, Effect::Damage { .. }));

                self.formula("resolution.dc", dc, false);
                if on_fail.is_empty() {
                    self.error(
                        "resolution.on_fail",
                        "a saving throw needs at least one effect on fail",
                    );
                }
                self.effects("resolution.on_fail", on_fail, scope, Branch::Main);
                self.effects(
                    "resolution.on_success",
                    on_success,
                    scope,
                    Branch::SaveSuccess(fail_has_damage),
                );
            }
        }
    }
}

pub(crate) fn action(action: &Action) -> Result<(), Vec<ValidationError>> {
    let mut check = Checker { errors: Vec::new() };
    let scope = Scope {
        spell_level: action.source.spell_level,
        has_save: matches!(action.resolution, Resolution::SavingThrow { .. }),
        action_is_instantaneous: action.duration.is_instantaneous(),
    };

    if action.format_version != EFFECT_FORMAT_VERSION {
        check.error(
            "format_version",
            format!(
                "unsupported version {} (expected {EFFECT_FORMAT_VERSION})",
                action.format_version
            ),
        );
    }
    if action.name.trim().is_empty() {
        check.error("name", "an action needs a name");
    }
    check.spell_and_cost(action);
    check.range_and_targeting(action, scope);
    check.resolution(action, scope);
    check.duration("duration", &action.duration);
    if action.concentration && action.duration.is_instantaneous() {
        check.error(
            "concentration",
            "concentration needs a duration longer than instantaneous",
        );
    }
    if check.errors.is_empty() {
        Ok(())
    } else {
        Err(check.errors)
    }
}

pub fn validate_manual_effect(effect: &Effect) -> Result<(), Vec<ValidationError>> {
    let mut check = Checker { errors: Vec::new() };
    let scope = Scope {
        spell_level: None,
        has_save: false,
        action_is_instantaneous: true,
    };

    check.effect("effect", effect, scope, Branch::Main);
    if check.errors.is_empty() {
        Ok(())
    } else {
        Err(check.errors)
    }
}
