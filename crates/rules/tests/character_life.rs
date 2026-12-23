/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** character_life.rs
 */


use rules::creation::{AbilityScores, Character, LevelOneChoices};
use rules::life::currency::value_cp;
use rules::life::{
    CharacterState, HealthStatus, InventoryItem, LifeCommand, LifeError, Limits, apply,
};
use rules::stats::{ArmorCategory, ArmorStats, Currency};
use serde_json::json;

fn limits(max: i32) -> Limits {
    Limits {
        hit_point_maximum: max,
        hit_die: 10,
        level: 3,
        constitution_modifier: 2,
        spell_slots: vec![4, 2, 0, 0, 0, 0, 0, 0, 0],
        pact_magic: false,
    }
}

fn state(max: i32, hit_points: i32) -> CharacterState {
    CharacterState {
        hit_points,
        ..CharacterState::new(&limits(max))
    }
}

fn run(mut s: CharacterState, l: &Limits, commands: &[LifeCommand]) -> CharacterState {
    for c in commands {
        s = apply(&s, l, c)
            .unwrap_or_else(|e| panic!("{c:?}: {e}"))
            .state;
    }
    s
}

#[test]
fn temporary_hit_points_are_lost_first() {
    let s = CharacterState {
        temporary_hit_points: 5,
        ..state(20, 20)
    };
    let out = apply(&s, &limits(20), &LifeCommand::TakeDamage { amount: 7 }).unwrap();

    assert_eq!(
        (out.state.temporary_hit_points, out.state.hit_points),
        (0, 18)
    );
    assert_eq!(
        out.summary,
        "Took 7 damage (5 absorbed by temporary hit points): 20 → 18 HP"
    );
}

#[test]
fn temporary_hit_points_do_not_stack() {
    let l = limits(20);
    let s = CharacterState {
        temporary_hit_points: 10,
        ..state(20, 20)
    };
    let gain = |s: &CharacterState, amount| {
        apply(s, &l, &LifeCommand::GainTemporaryHitPoints { amount })
            .unwrap()
            .state
    };

    assert_eq!(gain(&s, 12).temporary_hit_points, 12);
    assert_eq!(gain(&s, 8).temporary_hit_points, 10);
    let kept = apply(&s, &l, &LifeCommand::SetTemporaryHitPoints { amount: 8 }).unwrap();
    assert_eq!(kept.state.temporary_hit_points, 8);
}

#[test]
fn healing_cannot_exceed_the_maximum() {
    let out = apply(
        &state(20, 14),
        &limits(20),
        &LifeCommand::Heal { amount: 8 },
    )
    .unwrap();

    assert_eq!(out.state.hit_points, 20);
    assert_eq!(out.summary, "Healed 6 of 8 hit points: 14 → 20 HP");
}

#[test]
fn massive_damage_kills() {
    let l = limits(12);
    let dead = apply(&state(12, 6), &l, &LifeCommand::TakeDamage { amount: 18 })
        .unwrap()
        .state;
    let down = apply(&state(12, 6), &l, &LifeCommand::TakeDamage { amount: 17 })
        .unwrap()
        .state;

    assert!(dead.dead);
    assert_eq!(dead.status(&l), HealthStatus::Dead);
    assert_eq!((down.dead, down.hit_points), (false, 0));
    assert_eq!(down.status(&l), HealthStatus::Unconscious);
}

#[test]
fn damage_at_zero_hit_points() {
    let l = limits(12);
    let out = apply(&state(12, 0), &l, &LifeCommand::TakeDamage { amount: 4 }).unwrap();
    assert!(out.summary.contains("Death Saving Throw failure"));
    assert!(!out.state.dead);

    let killed = apply(&state(12, 0), &l, &LifeCommand::TakeDamage { amount: 12 }).unwrap();
    assert!(killed.state.dead);
}

#[test]
fn temporary_hit_points_do_not_wake_up_but_healing_does() {
    let l = limits(20);
    let temp = run(
        state(20, 0),
        &l,
        &[LifeCommand::GainTemporaryHitPoints { amount: 5 }],
    );
    assert_eq!(temp.status(&l), HealthStatus::Unconscious);

    let healed = run(temp, &l, &[LifeCommand::Heal { amount: 1 }]);
    assert_eq!(healed.status(&l), HealthStatus::Bloodied);
}

#[test]
fn health_status() {
    let l = limits(20);

    assert_eq!(state(20, 20).status(&l), HealthStatus::Unharmed);
    assert_eq!(state(20, 11).status(&l), HealthStatus::Wounded);
    assert_eq!(state(20, 10).status(&l), HealthStatus::Bloodied);
}

#[test]
fn the_dead_need_reviving() {
    let l = limits(12);
    let dead = CharacterState {
        dead: true,
        ..state(12, 0)
    };

    assert_eq!(
        apply(&dead, &l, &LifeCommand::Heal { amount: 5 }).unwrap_err(),
        LifeError::CharacterIsDead
    );
    assert_eq!(
        apply(&dead, &l, &LifeCommand::LongRest).unwrap_err(),
        LifeError::CharacterIsDead
    );
    let revived = apply(&dead, &l, &LifeCommand::Revive { hit_points: 1 })
        .unwrap()
        .state;
    assert_eq!((revived.dead, revived.hit_points), (false, 1));
    assert_eq!(
        apply(&revived, &l, &LifeCommand::Revive { hit_points: 1 }).unwrap_err(),
        LifeError::NotDead
    );
}

#[test]
fn short_rest_spends_hit_point_dice() {
    let l = limits(30);
    let rested = apply(
        &state(30, 10),
        &l,
        &LifeCommand::ShortRest {
            hit_die_rolls: vec![3, 7],
        },
    )
    .unwrap();

    assert_eq!(rested.state.hit_points, 24);
    assert_eq!(rested.state.hit_dice_spent, 2);
    assert_eq!(rested.state.hit_dice_available(&l), 1);
    assert_eq!(
        apply(
            &rested.state,
            &l,
            &LifeCommand::ShortRest {
                hit_die_rolls: vec![5, 5]
            }
        )
        .unwrap_err(),
        LifeError::NotEnoughHitDice {
            available: 1,
            requested: 2
        }
    );
    assert_eq!(
        apply(
            &state(30, 10),
            &l,
            &LifeCommand::ShortRest {
                hit_die_rolls: vec![11]
            }
        )
        .unwrap_err(),
        LifeError::HitDieRollOutOfRange { roll: 11, die: 10 }
    );
    let weak = Limits {
        constitution_modifier: -3,
        ..limits(30)
    };
    let out = apply(
        &state(30, 10),
        &weak,
        &LifeCommand::ShortRest {
            hit_die_rolls: vec![1],
        },
    )
    .unwrap();
    assert_eq!(out.state.hit_points, 11);
}

#[test]
fn long_rest_restores_everything() {
    let l = limits(30);
    let tired = CharacterState {
        temporary_hit_points: 4,
        hit_dice_spent: 3,
        spell_slots_expended: vec![3, 1, 0, 0, 0, 0, 0, 0, 0],
        ..state(30, 7)
    };
    let rested = apply(&tired, &l, &LifeCommand::LongRest).unwrap().state;

    assert_eq!(rested.hit_points, 30);
    assert_eq!(rested.temporary_hit_points, 0);
    assert_eq!(rested.hit_dice_spent, 0);
    assert_eq!(rested.spell_slots_available(&l)[..2], [4, 2]);
    assert_eq!(
        apply(&state(30, 0), &l, &LifeCommand::LongRest).unwrap_err(),
        LifeError::LongRestAtZeroHitPoints
    );
}

#[test]
fn spell_slots_are_expended_and_recovered() {
    let l = limits(30); 
    let expend = |level| LifeCommand::ExpendSpellSlot { level };
    let s = run(state(30, 30), &l, &[expend(2), expend(2)]);

    assert_eq!(
        apply(&s, &l, &expend(2)).unwrap_err(),
        LifeError::NoSpellSlotLeft(2)
    );
    assert_eq!(
        apply(&s, &l, &expend(3)).unwrap_err(),
        LifeError::NoSpellSlotLeft(3)
    );
    assert_eq!(
        apply(&s, &l, &expend(10)).unwrap_err(),
        LifeError::SpellLevelOutOfRange(10)
    );
    let back = apply(&s, &l, &LifeCommand::RecoverSpellSlot { level: 2 })
        .unwrap()
        .state;
    assert_eq!(back.spell_slots_available(&l)[1], 1);
    assert_eq!(
        apply(
            &state(30, 30),
            &l,
            &LifeCommand::RecoverSpellSlot { level: 1 }
        )
        .unwrap_err(),
        LifeError::NoSpellSlotExpended(1)
    );
}

#[test]
fn pact_magic_slots_come_back_on_a_short_rest() {
    let wizard = limits(30);
    let warlock = Limits {
        pact_magic: true,
        ..limits(30)
    };
    let spent = run(
        state(30, 30),
        &wizard,
        &[LifeCommand::ExpendSpellSlot { level: 1 }],
    );
    let rest = LifeCommand::ShortRest {
        hit_die_rolls: vec![],
    };

    assert_eq!(
        apply(&spent, &warlock, &rest)
            .unwrap()
            .state
            .spell_slots_expended[0],
        0
    );
    assert_eq!(
        apply(&spent, &wizard, &rest)
            .unwrap()
            .state
            .spell_slots_expended[0],
        1
    );
}

fn rope(quantity: u32) -> InventoryItem {
    InventoryItem {
        item_id: Some("rope".into()),
        name: "Rope".into(),
        quantity,
        weight_lb: 5.0,
        equipped: false,
        armor: None,
    }
}

#[test]
fn inventory() {
    let l = limits(30);
    let letter = InventoryItem {
        item_id: None,
        name: "Letter from the duke".into(),
        ..rope(1)
    };
    let s = run(
        state(30, 30),
        &l,
        &[
            LifeCommand::AddItem { item: rope(1) },
            LifeCommand::AddItem { item: rope(2) },
            LifeCommand::AddItem { item: letter },
        ],
    );

    assert_eq!(s.inventory.len(), 2);
    assert_eq!(s.inventory[0].quantity, 3);
    let s2 = run(
        s.clone(),
        &l,
        &[LifeCommand::RemoveItem {
            index: 0,
            quantity: 1,
        }],
    );
    assert_eq!(s2.inventory[0].quantity, 2);
    assert_eq!(
        apply(
            &s2,
            &l,
            &LifeCommand::RemoveItem {
                index: 0,
                quantity: 5
            }
        )
        .unwrap_err(),
        LifeError::NotEnoughItems {
            available: 2,
            requested: 5
        }
    );
    let s3 = run(
        s2,
        &l,
        &[LifeCommand::RemoveItem {
            index: 0,
            quantity: 2,
        }],
    );
    assert_eq!(s3.inventory[0].name, "Letter from the duke");
    assert_eq!(
        apply(
            &s3,
            &l,
            &LifeCommand::SetEquipped {
                index: 7,
                equipped: true
            }
        )
        .unwrap_err(),
        LifeError::UnknownItem(7)
    );
    assert_eq!(
        apply(&s3, &l, &LifeCommand::AddItem { item: rope(0) }).unwrap_err(),
        LifeError::InvalidItem
    );
}

#[test]
fn equipped_armor_feeds_the_derived_stats() {
    let l = limits(30);
    let mail = InventoryItem {
        item_id: Some("chain-mail".into()),
        name: "Chain Mail".into(),
        quantity: 1,
        weight_lb: 55.0,
        equipped: false,
        armor: Some(ArmorStats {
            category: ArmorCategory::Heavy,
            base_ac: 16,
            adds_dex: false,
            dex_cap: None,
            strength_required: Some(13),
            stealth_disadvantage: true,
        }),
    };
    let s = run(
        state(30, 30),
        &l,
        &[
            LifeCommand::AddItem { item: mail },
            LifeCommand::SetEquipped {
                index: 0,
                equipped: true,
            },
        ],
    );
    let equipment = s.equipment();

    assert!(equipment[0].equipped);
    assert_eq!(equipment[0].armor.as_ref().unwrap().base_ac, 16);
}

#[test]
fn money() {
    let l = limits(30);
    let coins = |gp, sp| Currency {
        gp,
        sp,
        ..Default::default()
    };
    let s = run(
        state(30, 30),
        &l,
        &[LifeCommand::GainCurrency {
            coins: coins(10, 5),
        }],
    );

    assert_eq!(value_cp(&s.currency), 1050);
    assert_eq!(
        apply(&s, &l, &LifeCommand::SpendCurrency { coins: coins(0, 6) }).unwrap_err(),
        LifeError::NotEnoughCoins
    );
    let paid = apply(&s, &l, &LifeCommand::Pay { price: coins(0, 6) })
        .unwrap()
        .state;
    assert_eq!(value_cp(&paid.currency), 990);
    assert_eq!(
        apply(
            &s,
            &l,
            &LifeCommand::Pay {
                price: coins(11, 0)
            }
        )
        .unwrap_err(),
        LifeError::NotEnoughMoney {
            available_cp: 1050,
            price_cp: 1100
        }
    );
}

#[test]
fn notes() {
    let l = limits(30);
    let s = run(
        state(30, 30),
        &l,
        &[
            LifeCommand::AddNote {
                title: "Quest".into(),
                body: "Find the crypt".into(),
            },
            LifeCommand::EditNote {
                index: 0,
                title: "Main quest".into(),
                body: "Crypt found".into(),
            },
        ],
    );

    assert_eq!(s.notes[0].title, "Main quest");
    assert_eq!(
        apply(
            &s,
            &l,
            &LifeCommand::AddNote {
                title: "  ".into(),
                body: String::new()
            }
        )
        .unwrap_err(),
        LifeError::InvalidNote(100)
    );
    assert_eq!(
        apply(&s, &l, &LifeCommand::RemoveNote { index: 3 }).unwrap_err(),
        LifeError::UnknownNote(3)
    );
    assert!(
        run(s, &l, &[LifeCommand::RemoveNote { index: 0 }])
            .notes
            .is_empty()
    );
}

#[test]
fn apply_never_modifies_the_given_state() {
    let before = state(20, 20);
    let out = apply(&before, &limits(20), &LifeCommand::TakeDamage { amount: 5 }).unwrap();

    assert_eq!(before.hit_points, 20);
    assert_eq!(out.state.hit_points, 15);
}

#[test]
fn commands_read_from_json() {
    let commands: Vec<LifeCommand> = serde_json::from_value(json!([
        { "kind": "take_damage", "amount": 7 },
        { "kind": "short_rest", "hit_die_rolls": [4] },
        { "kind": "pay", "price": { "gp": 2 } },
        { "kind": "add_note", "title": "Loot" }
    ]))
    .unwrap();

    assert_eq!(commands.len(), 4);
    assert!(
        serde_json::from_value::<LifeCommand>(json!({ "kind": "take_damage", "amout": 7 }))
            .is_err()
    );
}

#[test]
fn limits_follow_the_character_and_clamp_the_state() {
    let character = Character {
        name: "Brienne".into(),
        species_id: "human".into(),
        class_id: "fighter".into(),
        background_id: "soldier".into(),
        level: 2,
        ability_scores: AbilityScores {
            strength: 16,
            dexterity: 12,
            constitution: 15,
            intelligence: 10,
            wisdom: 13,
            charisma: 8,
        },
        saving_throws: vec![],
        skills: vec![],
        max_hp: 20,
        speed: 30,
        proficiency_bonus: 2,
        equipment: vec![],
        gold: 0,
        cantrips: vec![],
        spells: vec![],
        subclass_id: None,
        feats: vec![],
        hit_point_gains: vec![6],
        choices: LevelOneChoices::default(),
    };
    let l = Limits::for_character(&character, 10, &[], false);

    assert_eq!(
        (l.hit_point_maximum, l.level, l.constitution_modifier),
        (20, 2, 2)
    );
    assert_eq!(l.spell_slots, [0; 9]);
    // A lower maximum (e.g. after an effect) brings the state back within it.
    let mut s = CharacterState {
        hit_dice_spent: 5,
        ..CharacterState::new(&l)
    };
    s.clamp(&Limits {
        hit_point_maximum: 12,
        ..l.clone()
    });
    assert_eq!((s.hit_points, s.hit_dice_spent), (12, 2));
}
