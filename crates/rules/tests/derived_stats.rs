/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** derived_stats.rs
 */

//! Reference characters built from the real SRD 5.2 data. Every expected
//! value is computed by hand in the comments, from the SRD rules.

use rules::Ability::{Cha, Con, Dex, Int, Str, Wis};
use rules::stats::{
    AbilityScores, CharacterInput, Currency, DerivedStats, Equipment, FeatureRules, HitPointRule,
    Selection, Size, compute, srd,
};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::LazyLock;

fn load(file: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/srd/srd-2024")
        .join(file);

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

static CLASSES: LazyLock<Vec<Value>> = LazyLock::new(|| load("classes.json"));
static ITEMS: LazyLock<Vec<Value>> = LazyLock::new(|| load("items.json"));

fn find<'a>(list: &'a [Value], slug: &str) -> &'a Value {
    list.iter()
        .find(|v| v["slug"] == slug)
        .unwrap_or_else(|| panic!("{slug} not in the SRD snapshot"))
}

fn item(slug: &str, quantity: u32, equipped: bool) -> Equipment {
    srd::equipment(find(&ITEMS, slug), quantity, equipped).unwrap()
}

struct Build<'a> {
    class: &'a str,
    subclass: Option<&'a str>,
    species: Option<&'a str>,
    feats: &'a [&'a str],
    level: u8,
    scores: [u8; 6],
    hit_points: HitPointRule,
    equipment: Vec<Equipment>,
    currency: Currency,
}

impl Default for Build<'_> {
    fn default() -> Self {
        Build {
            class: "fighter",
            subclass: None,
            species: None,
            feats: &[],
            level: 1,
            scores: [10; 6],
            hit_points: HitPointRule::Average,
            equipment: vec![],
            currency: Currency::default(),
        }
    }
}

/// Assembles the engine input the way the API will: SRD rows + feature rules.
fn input(b: Build) -> CharacterInput {
    let rules = FeatureRules::srd_2024();
    let class = find(&CLASSES, b.class);
    let slots: Vec<i16> = class["levels"][usize::from(b.level) - 1]["spell_slots"]
        .as_array()
        .map(|s| s.iter().map(|v| v.as_i64().unwrap() as i16).collect())
        .unwrap_or_default();
    let hit_die = class["hit_die"].as_u64().unwrap() as u8;
    let [str, dex, con, int, wis, cha] = b.scores;

    CharacterInput {
        level: b.level,
        abilities: AbilityScores {
            str,
            dex,
            con,
            int,
            wis,
            cha,
        },
        class: srd::class_rules(b.class, hit_die, &class["data"], &slots, rules).unwrap(),
        hit_points: b.hit_points,
        size: Size::Medium,
        equipment: b.equipment,
        currency: b.currency,
        modifiers: rules.modifiers(&Selection {
            class: b.class,
            subclass: b.subclass,
            species: b.species,
            feats: b.feats,
            level: b.level,
        }),
    }
}

fn stats(b: Build) -> DerivedStats {
    compute(&input(b)).unwrap()
}

fn saves(s: &DerivedStats) -> [i32; 6] {
    [Str, Dex, Con, Int, Wis, Cha].map(|a| s.saving_throw(a))
}

fn modifiers(s: &DerivedStats) -> [i32; 6] {
    [Str, Dex, Con, Int, Wis, Cha].map(|a| s.modifier(a))
}

fn assert_breakdowns_add_up(s: &DerivedStats) {
    let sum = |b: &rules::stats::Breakdown| b.parts.iter().map(|p| p.value).sum::<i32>();

    assert_eq!(s.armor_class.total, sum(&s.armor_class));
    assert_eq!(s.hit_point_maximum.total, sum(&s.hit_point_maximum).max(1));
    assert_eq!(s.initiative.total, sum(&s.initiative));
    for a in &s.abilities {
        assert_eq!(a.saving_throw.total, sum(&a.saving_throw));
    }
}

/// Fighter 1, human, Defense fighting style. STR 16 DEX 12 CON 15 INT 10 WIS 13 CHA 8.
#[test]
fn fighter_1_in_chain_mail_with_shield() {
    let s = stats(Build {
        class: "fighter",
        species: Some("human"),
        feats: &["defense"],
        scores: [16, 12, 15, 10, 13, 8],
        equipment: vec![
            item("chain-mail", 1, true),
            item("shield", 1, true),
            item("longsword", 1, false),
        ],
        currency: Currency {
            gp: 10,
            ..Default::default()
        },
        ..Default::default()
    });

    assert_eq!(modifiers(&s), [3, 1, 2, 0, 1, -1]);
    assert_eq!(s.proficiency_bonus, 2);
    // Chain Mail 16 (no Dexterity) + Shield 2 + Defense 1
    assert_eq!(s.armor_class.total, 19);
    // d10 maximum 10 + CON 2
    assert_eq!(s.hit_point_maximum.total, 12);
    // proficient in STR and CON: +2
    assert_eq!(saves(&s), [5, 1, 4, 0, 1, -1]);
    assert_eq!(s.initiative.total, 1);
    assert!(s.spellcasting.is_none());
    assert!(s.stealth_disadvantage);
    assert_eq!(s.speed_penalty_ft, 0);
    // 55 + 6 + 3 lb + 10 coins / 50; capacity 16 × 15
    assert_eq!(s.carrying.weight_lb, 64.2);
    assert_eq!(s.carrying.capacity_lb, 240.0);
    assert_eq!(s.carrying.push_drag_lift_lb, 480.0);
    assert!(s.warnings.is_empty(), "{:?}", s.warnings);
    assert_breakdowns_add_up(&s);
}

/// Wizard 5, elf. STR 8 DEX 14 CON 14 INT 18 WIS 12 CHA 10, average hit points.
#[test]
fn wizard_5_unarmored_caster() {
    let s = stats(Build {
        class: "wizard",
        species: Some("elf"),
        level: 5,
        scores: [8, 14, 14, 18, 12, 10],
        equipment: vec![item("quarterstaff", 1, false), item("dagger", 1, false)],
        ..Default::default()
    });

    assert_eq!(modifiers(&s), [-1, 2, 2, 4, 1, 0]);
    assert_eq!(s.proficiency_bonus, 3);
    // 10 + DEX 2
    assert_eq!(s.armor_class.total, 12);
    // level 1: 6 + 2 = 8; levels 2-5: (4 + 2) × 4 = 24
    assert_eq!(s.hit_point_maximum.total, 32);
    // proficient in INT and WIS: +3
    assert_eq!(saves(&s), [-1, 2, 2, 7, 4, 0]);
    let spells = s.spellcasting.as_ref().unwrap();
    assert_eq!(spells.ability, Int);
    // 8 + 3 + 4 / 3 + 4
    assert_eq!((spells.save_dc, spells.attack_bonus), (15, 7));
    assert_eq!(spells.slots, [4, 3, 2, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.carrying.weight_lb, 5.0);
    assert_eq!(s.carrying.capacity_lb, 120.0);
    assert_breakdowns_add_up(&s);
}

/// Barbarian 3, dwarf, shield. STR 17 DEX 14 CON 16 INT 8 WIS 12 CHA 10.
#[test]
fn barbarian_3_dwarf_unarmored_defense_with_shield() {
    let s = stats(Build {
        class: "barbarian",
        species: Some("dwarf"),
        level: 3,
        scores: [17, 14, 16, 8, 12, 10],
        equipment: vec![item("shield", 1, true), item("handaxe", 2, false)],
        ..Default::default()
    });

    assert_eq!(modifiers(&s), [3, 2, 3, -1, 1, 0]);
    // Unarmored Defense 10 + DEX 2 + CON 3 (better than 10 + DEX) + Shield 2
    assert_eq!(s.armor_class.total, 17);
    assert_eq!(s.armor_class.parts[0].source, "Unarmored Defense");
    // 12 + 3 = 15; levels 2-3: (7 + 3) × 2 = 20; Dwarven Toughness 1 × 3
    assert_eq!(s.hit_point_maximum.total, 38);
    assert_eq!(saves(&s), [5, 2, 5, -1, 1, 0]);
    // shield 6 + 2 handaxes × 2
    assert_eq!(s.carrying.weight_lb, 10.0);
    assert!(s.warnings.is_empty(), "{:?}", s.warnings);
    assert_breakdowns_add_up(&s);
}

/// Monk 2: Unarmored Defense is lost with a shield (and monks have no
/// shield training). STR 10 DEX 16 CON 14 INT 10 WIS 16 CHA 8.
#[test]
fn monk_2_unarmored_defense_lost_with_a_shield() {
    let monk = |equipment| {
        stats(Build {
            class: "monk",
            level: 2,
            scores: [10, 16, 14, 10, 16, 8],
            equipment,
            ..Default::default()
        })
    };
    let bare = monk(vec![]);
    let shielded = monk(vec![item("shield", 1, true)]);

    // 10 + DEX 3 + WIS 3
    assert_eq!(bare.armor_class.total, 16);
    // Unarmored Defense not allowed: 10 + DEX 3, + Shield 2
    assert_eq!(shielded.armor_class.total, 15);
    assert!(shielded.warnings.iter().any(|w| w.contains("no training")));
    // 8 + 2 = 10; level 2: 5 + 2 = 7
    assert_eq!(bare.hit_point_maximum.total, 17);
    assert_eq!(saves(&bare), [2, 5, 2, 0, 3, -1]);
    assert!(bare.warnings.is_empty());
}

/// Cleric 1, dwarf, medium armor: Dexterity capped at +2.
/// STR 14 DEX 16 CON 14 INT 10 WIS 16 CHA 10.
#[test]
fn cleric_1_medium_armor_dexterity_cap() {
    let s = stats(Build {
        class: "cleric",
        species: Some("dwarf"),
        scores: [14, 16, 14, 10, 16, 10],
        equipment: vec![
            item("scale-mail", 1, true),
            item("shield", 1, true),
            item("mace", 1, false),
        ],
        ..Default::default()
    });

    // Scale Mail 14 + DEX min(3, 2) + Shield 2
    assert_eq!(s.armor_class.total, 18);
    // 8 + 2 + Dwarven Toughness 1
    assert_eq!(s.hit_point_maximum.total, 11);
    let spells = s.spellcasting.as_ref().unwrap();
    // WIS: 8 + 2 + 3 / 2 + 3
    assert_eq!(
        (spells.ability, spells.save_dc, spells.attack_bonus),
        (Wis, 13, 5)
    );
    assert_eq!(spells.slots[..2], [2, 0]);
    assert_eq!(saves(&s), [2, 3, 2, 0, 5, 2]);
    assert!(s.stealth_disadvantage);
    assert_breakdowns_add_up(&s);
}

/// Sorcerer 3 (Draconic Sorcery), rolled hit points 5 and 2.
/// STR 8 DEX 14 CON 14 INT 10 WIS 10 CHA 17.
#[test]
fn sorcerer_3_draconic_resilience_rolled_hit_points() {
    let s = stats(Build {
        class: "sorcerer",
        subclass: Some("draconic-sorcery"),
        level: 3,
        scores: [8, 14, 14, 10, 10, 17],
        hit_points: HitPointRule::Rolled { rolls: vec![5, 2] },
        ..Default::default()
    });

    // Draconic Resilience 10 + DEX 2 + CHA 3
    assert_eq!(s.armor_class.total, 15);
    // 6 + 2 = 8; 5 + 2 = 7; 2 + 2 = 4; Draconic Resilience 1 × 3
    assert_eq!(s.hit_point_maximum.total, 22);
    let spells = s.spellcasting.as_ref().unwrap();
    assert_eq!((spells.save_dc, spells.attack_bonus), (13, 5));
    assert_eq!(spells.slots[..2], [4, 2]);
    assert_eq!(saves(&s), [-1, 2, 4, 0, 0, 5]);
    assert_breakdowns_add_up(&s);
}

/// Warlock 5: Pact Magic slots are all of the same level (two 3rd-level slots).
#[test]
fn warlock_5_pact_magic_slots() {
    let s = stats(Build {
        class: "warlock",
        level: 5,
        scores: [8, 14, 14, 10, 12, 16],
        ..Default::default()
    });
    let spells = s.spellcasting.unwrap();

    assert_eq!(spells.slots, [0, 0, 2, 0, 0, 0, 0, 0, 0]);
    // CHA 3, proficiency 3
    assert_eq!((spells.save_dc, spells.attack_bonus), (14, 6));
}

#[test]
fn heavy_armor_without_training_or_strength() {
    let s = stats(Build {
        class: "wizard",
        scores: [8, 14, 14, 16, 12, 10],
        equipment: vec![item("chain-mail", 1, true)],
        ..Default::default()
    });

    // Chain Mail ignores Dexterity
    assert_eq!(s.armor_class.total, 16);
    assert_eq!(s.speed_penalty_ft, 10);
    assert_eq!(s.warnings.len(), 2, "{:?}", s.warnings);
}

#[test]
fn alert_adds_proficiency_to_initiative() {
    let s = stats(Build {
        feats: &["alert"],
        scores: [10, 14, 10, 10, 10, 10],
        ..Default::default()
    });

    // DEX 2 + proficiency 2
    assert_eq!(s.initiative.total, 4);
}

#[test]
fn over_capacity_is_reported() {
    let s = stats(Build {
        class: "wizard",
        scores: [8, 10, 10, 10, 10, 10],
        equipment: vec![item("plate-armor", 2, false)],
        ..Default::default()
    });

    // 2 × 65 lb > 8 × 15
    assert!(s.carrying.over_capacity);
    assert!(s.warnings.iter().any(|w| w.contains("capacity")));
}

#[test]
fn at_least_one_hit_point_per_level() {
    let s = stats(Build {
        class: "wizard",
        level: 2,
        scores: [10, 10, 3, 10, 10, 10],
        ..Default::default()
    });

    // CON 3 (-4): level 1 max(6 - 4, 1) = 2, level 2 max(4 - 4, 1) = 1
    assert_eq!(s.hit_point_maximum.total, 3);
}

#[test]
fn invalid_inputs_are_explained() {
    let mut bad = input(Build {
        class: "wizard",
        level: 3,
        hit_points: HitPointRule::Rolled { rolls: vec![7] },
        equipment: vec![
            item("chain-mail", 1, true),
            item("plate-armor", 1, true),
            item("shield", 2, true),
            item("shield", 1, true),
        ],
        ..Default::default()
    });
    bad.abilities.str = 31;
    let errors = compute(&bad).unwrap_err();
    let fields: Vec<&str> = errors.iter().map(|e| e.field.as_str()).collect();

    // 1 roll for level 3 (2 expected), 7 on a d6, STR 31, two armors, two shields
    assert_eq!(errors.len(), 5, "{errors:?}");
    assert!(fields.contains(&"abilities.str"));
    assert!(fields.contains(&"hit_points.rolls"));

    bad = input(Build::default());
    bad.level = 0;
    assert_eq!(compute(&bad).unwrap_err()[0].field, "level");
}

/// The input is what the API will receive or build: it reads from JSON.
#[test]
fn input_reads_from_json() {
    let json = r#"{
        "level": 1,
        "abilities": { "str": 16, "dex": 12, "con": 15, "int": 10, "wis": 13, "cha": 8 },
        "class": {
            "slug": "fighter", "hit_die": 10, "saving_throws": ["str", "con"],
            "armor_training": ["light", "medium", "heavy", "shield"]
        },
        "equipment": [{
            "name": "Chain Mail", "quantity": 1, "weight_lb": 55.0, "equipped": true,
            "armor": { "category": "heavy", "base_ac": 16, "adds_dex": false, "strength_required": 13 }
        }],
        "modifiers": [{ "source": "Defense", "kind": "armor_class_bonus", "value": 1, "requires_armor": true }]
    }"#;
    let input: CharacterInput = serde_json::from_str(json).unwrap();

    assert_eq!(compute(&input).unwrap().armor_class.total, 17);
}
