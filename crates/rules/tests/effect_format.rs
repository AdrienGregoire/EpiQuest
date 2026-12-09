/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** effect_format.rs
 */

use rules::effect::{
    AreaShape, DamageType, Duration, Effect, Resolution, Targeting, Trigger, validate_manual_effect,
};
use rules::{Action, EffectError};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

fn fixtures(dir: &str) -> Vec<(String, String)> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(dir);
    let mut files: Vec<(String, String)> = fs::read_dir(&path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            (name, fs::read_to_string(&p).unwrap())
        })
        .collect();

    files.sort();
    files
}

fn fixture(name: &str) -> Value {
    let (_, text) = fixtures("actions")
        .into_iter()
        .find(|(file, _)| file == &format!("{name}.json"))
        .unwrap();

    serde_json::from_str(&text).unwrap()
}

fn errors(value: Value) -> Vec<String> {
    match Action::from_json(&value.to_string()) {
        Ok(_) => Vec::new(),
        Err(EffectError::Invalid(errors)) => errors.iter().map(ToString::to_string).collect(),
        Err(EffectError::Json(e)) => vec![format!("json: {e}")],
    }
}

fn assert_error(value: Value, expected: &str) {
    let errors = errors(value);

    assert!(
        errors.iter().any(|e| e.contains(expected)),
        "expected an error containing '{expected}', got {errors:?}"
    );
}

#[test]
fn every_action_fixture_is_valid() {
    let files = fixtures("actions");

    assert!(files.len() >= 10);
    for (name, text) in files {
        if let Err(e) = Action::from_json(&text) {
            panic!("{name}: {e}");
        }
    }
}

#[test]
fn actions_survive_a_json_round_trip() {
    for (name, text) in fixtures("actions") {
        let action = Action::from_json(&text).unwrap();
        let again = Action::from_json(&action.to_json_pretty()).unwrap();

        assert_eq!(action, again, "{name}");
    }
}

#[test]
fn fireball_matches_annex_a4() {
    let action: Action = serde_json::from_value(fixture("fireball")).unwrap();

    assert_eq!(action.source.spell_level, Some(3));
    assert!(matches!(
        action.targeting,
        Targeting::Area {
            area: AreaShape::Sphere { radius_ft: 20 },
            ..
        }
    ));
    let Resolution::SavingThrow {
        on_fail,
        on_success,
        ..
    } = &action.resolution
    else {
        panic!("fireball is a saving throw");
    };
    assert!(matches!(
        &on_fail[0],
        Effect::Damage {
            damage_type: DamageType::Fire,
            ..
        }
    ));
    assert_eq!(on_success, &[Effect::HalfDamage]);
}

#[test]
fn gm_on_fire_effect_from_annex_a1_is_valid() {
    let (_, text) = &fixtures("manual")[0];
    let effect: Effect = serde_json::from_str(text).unwrap();

    validate_manual_effect(&effect).unwrap();
    let Effect::Custom {
        trigger, duration, ..
    } = &effect
    else {
        panic!("on fire is a free effect");
    };
    assert_eq!(*trigger, Trigger::StartOfTurn);
    assert_eq!(duration.as_ref().and_then(Duration::rounds), Some(2));
}

#[test]
fn unknown_fields_are_rejected() {
    let mut fireball = fixture("fireball");

    fireball["resolution"]["on_fail"][0]["damge_type"] = json!("fire");
    assert_error(fireball, "json: unknown field `damge_type`");
}

#[test]
fn unknown_condition_is_rejected() {
    let mut hold = fixture("hold-person");

    hold["resolution"]["on_fail"][0]["condition"] = json!("sleepy");
    assert_error(
        hold,
        "resolution.on_fail[0].condition: unknown condition 'sleepy'",
    );
}

#[test]
fn unknown_formula_variable_is_rejected() {
    let mut cure = fixture("cure-wounds");

    cure["resolution"]["effects"][0]["formula"] = json!("2d8 + @wisdom");
    assert_error(
        cure,
        "resolution.effects[0].formula: unknown variable @wisdom",
    );
}

#[test]
fn invalid_dice_is_rejected() {
    let mut fireball = fixture("fireball");

    fireball["resolution"]["on_fail"][0]["formula"] = json!("8d");
    assert_error(fireball, "resolution.on_fail[0].formula");
}

#[test]
fn dc_and_attack_bonus_cannot_be_dice() {
    let mut fireball = fixture("fireball");
    let mut bolt = fixture("fire-bolt");

    fireball["resolution"]["dc"] = json!("1d20");
    bolt["resolution"]["bonus"] = json!("1d4 + @spell_attack");
    assert_error(fireball, "resolution.dc: '1d20' must be a fixed value");
    assert_error(bolt, "resolution.bonus");
}

#[test]
fn half_damage_only_after_failed_save_damage() {
    let mut bolt = fixture("fire-bolt");
    let mut hold = fixture("hold-person");

    bolt["resolution"]["on_miss"] = json!([{ "type": "half_damage" }]);
    hold["resolution"]["on_success"] = json!([{ "type": "half_damage" }]);
    assert_error(
        bolt,
        "half_damage is only allowed in saving_throw.on_success",
    );
    assert_error(hold, "half_damage needs a damage effect in on_fail");
}

#[test]
fn concentration_needs_a_duration() {
    let mut fireball = fixture("fireball");

    fireball["concentration"] = json!(true);
    assert_error(fireball, "concentration: concentration needs a duration");
}

#[test]
fn spell_slot_and_spell_level_must_agree() {
    let mut fireball = fixture("fireball");
    let mut bolt = fixture("fire-bolt");
    let mut sword = fixture("longsword");

    fireball["cost"][0]["level"] = json!(2);
    bolt["cost"] = json!([{ "kind": "spell_slot", "level": 1 }]);
    sword["source"]["spell_level"] = json!(1);
    assert_error(fireball, "a level 3 spell needs a slot of level 3 or more");
    assert_error(bolt, "a cantrip does not use a spell slot");
    assert_error(sword, "only spells have a spell_level");
}

#[test]
fn upcasting_rules() {
    let mut bolt = fixture("fire-bolt");
    let mut fireball = fixture("fireball");

    bolt["resolution"]["on_hit"][0]["per_slot_level"] = json!("1d10");
    fireball["resolution"]["on_fail"][0]["cantrip_scaling"] = json!(true);
    assert_error(
        bolt,
        "per_slot_level only applies to spells of level 1 or more",
    );
    assert_error(fireball, "cantrip_scaling only applies to cantrips");
}

#[test]
fn repeat_save_needs_a_saving_throw() {
    let mut bless = fixture("bless");

    bless["resolution"]["effects"] = json!([
        { "type": "condition", "condition": "prone", "repeat_save": "end_of_turn" }
    ]);
    assert_error(bless, "repeat_save needs a saving_throw resolution");
}

#[test]
fn advantage_only_on_d20_tests() {
    let mut bless = fixture("bless");

    bless["resolution"]["effects"][0] = json!({
        "type": "modifier", "applies_to": "armor_class", "value": { "kind": "advantage" }
    });
    assert_error(bless, "advantage and disadvantage only apply to");
}

#[test]
fn exhaustion_level_is_bounded() {
    let mut hold = fixture("hold-person");

    hold["resolution"]["on_fail"][0] =
        json!({ "type": "condition", "condition": "exhaustion", "level": 7 });
    assert_error(hold, "exhaustion level must be between 1 and 6");
}

#[test]
fn manual_turn_trigger_needs_a_duration() {
    let effect: Effect = serde_json::from_value(json!({
        "type": "custom", "name": "Bleeding", "trigger": "start_of_turn",
        "effects": [{ "type": "damage", "formula": "1d4", "damage_type": "slashing" }]
    }))
    .unwrap();
    let errors = validate_manual_effect(&effect).unwrap_err();

    assert_eq!(errors[0].path, "effect.duration");
}

#[test]
fn custom_effects_cannot_be_nested() {
    let effect: Effect = serde_json::from_value(json!({
        "type": "custom", "name": "Outer", "trigger": "manual",
        "effects": [{ "type": "custom", "name": "Inner", "trigger": "manual" }]
    }))
    .unwrap();
    let errors = validate_manual_effect(&effect).unwrap_err();

    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("cannot be nested"))
    );
}

#[test]
fn every_error_is_reported_at_once() {
    let mut fireball = fixture("fireball");

    fireball["name"] = json!("");
    fireball["resolution"]["dc"] = json!("@nope");
    fireball["concentration"] = json!(true);
    assert_eq!(errors(fireball).len(), 3);
}

#[test]
fn monster_costs_and_legendary_actions() {
    let mut scimitar = fixture("goblin-scimitar");

    scimitar["activation"] = json!("legendary_action");
    scimitar["cost"] = json!([
        { "kind": "recharge", "min_roll": 5 },
        { "kind": "per_day", "uses": 3 }
    ]);
    assert!(errors(scimitar.clone()).is_empty());
    scimitar["cost"] = json!([{ "kind": "recharge", "min_roll": 7 }]);
    assert_error(scimitar, "recharge min_roll must be between 2 and 6");
}

#[test]
fn finesse_variable_is_known() {
    let mut sword = fixture("longsword");

    sword["resolution"]["bonus"] = json!("@prof + @finesse");
    assert!(errors(sword).is_empty());
}
