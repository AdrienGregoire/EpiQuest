/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** level_up.rs
 */

//! Level up from 1 to 5 with the real SRD 5.2 data.

use rules::Ability::{self, Cha, Con, Dex, Int, Str, Wis};
use rules::creation::{AbilityScores, Character, modifier};
use rules::levelup::{
    AbilityImprovement, ClassProgression, FeatDef, HitPointGain, LevelUpChoices, LevelUpError,
    LevelUpRequirements, level_up, requirements, srd,
};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::LazyLock;

const CLASSES: [&str; 12] = [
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

fn load(file: &str) -> Vec<Value> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/srd/srd-2024")
        .join(file);

    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

static FEATS: LazyLock<Vec<FeatDef>> = LazyLock::new(|| srd::feats(&load("feats.json")));
static PROGRESSIONS: LazyLock<Vec<ClassProgression>> = LazyLock::new(|| {
    let (subclasses, spells) = (load("subclasses.json"), load("spells.json"));

    load("classes.json")
        .iter()
        .map(|c| srd::progression(c, &subclasses, &spells).unwrap())
        .collect()
});

fn progression(class: &str) -> &'static ClassProgression {
    PROGRESSIONS.iter().find(|p| p.class_id == class).unwrap()
}

fn scores(
    [
        strength,
        dexterity,
        constitution,
        intelligence,
        wisdom,
        charisma,
    ]: [u8; 6],
) -> AbilityScores {
    AbilityScores {
        strength,
        dexterity,
        constitution,
        intelligence,
        wisdom,
        charisma,
    }
}

/// The first `count` entries of the class list at `level` (0 = cantrips).
fn pick(p: &ClassProgression, level: u8, count: usize) -> Vec<String> {
    p.spells
        .iter()
        .filter(|s| s.level == level)
        .take(count)
        .map(|s| s.id.clone())
        .collect()
}

/// A level 1 character, as produced by the creation step.
fn level_one(class: &str, values: [u8; 6]) -> Character {
    let p = progression(class);
    let l1 = p.level(1).unwrap();
    let ability_scores = scores(values);

    Character {
        name: format!("Test {class}"),
        species_id: "human".into(),
        class_id: class.into(),
        background_id: "soldier".into(),
        level: 1,
        ability_scores,
        saving_throws: vec![],
        skills: vec![],
        max_hp: i32::from(p.hit_die) + i32::from(modifier(ability_scores.constitution)),
        speed: 30,
        proficiency_bonus: 2,
        equipment: vec![],
        gold: 0,
        cantrips: pick(p, 0, l1.cantrips),
        spells: pick(p, 1, l1.prepared_spells),
        subclass_id: None,
        feats: vec![],
        hit_point_gains: vec![],
        choices: Default::default(),
    }
}

/// Valid choices for every requirement: what a player could click through.
fn auto_choices(c: &Character, req: &LevelUpRequirements) -> LevelUpChoices {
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
                    .find(|a| c.ability_scores.get(**a) <= 18)
                    .unwrap(),
            }),
        cantrips: spells.map(|s| fill(&c.cantrips, &s.cantrip_options, s.cantrips)),
        spells: spells.map(|s| fill(&c.spells, &s.spell_options, s.prepared_spells)),
    }
}

fn up(c: &Character, choices: &LevelUpChoices) -> Result<Character, Vec<LevelUpError>> {
    level_up(c, progression(&c.class_id), &FEATS, choices).map(|o| o.character)
}

fn auto_up(c: &Character) -> Character {
    let req = requirements(c, progression(&c.class_id), &FEATS).unwrap();

    up(c, &auto_choices(c, &req)).unwrap_or_else(|e| panic!("{} {}: {e:?}", c.class_id, c.level))
}

#[test]
fn every_srd_class_levels_up_from_1_to_5() {
    for class in CLASSES {
        let p = progression(class);
        let mut c = level_one(class, [15, 14, 13, 12, 10, 8]);

        for _ in 2..=5 {
            c = auto_up(&c);
        }
        let l5 = p.level(5).unwrap();
        let average = i32::from(p.hit_die) / 2 + 1;

        assert_eq!(c.level, 5, "{class}");
        assert_eq!(c.proficiency_bonus, 3, "{class}");
        assert!(c.subclass_id.is_some(), "{class} has no subclass");
        assert_eq!(c.feats, ["ability-score-improvement"], "{class}");
        // STR 15 -> 17 at level 4; CON 13 (+1) unchanged
        assert_eq!(c.ability_scores.strength, 17, "{class}");
        assert_eq!(
            c.max_hp,
            i32::from(p.hit_die) + 1 + 4 * (average + 1),
            "{class}"
        );
        assert_eq!(c.hit_point_gains.len(), 4, "{class}");
        assert_eq!(c.cantrips.len(), l5.cantrips, "{class}");
        assert_eq!(c.spells.len(), l5.prepared_spells, "{class}");
        assert!(
            up(&c, &LevelUpChoices::default())
                == Err(vec![LevelUpError::MaxLevel { level: 5, max: 5 }]),
            "{class} goes past level 5"
        );
    }
}

#[test]
fn fighter_gains_the_srd_features_of_each_level() {
    let p = progression("fighter");
    let c1 = level_one("fighter", [16, 12, 15, 10, 13, 8]);
    let gained = |c: &Character, choices: LevelUpChoices| level_up(c, p, &FEATS, &choices).unwrap();

    let l2 = gained(&c1, LevelUpChoices::default());
    assert_eq!(l2.features, ["Action Surge", "Tactical Mind"]);
    let l3 = gained(
        &l2.character,
        LevelUpChoices {
            subclass: Some("champion".into()),
            ..Default::default()
        },
    );
    assert_eq!(
        l3.features,
        [
            "Fighter Subclass",
            "Improved Critical",
            "Remarkable Athlete"
        ]
    );
    assert_eq!(l3.character.subclass_id.as_deref(), Some("champion"));
    let l4 = gained(
        &l3.character,
        LevelUpChoices {
            ability_improvement: Some(AbilityImprovement::PlusTwo { ability: Str }),
            ..Default::default()
        },
    );
    assert_eq!(l4.features, ["Ability Score Improvement"]);
    let l5 = gained(&l4.character, LevelUpChoices::default());
    assert_eq!(l5.features, ["Extra Attack", "Tactical Shift"]);
    assert_eq!(l5.character.proficiency_bonus, 3);
}

/// Fighter, CON 15 (+2): 12, +8, +8, then CON 16 at level 4 (+3):
/// 6 + 3 for level 4 and +1 for each of the 3 previous levels.
#[test]
fn constitution_increase_raises_previous_levels() {
    let mut c = level_one("fighter", [16, 12, 15, 10, 13, 8]);
    assert_eq!(c.max_hp, 12);

    c = up(&c, &LevelUpChoices::default()).unwrap();
    c = up(
        &c,
        &LevelUpChoices {
            subclass: Some("champion".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(c.max_hp, 28);
    let out = level_up(
        &c,
        progression("fighter"),
        &FEATS,
        &LevelUpChoices {
            ability_improvement: Some(AbilityImprovement::PlusOneEach {
                first: Con,
                second: Dex,
            }),
            ..Default::default()
        },
    )
    .unwrap();

    assert_eq!(out.hit_points_gained, 12);
    assert_eq!(out.character.max_hp, 40);
    assert_eq!(out.character.ability_scores.constitution, 16);
    assert_eq!(out.character.hit_point_gains, [6, 6, 6]);
}

#[test]
fn rolled_hit_points() {
    let c = level_one("wizard", [8, 14, 6, 16, 12, 10]);
    let rolled = |roll| {
        level_up(
            &c,
            progression("wizard"),
            &FEATS,
            &LevelUpChoices {
                hit_points: HitPointGain::Rolled { roll },
                spells: Some(pick(progression("wizard"), 1, 5)),
                ..Default::default()
            },
        )
    };

    // CON 6 (-2): a roll of 1 still gives 1 hit point
    assert_eq!(rolled(1).unwrap().hit_points_gained, 1);
    assert_eq!(rolled(6).unwrap().hit_points_gained, 4);
    assert_eq!(
        rolled(7).unwrap_err(),
        [LevelUpError::RollOutOfRange { roll: 7, die: 6 }]
    );
}

#[test]
fn subclass_rules() {
    let c2 = up(
        &level_one("rogue", [10, 16, 12, 14, 10, 8]),
        &LevelUpChoices::default(),
    )
    .unwrap();
    let c1 = level_one("rogue", [10, 16, 12, 14, 10, 8]);
    let with = |id: &str| LevelUpChoices {
        subclass: Some(id.into()),
        ..Default::default()
    };

    assert_eq!(
        up(&c2, &LevelUpChoices::default()).unwrap_err(),
        [LevelUpError::SubclassRequired(3)]
    );
    assert_eq!(
        up(&c1, &with("thief")).unwrap_err(),
        [LevelUpError::SubclassNotAllowed]
    );
    assert_eq!(
        up(&c2, &with("champion")).unwrap_err(),
        [LevelUpError::UnknownSubclass("champion".into())]
    );
    assert_eq!(
        up(&c2, &with("thief")).unwrap().subclass_id.as_deref(),
        Some("thief")
    );
}

/// The bard has no "Bard Subclass" feature in the Open5e data: level 3 anyway.
#[test]
fn bard_subclass_at_level_3() {
    assert_eq!(progression("bard").subclass_level, 3);
    assert_eq!(progression("bard").subclasses[0].id, "college-of-lore");
}

fn level_three(class: &str, values: [u8; 6]) -> Character {
    let mut c = level_one(class, values);
    for _ in 2..=3 {
        c = auto_up(&c);
    }
    c
}

#[test]
fn ability_score_improvement_rules() {
    let c3 = level_three("fighter", [19, 12, 14, 10, 13, 8]);
    let asi = |choice| LevelUpChoices {
        ability_improvement: Some(choice),
        ..Default::default()
    };

    assert_eq!(
        up(&c3, &LevelUpChoices::default()).unwrap_err(),
        [LevelUpError::AbilityImprovementRequired]
    );
    assert_eq!(
        up(&c3, &asi(AbilityImprovement::PlusTwo { ability: Str })).unwrap_err(),
        [LevelUpError::ScoreTooHigh {
            ability: Str,
            score: 21
        }]
    );
    assert_eq!(
        up(
            &c3,
            &asi(AbilityImprovement::PlusOneEach {
                first: Wis,
                second: Wis
            })
        )
        .unwrap_err(),
        [LevelUpError::SameAbility]
    );
    let c4 = up(
        &c3,
        &asi(AbilityImprovement::PlusOneEach {
            first: Str,
            second: Cha,
        }),
    )
    .unwrap();
    assert_eq!(
        (c4.ability_scores.strength, c4.ability_scores.charisma),
        (20, 9)
    );
    // No improvement at level 5
    assert_eq!(
        up(&c4, &asi(AbilityImprovement::PlusTwo { ability: Wis })).unwrap_err(),
        [LevelUpError::AbilityImprovementNotAllowed]
    );
}

#[test]
fn feats_instead_of_the_increase() {
    let fighter = level_three("fighter", [15, 12, 14, 10, 13, 8]);
    let wizard = level_three("wizard", [8, 12, 14, 16, 12, 10]);
    let options = |c: &Character| {
        requirements(c, progression(&c.class_id), &FEATS)
            .unwrap()
            .feat_options
    };
    let feat = |id: &str, ability: Option<Ability>| LevelUpChoices {
        ability_improvement: Some(AbilityImprovement::Feat {
            feat: id.into(),
            ability,
        }),
        ..Default::default()
    };

    // Grappler needs STR or DEX 13+; Fighting Style feats need the feature.
    assert!(options(&fighter).contains(&"grappler".to_string()));
    assert!(options(&fighter).contains(&"archery".to_string()));
    assert!(!options(&wizard).contains(&"grappler".to_string()));
    assert!(!options(&wizard).contains(&"archery".to_string()));
    assert!(!options(&wizard).iter().any(|f| f.starts_with("boon-")));

    assert!(matches!(
        up(&fighter, &feat("grappler", None)).unwrap_err()[0],
        LevelUpError::FeatAbilityRequired { .. }
    ));
    assert!(matches!(
        up(&fighter, &feat("grappler", Some(Con))).unwrap_err()[0],
        LevelUpError::FeatAbilityNotAllowed { .. }
    ));
    let grappler = up(&fighter, &feat("grappler", Some(Str))).unwrap();
    assert_eq!(grappler.ability_scores.strength, 16);
    assert_eq!(grappler.feats, ["grappler"]);
    assert_eq!(
        up(&fighter, &feat("lucky", None)).unwrap_err(),
        [LevelUpError::UnknownFeat("lucky".into())]
    );
    let mut alert = fighter.clone();
    alert.feats.push("alert".into());
    assert_eq!(
        up(&alert, &feat("alert", None)).unwrap_err(),
        [LevelUpError::FeatAlreadyTaken("alert".into())]
    );
}

#[test]
fn wizard_spells_follow_the_class_table() {
    let p = progression("wizard");
    let c4 = {
        let mut c = level_three("wizard", [8, 14, 14, 16, 12, 10]);
        c = auto_up(&c);
        c
    };
    let req = requirements(&c4, p, &FEATS).unwrap();
    let spells = req.spells.as_ref().unwrap();

    // Level 5: 4 cantrips, 9 prepared spells up to level 3 slots
    assert_eq!(
        (
            spells.cantrips,
            spells.prepared_spells,
            spells.max_spell_level
        ),
        (4, 9, 3)
    );
    assert!(spells.lists_required);
    let mut too_high = auto_choices(&c4, &req);
    let level_4 = pick(p, 4, 1)[0].clone();
    too_high.spells.as_mut().unwrap()[0] = level_4.clone();
    assert_eq!(
        up(&c4, &too_high).unwrap_err(),
        [LevelUpError::SpellLevelTooHigh {
            name: level_4,
            level: 4,
            max: 3
        }]
    );
    let none = LevelUpChoices::default();
    assert_eq!(
        up(&c4, &none).unwrap_err(),
        [LevelUpError::SpellsRequired("spells")]
    );
}

#[test]
fn only_one_cantrip_replaced_per_level() {
    let p = progression("wizard");
    let c3 = level_three("wizard", [8, 14, 14, 16, 12, 10]);
    let req = requirements(&c3, p, &FEATS).unwrap();
    let mut choices = auto_choices(&c3, &req);
    let fresh: Vec<String> = pick(p, 0, 15)
        .into_iter()
        .filter(|c| !c3.cantrips.contains(c))
        .take(4)
        .collect();

    // 3 -> 4 cantrips: keep 2, replace 1, add 1 is fine; replacing 2 is not.
    choices.ability_improvement = Some(AbilityImprovement::PlusTwo { ability: Int });
    choices.cantrips = Some(vec![
        c3.cantrips[0].clone(),
        fresh[0].clone(),
        fresh[1].clone(),
        fresh[2].clone(),
    ]);
    assert_eq!(
        up(&c3, &choices).unwrap_err(),
        [LevelUpError::TooManyCantripsReplaced(2)]
    );
    choices.cantrips = Some(vec![
        c3.cantrips[0].clone(),
        c3.cantrips[1].clone(),
        fresh[0].clone(),
        fresh[1].clone(),
    ]);
    assert_eq!(up(&c3, &choices).unwrap().cantrips.len(), 4);
}

#[test]
fn spell_lists_are_checked() {
    let c = level_one("cleric", [10, 12, 14, 10, 16, 12]);
    let p = progression("cleric");
    let mut spells = pick(p, 1, 5);
    let with = |cantrips: Vec<String>, spells: Vec<String>| LevelUpChoices {
        cantrips: Some(cantrips),
        spells: Some(spells),
        ..Default::default()
    };

    spells[0] = "fireball".into();
    spells[1] = spells[2].clone();
    let errors = up(&c, &with(c.cantrips.clone(), spells)).unwrap_err();
    assert!(errors.contains(&LevelUpError::SpellNotAllowed {
        kind: "spells",
        name: "fireball".into()
    }));
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, LevelUpError::DuplicateSpell { .. }))
    );

    let fighter = level_one("fighter", [16, 12, 15, 10, 13, 8]);
    assert_eq!(
        up(&fighter, &with(vec![], vec!["bless".into()])).unwrap_err(),
        [LevelUpError::NoSpellcasting]
    );
}

#[test]
fn requirements_describe_the_next_level() {
    let wizard = up(
        &level_one("wizard", [8, 14, 14, 16, 12, 10]),
        &LevelUpChoices {
            spells: Some(pick(progression("wizard"), 1, 5)),
            ..Default::default()
        },
    )
    .unwrap();
    let req = requirements(&wizard, progression("wizard"), &FEATS).unwrap();

    assert_eq!(
        (
            req.from_level,
            req.to_level,
            req.hit_die,
            req.average_hit_points
        ),
        (2, 3, 6, 4)
    );
    assert_eq!(req.subclass_options, ["evoker"]);
    assert!(req.features.contains(&"Wizard Subclass".to_string()));
    assert!(!req.ability_score_improvement);
    // Warlock Pact Magic: level 3 slots at level 5
    let warlock = {
        let mut c = level_one("warlock", [8, 14, 14, 10, 12, 16]);
        for _ in 2..=4 {
            c = auto_up(&c);
        }
        c
    };
    let pact = requirements(&warlock, progression("warlock"), &FEATS).unwrap();
    assert_eq!(pact.spells.unwrap().max_spell_level, 3);
}

#[test]
fn wrong_class_progression_is_rejected() {
    let c = level_one("fighter", [16, 12, 15, 10, 13, 8]);

    assert!(matches!(
        level_up(
            &c,
            progression("wizard"),
            &FEATS,
            &LevelUpChoices::default()
        )
        .unwrap_err()[0],
        LevelUpError::WrongClass { .. }
    ));
}

#[test]
fn choices_read_from_json() {
    let json = r#"{
        "hit_points": { "method": "rolled", "roll": 8 },
        "subclass": "champion",
        "ability_improvement": { "kind": "feat", "feat": "grappler", "ability": "str" }
    }"#;
    let choices: LevelUpChoices = serde_json::from_str(json).unwrap();

    assert_eq!(choices.hit_points, HitPointGain::Rolled { roll: 8 });
    assert!(matches!(
        choices.ability_improvement,
        Some(AbilityImprovement::Feat { .. })
    ));
}
