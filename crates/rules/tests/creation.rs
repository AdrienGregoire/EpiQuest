/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** creation.rs
 */

use rules::creation::MAX_NAME_LEN;
use rules::{
    Ability, AbilityBonuses, AbilityMethod, AbilityScores, BackgroundDef, ClassDef, CreationDraft,
    CreationError, EquipmentChoice, RulesData, Severity, SpeciesDef, SpellcastingDef,
    validate_creation, validate_creation_report,
};

fn scores(v: [u8; 6]) -> AbilityScores {
    AbilityScores {
        strength: v[0],
        dexterity: v[1],
        constitution: v[2],
        intelligence: v[3],
        wisdom: v[4],
        charisma: v[5],
    }
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn data() -> RulesData {
    RulesData {
        species: vec![SpeciesDef {
            id: "human".into(),
            name: "Human".into(),
            speed: 30,
            sizes: strs(&["medium"]),
            traits: Default::default(),
        }],
        classes: vec![
            ClassDef {
                id: "fighter".into(),
                name: "Fighter".into(),
                hit_die: 10,
                saving_throws: vec![Ability::Str, Ability::Con],
                skill_choices: strs(&["athletics", "perception", "survival"]),
                skill_count: 2,
                equipment_packages: vec![("a".into(), strs(&["longsword", "shield"]))],
                starting_gold: 155,
                spellcasting: None,
                ..Default::default()
            },
            ClassDef {
                id: "wizard".into(),
                name: "Wizard".into(),
                hit_die: 6,
                saving_throws: vec![Ability::Int, Ability::Wis],
                skill_choices: strs(&["arcana", "history", "investigation"]),
                skill_count: 2,
                equipment_packages: vec![("a".into(), strs(&["quarterstaff", "spellbook"]))],
                starting_gold: 55,
                spellcasting: Some(SpellcastingDef {
                    ability: Ability::Int,
                    cantrips_known: 3,
                    spells_prepared: 2,
                    cantrip_list: strs(&["fire-bolt", "light", "mage-hand", "prestidigitation"]),
                    spell_list: strs(&["magic-missile", "shield", "sleep"]),
                    grimoire_size: None,
                }),
                ..Default::default()
            },
        ],
        backgrounds: vec![
            BackgroundDef {
                id: "soldier".into(),
                name: "Soldier".into(),
                skills: strs(&["athletics", "intimidation"]),
                ability_options: vec![Ability::Str, Ability::Dex, Ability::Con],
                equipment_packages: vec![("b".into(), strs(&["spear"]))],
                starting_gold: 14,
                ..Default::default()
            },
            BackgroundDef {
                id: "sage".into(),
                name: "Sage".into(),
                skills: strs(&["arcana", "history"]),
                ability_options: vec![Ability::Int, Ability::Wis, Ability::Cha],
                magic_initiate_class: Some("wizard".into()),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn fighter_draft() -> CreationDraft {
    CreationDraft {
        name: "  Brienne  ".into(),
        species_id: "human".into(),
        class_id: "fighter".into(),
        background_id: "soldier".into(),
        method: AbilityMethod::StandardArray,
        scores: scores([15, 13, 14, 8, 12, 10]),
        bonuses: AbilityBonuses::TwoAndOne {
            plus_two: Ability::Con,
            plus_one: Ability::Str,
        },
        skills: strs(&["perception", "survival"]),
        equipment: EquipmentChoice::Package("a".into()),
        cantrips: vec![],
        spells: vec![],
        species_choices: Default::default(),
        background_equipment: Some(EquipmentChoice::Gold),
        magic_initiate: Default::default(),
    }
}

fn wizard_draft() -> CreationDraft {
    CreationDraft {
        class_id: "wizard".into(),
        skills: strs(&["arcana", "history"]),
        cantrips: strs(&["fire-bolt", "light", "mage-hand"]),
        spells: strs(&["magic-missile", "shield"]),
        ..fighter_draft()
    }
}

#[test]
fn builds_a_valid_fighter() {
    let c = validate_creation(&data(), &fighter_draft(), None).unwrap();
    assert_eq!(c.name, "Brienne");
    assert_eq!(c.level, 1);
    assert_eq!(c.ability_scores.constitution, 16);
    assert_eq!(c.ability_scores.strength, 16);
    assert_eq!(c.max_hp, 13);
    assert_eq!(c.speed, 30);
    assert_eq!(c.proficiency_bonus, 2);
    assert_eq!(c.saving_throws, vec![Ability::Str, Ability::Con]);
    assert_eq!(
        c.skills,
        strs(&["athletics", "intimidation", "perception", "survival"])
    );
    assert_eq!(c.equipment, strs(&["longsword", "shield"]));
    assert_eq!(c.gold, 14);
}

#[test]
fn gold_instead_of_equipment() {
    let mut d = fighter_draft();
    d.equipment = EquipmentChoice::Gold;
    let c = validate_creation(&data(), &d, None).unwrap();
    assert!(c.equipment.is_empty());
    assert_eq!(c.gold, 169);
}

#[test]
fn builds_a_valid_wizard_with_spells() {
    let c = validate_creation(&data(), &wizard_draft(), None).unwrap();
    assert_eq!(c.cantrips.len(), 3);
    assert_eq!(c.spells.len(), 2);
    assert_eq!(c.max_hp, 9);
}

#[test]
fn hp_never_below_one() {
    let mut d = wizard_draft();
    d.method = AbilityMethod::Rolled;
    d.scores = scores([3, 3, 3, 3, 3, 3]);
    d.bonuses = AbilityBonuses::ThreeOnes;
    let rolled = Some([3, 3, 3, 3, 3, 3]);
    let c = validate_creation(&data(), &d, rolled).unwrap();
    assert_eq!(c.max_hp, 3);
    let mut data = data();
    data.classes[1].hit_die = 1;
    let c = validate_creation(&data, &d, rolled).unwrap();
    assert_eq!(c.max_hp, 1);
}

#[test]
fn rolled_needs_server_values() {
    let mut d = fighter_draft();
    d.method = AbilityMethod::Rolled;
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::RolledValuesMissing)
    );
    assert_eq!(
        validate_creation(&data(), &d, Some([18, 18, 18, 18, 18, 18])),
        Err(CreationError::NotRolledValues)
    );
    assert!(validate_creation(&data(), &d, Some([8, 10, 12, 13, 14, 15])).is_ok());
}

#[test]
fn bonuses_are_capped_at_20() {
    let mut d = fighter_draft();
    d.method = AbilityMethod::Rolled;
    d.scores = scores([18, 18, 18, 18, 18, 18]);
    let c = validate_creation(&data(), &d, Some([18; 6])).unwrap();
    assert_eq!(c.ability_scores.constitution, 20);
    assert_eq!(c.ability_scores.strength, 19);
}

#[test]
fn three_ones_hits_the_three_background_abilities() {
    let mut d = fighter_draft();
    d.bonuses = AbilityBonuses::ThreeOnes;
    let c = validate_creation(&data(), &d, None).unwrap();
    assert_eq!(c.ability_scores.strength, 16);
    assert_eq!(c.ability_scores.dexterity, 14);
    assert_eq!(c.ability_scores.constitution, 15);
    assert_eq!(c.ability_scores.intelligence, 8);
}

#[test]
fn rejects_bad_bonuses() {
    let mut d = fighter_draft();
    d.bonuses = AbilityBonuses::TwoAndOne {
        plus_two: Ability::Int,
        plus_one: Ability::Str,
    };
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::BonusNotAllowed(Ability::Int))
    );
    d.bonuses = AbilityBonuses::TwoAndOne {
        plus_two: Ability::Str,
        plus_one: Ability::Str,
    };
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::BonusSameAbility)
    );
}

#[test]
fn rejects_unknown_ids_and_bad_name() {
    let mut d = fighter_draft();
    d.species_id = "dragon".into();
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::UnknownSpecies("dragon".into()))
    );
    let mut d = fighter_draft();
    d.class_id = "bard".into();
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::UnknownClass("bard".into()))
    );
    let mut d = fighter_draft();
    d.background_id = "pirate".into();
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::UnknownBackground("pirate".into()))
    );
    let mut d = fighter_draft();
    d.name = "   ".into();
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::InvalidName)
    );
    d.name = "x".repeat(MAX_NAME_LEN + 1);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::InvalidName)
    );
}

#[test]
fn skill_already_granted_by_background_is_rejected() {
    let mut d = fighter_draft();
    d.skills = strs(&["athletics", "perception"]);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::DuplicateSkill("athletics".into()))
    );
}

#[test]
fn rejects_unknown_equipment_package() {
    let mut d = fighter_draft();
    d.equipment = EquipmentChoice::Package("z".into());
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::UnknownEquipment("z".into()))
    );
}

#[test]
fn spell_rules() {
    let mut d = fighter_draft();
    d.spells = strs(&["shield"]);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::WrongSpellCount {
            kind: "spells",
            expected: 0,
            got: 1
        })
    );
    let mut d = wizard_draft();
    d.cantrips = strs(&["light"]);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::WrongSpellCount {
            kind: "cantrips",
            expected: 3,
            got: 1
        })
    );
    let mut d = wizard_draft();
    d.spells = strs(&["shield", "cure-wounds"]);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::SpellNotAllowed {
            kind: "spells",
            name: "cure-wounds".into()
        })
    );
    let mut d = wizard_draft();
    d.spells = strs(&["shield", "shield"]);
    assert_eq!(
        validate_creation(&data(), &d, None),
        Err(CreationError::DuplicateSpell {
            kind: "spells",
            name: "shield".into()
        })
    );
}

#[test]
fn background_equipment_is_pending_until_chosen() {
    // SRD 5.2, Character Creation: a background grants its own starting
    // equipment, chosen the same way as the class's (option A or B).
    let mut d = fighter_draft();
    d.background_equipment = None;
    let report = validate_creation_report(&data(), &d, None);
    assert!(report.character.is_none());
    assert!(
        report
            .pending_choices
            .iter()
            .any(|p| p.path == "background_equipment")
    );
    assert!(!report.issues.iter().any(|i| i.severity == Severity::Error));
}

#[test]
fn background_equipment_package_is_added_to_the_class_one() {
    let mut d = fighter_draft();
    d.background_equipment = Some(EquipmentChoice::Package("b".into()));
    let c = validate_creation(&data(), &d, None).unwrap();
    assert_eq!(c.equipment, strs(&["longsword", "shield", "spear"]));
}

#[test]
fn magic_initiate_grants_cantrips_and_a_spell_from_the_named_class() {
    // SRD 5.2, Magic Initiate: "two cantrips of your choice from [the]
    // class's spell list... [and] one level 1 spell... from the same list".
    let mut d = fighter_draft();
    d.background_id = "sage".into();
    d.bonuses = AbilityBonuses::TwoAndOne {
        plus_two: Ability::Int,
        plus_one: Ability::Wis,
    };
    let report = validate_creation_report(&data(), &d, None);
    assert!(
        report
            .pending_choices
            .iter()
            .any(|p| p.path == "magic_initiate.cantrips" && p.count == 2)
    );
    assert!(
        report
            .pending_choices
            .iter()
            .any(|p| p.path == "magic_initiate.spell" && p.count == 1)
    );

    d.magic_initiate.cantrips = strs(&["fire-bolt", "light"]);
    d.magic_initiate.spell = strs(&["shield"]);
    let c = validate_creation(&data(), &d, None).unwrap();
    assert!(c.cantrips.contains(&"fire-bolt".to_string()));
    assert!(c.spells.contains(&"shield".to_string()));
}

#[test]
fn draft_round_trips_through_json() {
    let json = serde_json::to_string(&wizard_draft()).unwrap();
    let back: CreationDraft = serde_json::from_str(&json).unwrap();
    assert_eq!(back, wizard_draft());
}
