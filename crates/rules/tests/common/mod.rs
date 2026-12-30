/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** shared helpers for rules engine integration tests
 */

#![allow(dead_code)]

use rules::creation::load::{SrdSource, load as load_rules_data};
use rules::creation::{AbilityScores, Character, modifier};
use rules::levelup::{
    AbilityImprovement, ClassProgression, FeatDef, HitPointGain, LevelUpChoices,
    LevelUpRequirements, srd as levelup_srd,
};
use rules::stats::{
    Breakdown, CharacterInput, Currency, DerivedStats, Equipment, FeatureRules, HitPointRule,
    Selection, Size, srd as stats_srd,
};
use rules::{Ability, RulesData};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::LazyLock;

pub const ALL_CLASSES: [&str; 12] = [
    "barbarian",
    "bard",
    "cleric",
    "druid",
    "fighter",
    "monk",
    "paladin",
    "ranger",
    "rogue",
    "sorcerer",
    "warlock",
    "wizard",
];

fn load_json_vec(file: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/srd/srd-2024")
        .join(file);

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn load_json_value(file: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/srd/srd-2024")
        .join(file);

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub static CLASSES: LazyLock<Vec<Value>> = LazyLock::new(|| load_json_vec("classes.json"));
pub static ITEMS: LazyLock<Vec<Value>> = LazyLock::new(|| load_json_vec("items.json"));
pub static SPELLS: LazyLock<Vec<Value>> = LazyLock::new(|| load_json_vec("spells.json"));
pub static SUBCLASSES: LazyLock<Vec<Value>> = LazyLock::new(|| load_json_vec("subclasses.json"));
pub static FEATS: LazyLock<Vec<FeatDef>> =
    LazyLock::new(|| levelup_srd::feats(&load_json_vec("feats.json")));
pub static PROGRESSIONS: LazyLock<Vec<ClassProgression>> = LazyLock::new(|| {
    CLASSES
        .iter()
        .map(|c| levelup_srd::progression(c, &SUBCLASSES, &SPELLS).unwrap())
        .collect()
});

pub fn rules_data() -> RulesData {
    let classes = load_json_value("classes.json");
    let species = load_json_value("species.json");
    let backgrounds = load_json_value("backgrounds.json");
    let feats = load_json_value("feats.json");
    let items = load_json_value("items.json");
    let spells = load_json_value("spells.json");

    load_rules_data(
        SrdSource {
            classes: &classes,
            species: &species,
            backgrounds: &backgrounds,
            feats: &feats,
            items: &items,
            spells: &spells,
        },
        FeatureRules::srd_2024(),
    )
    .unwrap()
}

pub fn find_entry<'a>(list: &'a [Value], slug: &str) -> &'a Value {
    list.iter()
        .find(|v| v["slug"] == slug)
        .unwrap_or_else(|| panic!("{slug} not in SRD snapshot"))
}

pub fn progression(class: &str) -> &'static ClassProgression {
    PROGRESSIONS
        .iter()
        .find(|p| p.class_id == class)
        .unwrap_or_else(|| panic!("progression for {class} not found"))
}

pub fn equipment_item(slug: &str, quantity: u32, equipped: bool) -> Equipment {
    stats_srd::equipment(find_entry(&ITEMS, slug), quantity, equipped).unwrap()
}

pub fn ability_scores(values: [u8; 6]) -> AbilityScores {
    AbilityScores {
        strength: values[0],
        dexterity: values[1],
        constitution: values[2],
        intelligence: values[3],
        wisdom: values[4],
        charisma: values[5],
    }
}

pub fn stats_input(
    character: &Character,
    size: Size,
    hit_points: HitPointRule,
    equipment: Vec<Equipment>,
    currency: Currency,
) -> CharacterInput {
    let rules = FeatureRules::srd_2024();
    let class = find_entry(&CLASSES, &character.class_id);
    let slots: Vec<i16> = class["levels"][usize::from(character.level) - 1]["spell_slots"]
        .as_array()
        .map(|s| s.iter().map(|v| v.as_i64().unwrap() as i16).collect())
        .unwrap_or_default();
    let hit_die = class["hit_die"].as_u64().unwrap() as u8;
    let feat_refs: Vec<&str> = character.feats.iter().map(String::as_str).collect();

    CharacterInput {
        level: character.level,
        abilities: rules::stats::AbilityScores {
            str: character.ability_scores.strength,
            dex: character.ability_scores.dexterity,
            con: character.ability_scores.constitution,
            int: character.ability_scores.intelligence,
            wis: character.ability_scores.wisdom,
            cha: character.ability_scores.charisma,
        },
        class: stats_srd::class_rules(&character.class_id, hit_die, &class["data"], &slots, rules)
            .unwrap(),
        hit_points,
        size,
        equipment,
        currency,
        modifiers: rules.modifiers(&Selection {
            class: &character.class_id,
            subclass: character.subclass_id.as_deref(),
            species: Some(&character.species_id),
            feats: &feat_refs,
            level: character.level,
        }),
    }
}

pub fn pick_spells(p: &ClassProgression, level: u8, count: usize) -> Vec<String> {
    p.spells
        .iter()
        .filter(|s| s.level == level)
        .take(count)
        .map(|s| s.id.clone())
        .collect()
}

pub fn level_one_character(
    name: &str,
    species: &str,
    class: &str,
    scores: [u8; 6],
    feats: Vec<String>,
) -> Character {
    let p = progression(class);
    let l1 = p.level(1).unwrap();
    let scores = ability_scores(scores);

    Character {
        name: name.to_string(),
        species_id: species.to_string(),
        class_id: class.to_string(),
        background_id: "soldier".to_string(),
        level: 1,
        ability_scores: scores,
        saving_throws: find_entry(&CLASSES, class)["data"]["saving_throws"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().and_then(Ability::from_name))
                    .collect()
            })
            .unwrap_or_default(),
        skills: vec![],
        max_hp: i32::from(p.hit_die) + i32::from(modifier(scores.constitution)),
        speed: 30,
        proficiency_bonus: 2,
        equipment: vec![],
        gold: 0,
        cantrips: pick_spells(p, 0, l1.cantrips),
        spells: pick_spells(p, 1, l1.prepared_spells),
        subclass_id: None,
        feats,
        hit_point_gains: vec![],
        choices: Default::default(),
    }
}

pub fn auto_choices(character: &Character, req: &LevelUpRequirements) -> LevelUpChoices {
    let fill = |current: &[String], options: &[String], count: usize| {
        let mut list: Vec<String> = current
            .iter()
            .filter(|s| options.contains(s))
            .cloned()
            .collect();
        list.extend(options.iter().filter(|o| !current.contains(o)).cloned());
        list.truncate(count);
        list
    };
    let spells = req.spells.as_ref().filter(|s| s.lists_required);

    LevelUpChoices {
        hit_points: HitPointGain::Average,
        subclass: req.subclass_options.first().cloned(),
        ability_improvement: req
            .ability_score_improvement
            .then(|| AbilityImprovement::PlusTwo {
                ability: *Ability::ALL
                    .iter()
                    .find(|a| character.ability_scores.get(**a) <= 18)
                    .unwrap(),
            }),
        cantrips: spells.map(|s| fill(&character.cantrips, &s.cantrip_options, s.cantrips)),
        spells: spells.map(|s| fill(&character.spells, &s.spell_options, s.prepared_spells)),
    }
}

pub fn assert_breakdowns_add_up(s: &DerivedStats) {
    let sum = |b: &Breakdown| b.parts.iter().map(|p| p.value).sum::<i32>();

    assert_eq!(s.armor_class.total, sum(&s.armor_class));
    assert_eq!(s.hit_point_maximum.total, sum(&s.hit_point_maximum).max(1));
    assert_eq!(s.initiative.total, sum(&s.initiative));
    for a in &s.abilities {
        assert_eq!(a.saving_throw.total, sum(&a.saving_throw));
    }
}
