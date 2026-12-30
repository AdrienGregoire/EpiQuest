/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** reference_characters.rs
 */

mod common;

use common::{
    FEATS, assert_breakdowns_add_up, equipment_item, level_one_character, pick_spells, progression,
    stats_input,
};
use rules::Ability::{self, Cha, Con, Dex, Int, Str, Wis};
use rules::levelup::{LevelUpChoices, level_up, requirements};
use rules::stats::{Currency, DerivedStats, HitPointRule, Size, compute};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
struct FixtureItem {
    slug: String,
    quantity: u32,
    equipped: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ExpectedSpellcasting {
    ability: Ability,
    save_dc: i32,
    attack_bonus: i32,
    slots: Vec<u8>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct LevelSpec {
    level: u8,
    #[serde(default)]
    choices: Option<LevelUpChoices>,
    #[serde(default)]
    equipment: Option<Vec<FixtureItem>>,
    modifiers: [i32; 6],
    proficiency_bonus: i32,
    saving_throws: [i32; 6],
    armor_class: i32,
    hit_point_maximum: i32,
    feature_hp_bonus: i32,
    initiative: i32,
    spellcasting: Option<ExpectedSpellcasting>,
    carrying_weight_lb: f64,
    carrying_capacity_lb: f64,
    push_drag_lift_lb: f64,
    over_capacity: bool,
    speed_penalty_ft: i32,
    stealth_disadvantage: bool,
    warnings_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct CharacterFixture {
    name: String,
    species: String,
    class: String,
    size: Size,
    scores: [u8; 6],
    starting_feats: Vec<String>,
    equipment: Vec<FixtureItem>,
    currency: Currency,
    levels: Vec<LevelSpec>,
}

fn load_fixtures() -> Vec<(String, CharacterFixture)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/characters");
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("json"))
        .collect();
    entries.sort();

    entries
        .into_iter()
        .map(|path| {
            let label = path.file_name().unwrap().to_string_lossy().into_owned();
            let raw = fs::read_to_string(&path).unwrap();
            let parsed: CharacterFixture = serde_json::from_str(&raw).unwrap();
            (label, parsed)
        })
        .collect()
}

fn check_stats(label: &str, expected: &LevelSpec, derived: &DerivedStats) {
    let mods = [Str, Dex, Con, Int, Wis, Cha].map(|a| derived.modifier(a));
    let saves = [Str, Dex, Con, Int, Wis, Cha].map(|a| derived.saving_throw(a));

    assert_eq!(derived.level, expected.level, "{label} level");
    assert_eq!(mods, expected.modifiers, "{label} modifiers");
    assert_eq!(
        derived.proficiency_bonus, expected.proficiency_bonus,
        "{label} proficiency_bonus"
    );
    assert_eq!(saves, expected.saving_throws, "{label} saving_throws");
    assert_eq!(
        derived.armor_class.total, expected.armor_class,
        "{label} armor_class"
    );
    assert_eq!(
        derived.hit_point_maximum.total, expected.hit_point_maximum,
        "{label} hit_point_maximum"
    );
    assert_eq!(
        derived.initiative.total, expected.initiative,
        "{label} initiative"
    );

    match (&expected.spellcasting, &derived.spellcasting) {
        (None, None) => {}
        (Some(exp), Some(got)) => {
            assert_eq!(got.ability, exp.ability, "{label} spellcasting.ability");
            assert_eq!(got.save_dc, exp.save_dc, "{label} spellcasting.save_dc");
            assert_eq!(
                got.attack_bonus, exp.attack_bonus,
                "{label} spellcasting.attack_bonus"
            );
            assert_eq!(got.slots, exp.slots, "{label} spellcasting.slots");
        }
        (exp, got) => panic!("{label} spellcasting mismatch: expected {exp:?}, got {got:?}"),
    }

    assert_eq!(
        derived.carrying.weight_lb, expected.carrying_weight_lb,
        "{label} carrying.weight_lb"
    );
    assert_eq!(
        derived.carrying.capacity_lb, expected.carrying_capacity_lb,
        "{label} carrying.capacity_lb"
    );
    assert_eq!(
        derived.carrying.push_drag_lift_lb, expected.push_drag_lift_lb,
        "{label} carrying.push_drag_lift_lb"
    );
    assert_eq!(
        derived.carrying.over_capacity, expected.over_capacity,
        "{label} carrying.over_capacity"
    );
    assert_eq!(
        derived.speed_penalty_ft, expected.speed_penalty_ft,
        "{label} speed_penalty_ft"
    );
    assert_eq!(
        derived.stealth_disadvantage, expected.stealth_disadvantage,
        "{label} stealth_disadvantage"
    );
    assert_eq!(
        derived.warnings.len(),
        expected.warnings_count,
        "{label} warnings: {:?}",
        derived.warnings
    );

    assert_breakdowns_add_up(derived);
}

fn fill_spells_for_next_level(
    character: &rules::creation::Character,
    choices: &mut LevelUpChoices,
) {
    let p = progression(&character.class_id);
    let req = requirements(character, p, &FEATS).unwrap();
    if let Some(spells) = req.spells.filter(|s| s.lists_required) {
        if choices.cantrips.is_none() {
            let mut list: Vec<String> = character
                .cantrips
                .iter()
                .filter(|s| spells.cantrip_options.contains(s))
                .cloned()
                .collect();
            for opt in pick_spells(p, 0, spells.cantrip_options.len()) {
                if list.len() == spells.cantrips {
                    break;
                }
                if !list.contains(&opt) {
                    list.push(opt);
                }
            }
            choices.cantrips = Some(list);
        }
        if choices.spells.is_none() {
            let mut list: Vec<String> = character
                .spells
                .iter()
                .filter(|s| spells.spell_options.contains(s))
                .cloned()
                .collect();
            for opt in &spells.spell_options {
                if list.len() == spells.prepared_spells {
                    break;
                }
                if !list.contains(opt) {
                    list.push(opt.clone());
                }
            }
            choices.spells = Some(list);
        }
    }
}

#[test]
fn reference_characters_match_every_derived_value_from_1_to_5() {
    let fixtures = load_fixtures();
    assert!(
        fixtures.len() >= 8,
        "expected at least 8 reference fixtures"
    );

    for (file, fixture) in fixtures {
        assert_eq!(fixture.levels.len(), 5, "{file} must cover levels 1..=5");
        let p = progression(&fixture.class);
        let mut character = level_one_character(
            &fixture.name,
            &fixture.species,
            &fixture.class,
            fixture.scores,
            fixture.starting_feats.clone(),
        );
        let mut current_equipment = fixture.equipment.clone();

        for spec in &fixture.levels {
            let label = format!("{file} lv{}", spec.level);

            if spec.level > 1 {
                let mut choices = spec
                    .choices
                    .clone()
                    .unwrap_or_else(|| panic!("{label} missing choices"));
                fill_spells_for_next_level(&character, &mut choices);
                let out = level_up(&character, p, &FEATS, &choices)
                    .unwrap_or_else(|e| panic!("{label} level_up failed: {e:?}"));
                character = out.character;
            }

            if let Some(updated) = &spec.equipment {
                current_equipment = updated.clone();
            }

            let items = current_equipment
                .iter()
                .map(|i| equipment_item(&i.slug, i.quantity, i.equipped))
                .collect();
            let input = stats_input(
                &character,
                fixture.size,
                HitPointRule::Average,
                items,
                fixture.currency,
            );
            let derived = compute(&input).unwrap_or_else(|e| panic!("{label} compute: {e:?}"));

            check_stats(&label, spec, &derived);
            assert_eq!(
                character.max_hp + spec.feature_hp_bonus,
                derived.hit_point_maximum.total,
                "{label} max_hp mismatch between level_up and stats::compute"
            );

            let json = serde_json::to_string(&derived).unwrap();
            let round_trip: DerivedStats = serde_json::from_str(&json).unwrap();
            assert_eq!(round_trip, derived, "{label} DerivedStats JSON round-trip");
        }
    }
}

#[test]
fn reference_fixtures_survive_json_round_trip() {
    for (file, fixture) in load_fixtures() {
        let serialized = serde_json::to_string(&fixture).unwrap();
        let parsed: CharacterFixture = serde_json::from_str(&serialized).unwrap();
        assert_eq!(parsed.name, fixture.name, "{file}");
        assert_eq!(parsed.levels.len(), 5, "{file}");
    }
}
