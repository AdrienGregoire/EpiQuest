/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** spells.rs
 */


use super::{Draft, scaling, text};
use crate::model::{MappedAction, Spell};
use regex::Regex;
use rules::Ability;
use rules::effect::{
    Action, Activation, AreaOrigin, AreaShape, AttackKind, Cost, DamageType, Duration,
    EFFECT_FORMAT_VERSION, Effect, Formula, Range, Resolution, Source, SourceKind, Targeting,
};
use serde_json::Value;
use std::sync::LazyLock;

static AMOUNT_UNIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(\d+) ([a-z]+?)s?$").unwrap());
static EXTRA_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)one (?:additional|more) (\w+) for each (?:spell )?slot level above").unwrap()
});
static UP_TO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)up to (one|two|three|four|five|six) creatures").unwrap());

fn number_word(word: &str) -> u32 {
    match word.to_lowercase().as_str() {
        "two" => 2,
        "three" => 3,
        "four" => 4,
        "five" => 5,
        "six" => 6,
        _ => 1,
    }
}

fn field<'a>(spell: &'a Spell, name: &str) -> Option<&'a str> {
    spell
        .data
        .get(name)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn ability(name: &str) -> Option<Ability> {
    let short: String = name.chars().take(3).collect();

    serde_json::from_value(Value::String(short.to_lowercase())).ok()
}

fn activation(casting_time: &str, draft: &mut Draft) -> Activation {
    match casting_time {
        "action" => Activation::Action,
        "bonus-action" => Activation::BonusAction,
        "reaction" => Activation::Reaction,
        t if t.ends_with("minute") || t.ends_with("minutes") => Activation::Minute,
        t if t.ends_with("hour") || t.ends_with("hours") => Activation::Hour,
        other => {
            draft.partial(format!("unknown casting time '{other}'"));
            Activation::Action
        }
    }
}

fn range(text: &str, draft: &mut Draft) -> Range {
    match text {
        "Self" => Range::SelfOnly,
        "Touch" => Range::Touch,
        "Sight" => Range::Sight,
        "Unlimited" => Range::Unlimited,
        other => match AMOUNT_UNIT.captures(&other.to_lowercase()) {
            Some(c) if &c[2] == "feet" || &c[2] == "foot" => Range::Feet {
                normal: c[1].parse().unwrap_or(0),
                long: None,
            },
            Some(c) if &c[2] == "mile" => Range::Feet {
                normal: c[1].parse::<u32>().unwrap_or(0) * 5280,
                long: None,
            },
            _ => {
                draft.note(format!("range '{other}' kept as unlimited"));
                Range::Unlimited
            }
        },
    }
}

fn duration(text: &str, draft: &mut Draft) -> Duration {
    let lower = text.to_lowercase();

    if lower == "instantaneous" {
        return Duration::Instantaneous;
    }
    if lower.starts_with("until dispelled") {
        return Duration::UntilDispelled;
    }
    if let Some(c) = AMOUNT_UNIT.captures(&lower) {
        let count: u32 = c[1].parse().unwrap_or(0);
        match &c[2] {
            "round" => return Duration::Rounds { count },
            "minute" => return Duration::Minutes { count },
            "hour" => return Duration::Hours { count },
            "day" => return Duration::Hours { count: count * 24 },
            _ => {}
        }
    }
    draft.note(format!(
        "duration '{text}' kept as special (ended by the GM)"
    ));
    Duration::Special
}

fn targeting(spell: &Spell, range: &Range, desc: &str, draft: &mut Draft) -> Targeting {
    let size = spell
        .data
        .get("shape_size")
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;
    let origin = if *range == Range::SelfOnly {
        AreaOrigin::SelfOrigin
    } else {
        AreaOrigin::Point
    };
    let structured = match field(spell, "shape_type") {
        Some("sphere") => Some(AreaShape::Sphere { radius_ft: size }),
        Some("cube") => Some(AreaShape::Cube { size_ft: size }),
        Some("cone") => Some(AreaShape::Cone { length_ft: size }),
        Some("line") => Some(AreaShape::Line {
            length_ft: size,
            width_ft: 5,
        }),
        Some("cylinder") => Some(AreaShape::Cylinder {
            radius_ft: size,
            height_ft: size,
        }),
        _ => None,
    };
    let area = match (structured, text::area(desc)) {
        (Some(s), Some(t)) if std::mem::discriminant(&s) == std::mem::discriminant(&t) => Some(t),
        (s, _) => s.filter(|_| size > 0),
    };
    let higher = field(spell, "higher_level").unwrap_or_default();
    let extra = EXTRA_TARGET.captures(higher).map(|c| c[1].to_lowercase());

    match (area, range, extra.as_deref()) {
        (Some(area), _, _) => Targeting::Area { area, origin },
        (None, _, Some(word @ ("creature" | "target" | "humanoid"))) => Targeting::Multiple {
            count: UP_TO.captures(desc).map_or(1, |c| number_word(&c[1])),
            per_slot_level: 1,
            same_target_allowed: false,
            filter: if word == "humanoid" {
                rules::effect::TargetFilter::Humanoid
            } else {
                Default::default()
            },
        },
        (None, _, Some(other)) => {
            draft.partial(format!("one more {other} per slot level: not mapped"));
            Targeting::Single {
                filter: Default::default(),
            }
        }
        (None, Range::SelfOnly, None) => Targeting::SelfOnly,
        (None, _, None) => Targeting::Single {
            filter: Default::default(),
        },
    }
}

fn options(spell: &Spell, prefix: &str) -> Vec<(u8, String)> {
    spell
        .data
        .get("casting_options")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(|o| {
            let level = o
                .get("type")?
                .as_str()?
                .strip_prefix(prefix)?
                .parse()
                .ok()?;
            let roll = o.get("damage_roll")?.as_str()?.trim();
            (!roll.is_empty()).then(|| (level, roll.to_string()))
        })
        .collect()
}

fn main_effect(spell: &Spell, desc: &str, draft: &mut Draft) -> Option<Effect> {
    let roll = field(spell, "damage_roll")?;
    let types: Vec<DamageType> = spell
        .data
        .get("damage_types")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(|t| text::damage_type(t.as_str()?))
        .collect();
    let per_slot_level = if spell.level > 0 {
        match scaling::per_slot_increment(roll, spell.level as u8, &options(spell, "slot_level_")) {
            Ok(step) => step.map(Formula::new),
            Err(reason) => {
                draft.partial(format!("upcasting not mapped: {reason}"));
                None
            }
        }
    } else {
        None
    };
    let mut formula = roll.to_string();

    if text::adds_spellcasting_modifier(desc) {
        formula.push_str(" + @spell_mod");
    }
    let formula = Formula::new(formula);
    match types.as_slice() {
        [damage_type, rest @ ..] => {
            if !rest.is_empty() {
                draft.partial(format!(
                    "several damage types {types:?}: only {damage_type:?} is mapped"
                ));
            }
            let cantrip_scaling = spell.level == 0
                && scaling::is_standard_cantrip_scaling(roll, &options(spell, "player_level_"));
            if spell.level == 0 && !cantrip_scaling {
                draft.partial("cantrip damage progression not mapped");
            }
            Some(Effect::Damage {
                formula,
                damage_type: *damage_type,
                per_slot_level,
                cantrip_scaling,
            })
        }
        [] if text::temporary_hit_points(desc) => Some(Effect::TemporaryHitPoints {
            formula,
            per_slot_level,
        }),
        [] if text::heals(desc) => Some(Effect::Healing {
            formula,
            per_slot_level,
        }),
        [] => {
            draft.partial(format!(
                "roll '{roll}' is neither damage nor healing (bonus, table...): not mapped"
            ));
            None
        }
    }
}

pub fn map_spell(spell: &Spell) -> MappedAction {
    let mut draft = Draft::default();
    let desc = field(spell, "desc").unwrap_or_default();
    let range = range(field(spell, "range_text").unwrap_or("Self"), &mut draft);
    let duration = duration(&spell.duration, &mut draft);
    let save = field(spell, "saving_throw_ability").and_then(ability);
    let attack = desc.to_lowercase().contains("spell attack");
    let flagged_attack = spell.data.get("attack_roll").and_then(Value::as_bool) == Some(true);

    if flagged_attack && !attack {
        draft.note("Open5e flags an attack roll that the text does not describe: ignored");
    }
    let mut effects: Vec<Effect> = main_effect(spell, desc, &mut draft).into_iter().collect();
    let has_damage = matches!(effects.first(), Some(Effect::Damage { .. }));
    let conditions = text::applied_conditions(desc);
    let higher = field(spell, "higher_level").unwrap_or_default();
    let scales = effects.iter().any(|e| {
        matches!(
            e,
            Effect::Damage {
                per_slot_level: Some(_),
                ..
            } | Effect::Healing {
                per_slot_level: Some(_),
                ..
            } | Effect::TemporaryHitPoints {
                per_slot_level: Some(_),
                ..
            }
        )
    });

    if spell.level > 0 && !higher.is_empty() && !scales && !EXTRA_TARGET.is_match(higher) {
        draft.partial(format!(
            "higher levels not mapped: \"{}\"",
            text::excerpt(higher)
        ));
    }

    if !conditions.is_empty() && duration.is_instantaneous() {
        draft.partial("condition duration is not given by the spell duration");
    }
    for condition in conditions {
        effects.push(Effect::Condition {
            condition,
            level: None,
            duration: duration.is_instantaneous().then_some(Duration::Special),
            repeat_save: save.and_then(|_| text::repeat_save(desc)),
        });
    }
    let resolution = match (save, attack) {
        (Some(ability), with_attack) => {
            if with_attack {
                draft.partial("attack roll and saving throw: only the saving throw is mapped");
            }
            let half = has_damage && text::half_damage_on_success(desc);
            Resolution::SavingThrow {
                ability,
                dc: Formula::new("@spell_dc"),
                on_fail: effects,
                on_success: if half {
                    vec![Effect::HalfDamage]
                } else {
                    vec![]
                },
            }
        }
        (None, true) => Resolution::Attack {
            attack: if matches!(range, Range::Touch | Range::SelfOnly) {
                AttackKind::MeleeSpell
            } else {
                AttackKind::RangedSpell
            },
            bonus: Formula::new("@spell_attack"),
            on_hit: effects,
            on_miss: vec![],
        },
        (None, false) => Resolution::Automatic { effects },
    };
    let empty = match &resolution {
        Resolution::Automatic { effects } => effects.is_empty(),
        Resolution::Attack { on_hit, .. } => on_hit.is_empty(),
        Resolution::SavingThrow { on_fail, .. } => on_fail.is_empty(),
    };
    let concentration = spell.concentration && !duration.is_instantaneous();
    let action = (!empty).then(|| Action {
        format_version: EFFECT_FORMAT_VERSION,
        name: spell.name.clone(),
        source: Source {
            kind: SourceKind::Spell,
            slug: Some(spell.slug.clone()),
            spell_level: Some(spell.level as u8),
        },
        activation: activation(&spell.casting_time, &mut draft),
        cost: if spell.level > 0 {
            vec![Cost::SpellSlot {
                level: spell.level as u8,
            }]
        } else {
            vec![]
        },
        targeting: targeting(spell, &range, desc, &mut draft),
        range,
        resolution,
        duration,
        concentration,
        description: desc.to_string(),
    });

    if action.is_none() {
        draft.note("no damage, healing or condition in the structured data");
    }
    draft.finish(
        format!("spell:{}", spell.slug),
        SourceKind::Spell,
        &spell.slug,
        &spell.name,
        action,
    )
}
