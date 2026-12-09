/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** monsters.rs
 */

use super::{Draft, text};
use crate::creation::slugify;
use crate::model::{MappedAction, Monster};
use regex::Regex;
use rules::Ability;
use rules::effect::{
    Action, Activation, AreaOrigin, AttackKind, Cost, Duration, EFFECT_FORMAT_VERSION, Effect,
    Formula, Range, Resolution, Source, SourceKind, Targeting,
};
use serde_json::Value;
use std::collections::HashSet;
use std::sync::LazyLock;

static SAVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(Strength|Dexterity|Constitution|Intelligence|Wisdom|Charisma) Saving Throw: DC (\d+), ([^.]*)\.\s*(.*)$")
        .unwrap()
});
static OUTCOME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(Failure or Success|First Failure|Second Failure|Failure|Success):\s*").unwrap()
});
static WITHIN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"within (\d+) feet").unwrap());
static NAME_SUFFIX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*\((?:Recharge [^)]*|\d+/Day[^)]*)\)$").unwrap());

fn str_of<'a>(v: &'a Value, field: &str) -> Option<&'a str> {
    v.get(field).and_then(Value::as_str)
}

fn int_of(v: &Value, field: &str) -> Option<i64> {
    v.get(field).and_then(Value::as_i64)
}

fn number(c: &regex::Captures, i: usize) -> u32 {
    c[i].parse().unwrap_or(0)
}

fn activation(action: &Value) -> Activation {
    match str_of(action, "action_type") {
        Some("BONUS_ACTION") => Activation::BonusAction,
        Some("REACTION") => Activation::Reaction,
        Some("LEGENDARY_ACTION") => Activation::LegendaryAction,
        _ => Activation::Action,
    }
}

fn costs(action: &Value) -> Vec<Cost> {
    let mut costs = Vec::new();

    if let Some(limit) = action.get("usage_limits").filter(|l| l.is_object()) {
        let param = int_of(limit, "param").unwrap_or(0);
        match str_of(limit, "type") {
            Some("RECHARGE_ON_ROLL" | "RECHARGE") => costs.push(Cost::Recharge {
                min_roll: param as u8,
            }),
            Some("PER_DAY") => costs.push(Cost::PerDay { uses: param as u32 }),
            _ => {}
        }
    }
    if activation(action) == Activation::LegendaryAction {
        costs.push(Cost::Uses {
            resource: "legendary-actions".to_string(),
            amount: int_of(action, "legendary_action_cost").unwrap_or(1).max(1) as u32,
        });
    }
    costs
}

fn dice(count: Option<i64>, die: Option<&str>, bonus: Option<i64>) -> Option<String> {
    let bonus = bonus.unwrap_or(0);
    let dice = match (count, die.map(|d| d.trim_start_matches(['D', 'd']))) {
        (Some(c), Some(d)) if c > 0 => format!("{c}d{d}"),
        _ if bonus > 0 => return Some(bonus.to_string()),
        _ => return None,
    };
    Some(match bonus {
        0 => dice,
        b if b > 0 => format!("{dice} + {b}"),
        b => format!("{dice} - {}", -b),
    })
}

fn damage(formula: String, type_name: Option<&str>) -> Option<Effect> {
    Some(Effect::Damage {
        formula: Formula::new(formula),
        damage_type: text::damage_type(type_name?)?,
        per_slot_level: None,
        cantrip_scaling: false,
    })
}

fn check_text(sentences: &[String], mapped_damage: usize, draft: &mut Draft) {
    let in_text: usize = sentences.iter().map(|s| text::damages(s).len()).sum();

    if in_text != mapped_damage {
        draft.partial(format!(
            "{in_text} damage phrases in the text, {mapped_damage} mapped"
        ));
    }
    for sentence in sentences {
        let explained =
            !text::damages(sentence).is_empty() || !text::applied_conditions(sentence).is_empty();

        if !explained || text::is_conditional(sentence) {
            draft.partial(format!("not mapped: \"{}\"", text::excerpt(sentence)));
        }
    }
}

fn attack(raw: &Value, desc: &str, draft: &mut Draft) -> Option<(Range, Resolution)> {
    let a = raw.get("attacks")?.as_array()?.first()?;
    let reach = int_of(a, "reach");
    let spell = str_of(a, "attack_type") == Some("SPELL");
    let kind = match (spell, reach.is_some()) {
        (false, true) => AttackKind::MeleeWeapon,
        (false, false) => AttackKind::RangedWeapon,
        (true, true) => AttackKind::MeleeSpell,
        (true, false) => AttackKind::RangedSpell,
    };
    let range = match (reach, int_of(a, "range")) {
        (Some(r), Some(normal)) => {
            draft.note(format!("can also be used at range {normal} ft."));
            Range::Feet {
                normal: r as u32,
                long: None,
            }
        }
        (Some(r), None) => Range::Feet {
            normal: r as u32,
            long: None,
        },
        (None, normal) => Range::Feet {
            normal: normal.unwrap_or(5) as u32,
            long: int_of(a, "long_range").map(|l| l as u32),
        },
    };
    let has_extra_dice = int_of(a, "extra_damage_die_count").is_some_and(|c| c > 0);
    let type_name = |field: &str| a.get(field).and_then(|t| str_of(t, "name"));
    let main_type = type_name("damage_type").or_else(|| {
        (!has_extra_dice)
            .then(|| type_name("extra_damage_type"))
            .flatten()
    });
    let mut on_hit: Vec<Effect> = Vec::new();

    if let Some(f) = dice(
        int_of(a, "damage_die_count"),
        str_of(a, "damage_die_type"),
        int_of(a, "damage_bonus"),
    ) {
        on_hit.extend(damage(f, main_type));
    }
    if has_extra_dice
        && let Some(f) = dice(
            int_of(a, "extra_damage_die_count"),
            str_of(a, "extra_damage_die_type"),
            int_of(a, "extra_damage_bonus"),
        )
    {
        on_hit.extend(damage(f, type_name("extra_damage_type")));
    }
    if on_hit.is_empty() {
        return None;
    }
    check_text(&text::sentences(desc), on_hit.len(), draft);
    Some((
        range,
        Resolution::Attack {
            attack: kind,
            bonus: Formula::new(int_of(a, "to_hit_mod").unwrap_or(0).to_string()),
            on_hit,
            on_miss: vec![],
        },
    ))
}

fn save_targets(header: &str, draft: &mut Draft) -> (Range, Targeting) {
    let within = WITHIN.captures(header).map(|c| number(&c, 1));
    let in_range = |default: Range| {
        within.map_or(default, |feet| Range::Feet {
            normal: feet,
            long: None,
        })
    };

    if let Some(area) = text::area(header) {
        if text::starts_from_self(&area) {
            let targeting = Targeting::Area {
                area,
                origin: AreaOrigin::SelfOrigin,
            };
            return (Range::SelfOnly, targeting);
        }
        let targeting = Targeting::Area {
            area,
            origin: AreaOrigin::Point,
        };
        return (in_range(Range::Sight), targeting);
    }
    if !header.starts_with("one ") {
        draft.partial(format!("targets not mapped: \"{}\"", text::excerpt(header)));
    }
    let single = Targeting::Single {
        filter: Default::default(),
    };
    (
        in_range(Range::Feet {
            normal: 5,
            long: None,
        }),
        single,
    )
}

fn condition_duration(failure: &str, draft: &mut Draft) -> Duration {
    let lower = failure.to_lowercase();

    if lower.contains("until the end of") || lower.contains("until the start of") {
        Duration::Rounds { count: 1 }
    } else if lower.contains("for 1 minute") {
        Duration::Minutes { count: 1 }
    } else if lower.contains("for 1 hour") {
        Duration::Hours { count: 1 }
    } else {
        draft.note("condition duration not given: ended by the GM");
        Duration::Special
    }
}

fn saving_throw(desc: &str, draft: &mut Draft) -> Option<(Range, Targeting, Resolution)> {
    let c = SAVE.captures(desc)?;
    let ability: Ability = serde_json::from_value(Value::String(c[1][..3].to_lowercase())).ok()?;
    let (range, targeting) = save_targets(&c[3], draft);
    let body = &c[4];
    let labels: Vec<(String, usize, usize)> = OUTCOME
        .captures_iter(body)
        .map(|m| {
            let whole = m.get(0).unwrap();
            (m[1].to_string(), whole.start(), whole.end())
        })
        .collect();
    let segment = |label: &str| -> Option<&str> {
        let i = labels.iter().position(|(l, _, _)| l == label)?;
        let end = labels.get(i + 1).map_or(body.len(), |next| next.1);
        Some(body[labels[i].2..end].trim())
    };
    let failure = segment("Failure")?;
    let mut on_fail: Vec<Effect> = text::damages(failure)
        .into_iter()
        .map(|(formula, damage_type)| Effect::Damage {
            formula,
            damage_type,
            per_slot_level: None,
            cantrip_scaling: false,
        })
        .collect();
    let damage_count = on_fail.len();
    let conditions = text::applied_conditions(failure);

    if !conditions.is_empty() {
        let duration = condition_duration(failure, draft);
        for condition in conditions {
            on_fail.push(Effect::Condition {
                condition,
                level: None,
                duration: Some(duration.clone()),
                repeat_save: text::repeat_save(failure),
            });
        }
    }
    if on_fail.is_empty() {
        return None;
    }
    check_text(&text::sentences(failure), damage_count, draft);
    let on_success = match segment("Success") {
        Some(s) if text::half_damage_on_success(s) && damage_count > 0 => vec![Effect::HalfDamage],
        Some(s) if !s.is_empty() => {
            draft.partial(format!(
                "success effect not mapped: \"{}\"",
                text::excerpt(s)
            ));
            vec![]
        }
        _ => vec![],
    };
    for (label, _, _) in &labels {
        if label != "Failure" && label != "Success" {
            draft.partial(format!("\"{label}\" outcome not mapped"));
        }
    }
    Some((
        range,
        targeting,
        Resolution::SavingThrow {
            ability,
            dc: Formula::new(&c[2]),
            on_fail,
            on_success,
        },
    ))
}

fn map_action(monster: &Monster, raw: &Value, slug: String) -> MappedAction {
    let mut draft = Draft::default();
    let name = str_of(raw, "name").unwrap_or("Action").to_string();
    let desc = str_of(raw, "desc").unwrap_or_default();
    let mapped = if name.starts_with("Multiattack") {
        draft.note("multiattack: a combination of the other actions, chosen by the GM");
        None
    } else if let Some((range, resolution)) = attack(raw, desc, &mut draft) {
        let single = Targeting::Single {
            filter: Default::default(),
        };
        Some((range, single, resolution))
    } else if let Some(found) = saving_throw(desc, &mut draft) {
        Some(found)
    } else {
        draft.note("no attack roll or saving throw: applied by the GM");
        None
    };
    let action = mapped.map(|(range, targeting, resolution)| Action {
        format_version: EFFECT_FORMAT_VERSION,
        name: name.clone(),
        source: Source {
            kind: SourceKind::Monster,
            slug: Some(monster.slug.clone()),
            spell_level: None,
        },
        activation: activation(raw),
        cost: costs(raw),
        range,
        targeting,
        resolution,
        duration: Duration::Instantaneous,
        concentration: false,
        description: desc.to_string(),
    });

    draft.finish(slug, SourceKind::Monster, &monster.slug, &name, action)
}

pub fn map_monster(monster: &Monster) -> Vec<MappedAction> {
    let actions = monster
        .data
        .get("actions")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut used = HashSet::new();

    actions
        .iter()
        .map(|raw| {
            let name = str_of(raw, "name").unwrap_or("action");
            let base = format!(
                "monster:{}:{}",
                monster.slug,
                slugify(&NAME_SUFFIX.replace(name, ""))
            );
            let mut slug = base.clone();
            let mut n = 2;

            while !used.insert(slug.clone()) {
                slug = format!("{base}-{n}");
                n += 1;
            }
            map_action(monster, raw, slug)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Coverage;
    use rules::effect::{AreaShape, DamageType};
    use serde_json::json;

    fn monster(actions: Value) -> Monster {
        Monster {
            slug: "test-dragon".into(),
            name: "Test Dragon".into(),
            challenge_rating: 10.0,
            size: "Large".into(),
            monster_type: "Dragon".into(),
            armor_class: 18,
            hit_points: 200,
            hit_dice: "16d12 + 80".into(),
            experience_points: 5900,
            data: json!({ "actions": actions }),
        }
    }

    #[test]
    fn breath_weapon_from_save_line() {
        let m = monster(json!([{
            "name": "Acid Breath (Recharge 5-6)", "action_type": "ACTION",
            "usage_limits": { "type": "RECHARGE_ON_ROLL", "param": 5 },
            "desc": "Dexterity Saving Throw: DC 18, each creature in a 60-foot-long, 5-foot-wide Line. Failure: 54 (12d8) Acid damage. Success: Half damage."
        }]));
        let mapped = &map_monster(&m)[0];
        let action = mapped.action.as_ref().unwrap();

        assert_eq!(mapped.slug, "monster:test-dragon:acid-breath");
        assert_eq!(mapped.coverage, Coverage::Full);
        assert_eq!(action.cost, [Cost::Recharge { min_roll: 5 }]);
        assert!(matches!(
            action.targeting,
            Targeting::Area {
                area: AreaShape::Line {
                    length_ft: 60,
                    width_ft: 5
                },
                origin: AreaOrigin::SelfOrigin
            }
        ));
        let Resolution::SavingThrow { dc, on_success, .. } = &action.resolution else {
            panic!("expected a saving throw");
        };
        assert_eq!(dc.as_str(), "18");
        assert_eq!(on_success, &[Effect::HalfDamage]);
    }

    #[test]
    fn condition_with_duration_from_failure_text() {
        let m = monster(json!([{
            "name": "Frightful Presence", "action_type": "LEGENDARY_ACTION", "legendary_action_cost": 2,
            "desc": "Wisdom Saving Throw: DC 16, one creature the dragon can see within 120 feet. Failure: The target has the Frightened condition until the end of its next turn."
        }]));
        let action = map_monster(&m)[0].action.clone().unwrap();

        assert_eq!(action.activation, Activation::LegendaryAction);
        assert_eq!(
            action.range,
            Range::Feet {
                normal: 120,
                long: None
            }
        );
        let Resolution::SavingThrow { on_fail, .. } = &action.resolution else {
            panic!("expected a saving throw");
        };
        assert_eq!(
            on_fail[0],
            Effect::Condition {
                condition: "frightened".into(),
                level: None,
                duration: Some(Duration::Rounds { count: 1 }),
                repeat_save: None,
            }
        );
    }

    #[test]
    fn attack_damage_type_quirk_and_rider() {
        let m = monster(json!([{
            "name": "Bite", "action_type": "ACTION",
            "attacks": [{
                "attack_type": "WEAPON", "to_hit_mod": 9, "reach": 15,
                "damage_die_count": 2, "damage_die_type": "D6", "damage_bonus": 5,
                "damage_type": null, "extra_damage_die_count": null,
                "extra_damage_type": { "name": "Bludgeoning" }
            }],
            "desc": "Melee Attack Roll: +9, reach 15 ft. 12 (2d6 + 5) Bludgeoning damage. If the target is a Large or smaller creature, it has the Grappled condition."
        }]));
        let mapped = &map_monster(&m)[0];
        let Resolution::Attack { on_hit, bonus, .. } = &mapped.action.as_ref().unwrap().resolution
        else {
            panic!("expected an attack");
        };

        assert_eq!(bonus.as_str(), "9");
        assert!(matches!(
            &on_hit[0],
            Effect::Damage { formula, damage_type: DamageType::Bludgeoning, .. } if formula.as_str() == "2d6 + 5"
        ));
        assert_eq!(mapped.coverage, Coverage::Partial);
    }

    #[test]
    fn multiattack_is_manual() {
        let m = monster(
            json!([{ "name": "Multiattack", "desc": "The dragon makes three Rend attacks." }]),
        );

        assert_eq!(map_monster(&m)[0].coverage, Coverage::Manual);
    }
}
