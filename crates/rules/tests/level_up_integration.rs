/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** level_up_integration.rs
 */

mod common;

use common::{
    ALL_CLASSES, FEATS, assert_breakdowns_add_up, auto_choices, equipment_item,
    level_one_character, pick_spells, progression, rules_data, stats_input,
};
use rules::Ability::{self, Con, Dex, Str};
use rules::creation::{
    AbilityBonuses, AbilityMethod, AbilityScores, CreationDraft, EquipmentChoice, validate_creation,
};
use rules::levelup::{
    AbilityImprovement, HitPointGain, LevelUpChoices, LevelUpError, level_up, requirements,
};
use rules::life::{CharacterState, LifeCommand, Limits, apply};
use rules::stats::{Currency, HitPointRule, Size, compute};

fn spells_for_class(class: &str, cantrips: bool, count: usize) -> Vec<String> {
    let p = progression(class);
    let level = u8::from(!cantrips);
    pick_spells(p, level, count)
}

#[test]
fn all_twelve_srd_classes_stay_consistent_with_derived_stats_from_1_to_5() {
    for class in ALL_CLASSES {
        let p = progression(class);
        let mut character = level_one_character(
            &format!("Hero {class}"),
            "human",
            class,
            [15, 14, 13, 12, 10, 8],
            vec![],
        );

        for expected_level in 1..=5 {
            if expected_level > 1 {
                let before = character.clone();
                let req = requirements(&character, p, &FEATS).unwrap();
                let choices = auto_choices(&character, &req);
                let out = level_up(&character, p, &FEATS, &choices).unwrap();
                assert_eq!(character, before, "{class} level_up mutated input");
                character = out.character;
            }

            let input = stats_input(
                &character,
                Size::Medium,
                HitPointRule::Average,
                vec![],
                Currency::default(),
            );
            let derived = compute(&input).unwrap();

            assert_eq!(character.level, expected_level, "{class}");
            assert_eq!(
                character.hit_point_gains.len(),
                usize::from(expected_level - 1),
                "{class}"
            );
            assert_eq!(
                i32::from(character.proficiency_bonus),
                derived.proficiency_bonus,
                "{class} lv{expected_level}"
            );
            let feature_hp_bonus = if character.subclass_id.as_deref() == Some("draconic-sorcery")
                && expected_level >= 3
            {
                i32::from(expected_level)
            } else {
                0
            };
            assert_eq!(
                character.max_hp + feature_hp_bonus,
                derived.hit_point_maximum.total,
                "{class} lv{expected_level}"
            );
            assert_breakdowns_add_up(&derived);
        }

        assert_eq!(
            level_up(&character, p, &FEATS, &LevelUpChoices::default()).unwrap_err(),
            [LevelUpError::MaxLevel { level: 5, max: 5 }],
            "{class}"
        );
    }
}

#[test]
fn rolled_hit_points_and_con_increase_match_derived_stats() {
    let p = progression("fighter");
    let mut character =
        level_one_character("Kael", "human", "fighter", [16, 12, 15, 10, 13, 8], vec![]);
    let rolls = [8u8, 3, 9, 5];
    let expected_hp = [12, 22, 27, 42, 50];

    for (idx, expected) in expected_hp.iter().enumerate() {
        let level = idx + 1;
        if level > 1 {
            let roll = rolls[idx - 1];
            let choices = LevelUpChoices {
                hit_points: HitPointGain::Rolled { roll },
                subclass: (level == 3).then(|| "champion".to_string()),
                ability_improvement: (level == 4).then_some(AbilityImprovement::PlusOneEach {
                    first: Con,
                    second: Dex,
                }),
                ..Default::default()
            };
            character = level_up(&character, p, &FEATS, &choices).unwrap().character;
        }

        let input = stats_input(
            &character,
            Size::Medium,
            HitPointRule::Rolled {
                rolls: character.hit_point_gains.clone(),
            },
            vec![],
            Currency::default(),
        );
        let derived = compute(&input).unwrap();

        assert_eq!(character.max_hp, *expected, "level {level} character");
        assert_eq!(
            derived.hit_point_maximum.total, *expected,
            "level {level} derived"
        );
        assert_breakdowns_add_up(&derived);
    }
}

#[test]
fn low_constitution_minimum_one_hp_matches_derived_stats() {
    let p = progression("wizard");
    let mut character =
        level_one_character("Fraile", "human", "wizard", [8, 10, 3, 16, 12, 10], vec![]);
    assert_eq!(character.max_hp, 2);

    for _ in 2..=5 {
        let req = requirements(&character, p, &FEATS).unwrap();
        let mut choices = auto_choices(&character, &req);
        choices.hit_points = HitPointGain::Rolled { roll: 1 };
        character = level_up(&character, p, &FEATS, &choices).unwrap().character;

        let input = stats_input(
            &character,
            Size::Medium,
            HitPointRule::Rolled {
                rolls: character.hit_point_gains.clone(),
            },
            vec![],
            Currency::default(),
        );
        let derived = compute(&input).unwrap();

        assert_eq!(character.max_hp, derived.hit_point_maximum.total);
        assert_eq!(character.max_hp, 2 + i32::from(character.level - 1));
    }
}

#[test]
fn half_casters_paladin_and_ranger_progress_without_cantrips() {
    for class in ["paladin", "ranger"] {
        let p = progression(class);
        let mut character = level_one_character(
            &format!("Half {class}"),
            "human",
            class,
            [14, 14, 14, 10, 14, 14],
            vec![],
        );

        assert!(character.cantrips.is_empty(), "{class}");
        let expected_slots = [
            [2, 0, 0, 0, 0, 0, 0, 0, 0],
            [2, 0, 0, 0, 0, 0, 0, 0, 0],
            [3, 0, 0, 0, 0, 0, 0, 0, 0],
            [3, 0, 0, 0, 0, 0, 0, 0, 0],
            [4, 2, 0, 0, 0, 0, 0, 0, 0],
        ];
        let expected_prepared = [2usize, 3, 4, 5, 6];

        for level in 1..=5 {
            if level > 1 {
                let req = requirements(&character, p, &FEATS).unwrap();
                let sp = req.spells.as_ref().unwrap();
                assert_eq!(sp.cantrips, 0, "{class} lv{level}");
                assert_eq!(
                    sp.prepared_spells,
                    expected_prepared[level - 1],
                    "{class} lv{level}"
                );
                let choices = auto_choices(&character, &req);
                character = level_up(&character, p, &FEATS, &choices).unwrap().character;
            }

            let derived = compute(&stats_input(
                &character,
                Size::Medium,
                HitPointRule::Average,
                vec![],
                Currency::default(),
            ))
            .unwrap();
            let slots = derived.spellcasting.unwrap().slots;
            assert_eq!(slots, expected_slots[level - 1], "{class} lv{level}");
        }
    }
}

#[test]
fn warlock_pact_magic_clamps_and_recovers_on_short_rest_after_level_up() {
    let p = progression("warlock");
    let mut character =
        level_one_character("Vex", "human", "warlock", [8, 14, 14, 10, 12, 16], vec![]);

    let req2 = requirements(&character, p, &FEATS).unwrap();
    character = level_up(&character, p, &FEATS, &auto_choices(&character, &req2))
        .unwrap()
        .character;

    let limits_lv2 = Limits::for_character(&character, p.hit_die, &[2, 0, 0], true);
    let mut state = CharacterState::new(&limits_lv2);
    state = apply(&state, &limits_lv2, &LifeCommand::TakeDamage { amount: 6 })
        .unwrap()
        .state;
    state = apply(
        &state,
        &limits_lv2,
        &LifeCommand::ExpendSpellSlot { level: 1 },
    )
    .unwrap()
    .state;
    state = apply(
        &state,
        &limits_lv2,
        &LifeCommand::ExpendSpellSlot { level: 1 },
    )
    .unwrap()
    .state;
    assert_eq!(state.spell_slots_available(&limits_lv2)[0], 0);

    let req3 = requirements(&character, p, &FEATS).unwrap();
    character = level_up(&character, p, &FEATS, &auto_choices(&character, &req3))
        .unwrap()
        .character;

    let limits_lv3 = Limits::for_character(&character, p.hit_die, &[0, 2, 0], true);
    state.clamp(&limits_lv3);
    assert_eq!(state.spell_slots_expended[0], 0);
    assert_eq!(state.spell_slots_available(&limits_lv3)[1], 2);

    state = apply(
        &state,
        &limits_lv3,
        &LifeCommand::ExpendSpellSlot { level: 2 },
    )
    .unwrap()
    .state;
    assert_eq!(state.spell_slots_available(&limits_lv3)[1], 1);

    state = apply(
        &state,
        &limits_lv3,
        &LifeCommand::ShortRest {
            hit_die_rolls: vec![5],
        },
    )
    .unwrap()
    .state;
    assert_eq!(state.hit_points, 18);
    assert_eq!(state.spell_slots_available(&limits_lv3)[1], 2);
}

#[test]
fn full_caster_state_clamps_and_long_rest_restores_new_max_hp_and_slots() {
    let p = progression("wizard");
    let mut character =
        level_one_character("Sera", "elf", "wizard", [8, 14, 14, 16, 12, 10], vec![]);

    for _ in 2..=4 {
        let req = requirements(&character, p, &FEATS).unwrap();
        character = level_up(&character, p, &FEATS, &auto_choices(&character, &req))
            .unwrap()
            .character;
    }

    let limits_lv4 = Limits::for_character(&character, p.hit_die, &[4, 3, 0], false);
    let mut state = CharacterState::new(&limits_lv4);
    state = apply(&state, &limits_lv4, &LifeCommand::TakeDamage { amount: 15 })
        .unwrap()
        .state;
    state = apply(
        &state,
        &limits_lv4,
        &LifeCommand::ExpendSpellSlot { level: 2 },
    )
    .unwrap()
    .state;

    let req5 = requirements(&character, p, &FEATS).unwrap();
    character = level_up(&character, p, &FEATS, &auto_choices(&character, &req5))
        .unwrap()
        .character;

    let limits_lv5 = Limits::for_character(&character, p.hit_die, &[4, 3, 2], false);
    state.clamp(&limits_lv5);
    assert_eq!(state.hit_points, 11);
    assert_eq!(state.spell_slots_available(&limits_lv5)[..3], [4, 2, 2]);

    state = apply(
        &state,
        &limits_lv5,
        &LifeCommand::ExpendSpellSlot { level: 3 },
    )
    .unwrap()
    .state;
    state = apply(&state, &limits_lv5, &LifeCommand::LongRest)
        .unwrap()
        .state;

    assert_eq!(state.hit_points, 32);
    assert_eq!(state.spell_slots_available(&limits_lv5)[..3], [4, 3, 2]);
}

#[test]
fn real_srd_creation_to_level_5_pipeline() {
    let data = rules_data();
    let book = spells_for_class("wizard", false, 6);
    let draft = CreationDraft {
        name: "Talia".to_string(),
        species_id: "human".to_string(),
        class_id: "wizard".to_string(),
        background_id: "sage".to_string(),
        method: AbilityMethod::StandardArray,
        scores: AbilityScores {
            strength: 8,
            dexterity: 14,
            constitution: 13,
            intelligence: 15,
            wisdom: 12,
            charisma: 10,
        },
        bonuses: AbilityBonuses::TwoAndOne {
            plus_two: Ability::Int,
            plus_one: Ability::Con,
        },
        skills: vec!["investigation".to_string(), "medicine".to_string()],
        equipment: EquipmentChoice::Gold,
        cantrips: spells_for_class("wizard", true, 3),
        spells: book[..4].to_vec(),
        choices: rules::creation::LevelOneChoices {
            size: Some("medium".to_string()),
            species: rules::creation::SpeciesChoices {
                skillful: Some("nature".to_string()),
                versatile_feat: Some("alert".to_string()),
                ..Default::default()
            },
            spellbook: book,
            magic_initiate: vec![rules::creation::MagicInitiateChoice {
                class: "wizard".to_string(),
                ability: Ability::Int,
                cantrips: spells_for_class("wizard", true, 2),
                spell: spells_for_class("wizard", false, 1)[0].clone(),
            }],
            ..Default::default()
        },
    };

    let mut character = validate_creation(&data, &draft, None).unwrap();

    let p = progression("wizard");
    for _ in 2..=5 {
        let req = requirements(&character, p, &FEATS).unwrap();
        let choices = auto_choices(&character, &req);
        character = level_up(&character, p, &FEATS, &choices).unwrap().character;
    }

    let derived = compute(&stats_input(
        &character,
        Size::Medium,
        HitPointRule::Average,
        vec![equipment_item("quarterstaff", 1, false)],
        Currency {
            gp: character.gold,
            ..Default::default()
        },
    ))
    .unwrap();

    assert_eq!(character.level, 5);
    assert_eq!(character.ability_scores.strength, 10);
    assert_eq!(character.max_hp, derived.hit_point_maximum.total);
    assert_eq!(derived.initiative.total, 5);
    assert_eq!(derived.spellcasting.as_ref().unwrap().save_dc, 14);
    assert_eq!(
        derived.spellcasting.as_ref().unwrap().slots,
        [4, 3, 2, 0, 0, 0, 0, 0, 0]
    );
    assert!(character.feats.contains(&"alert".to_string()));
    assert_eq!(derived.saving_throw(Str), derived.modifier(Str));
    assert_breakdowns_add_up(&derived);
}
