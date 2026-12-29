/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** choice_validation.rs
 */

//! Level 1 choice validation on the real SRD 5.2 data: prerequisites,
//! number of skills, allowed spells, species and class choices.

use rules::creation::load::{SrdSource, load};
use rules::creation::{
    ClassChoices, LevelOneChoices, MagicInitiateChoice, SpeciesChoices, validate_creation_report,
};
use rules::stats::FeatureRules;
use rules::{
    Ability, AbilityBonuses, AbilityMethod, AbilityScores, CreationDraft, CreationError,
    EquipmentChoice, RulesData, validate_creation,
};
use serde_json::Value;
use std::sync::LazyLock;

fn read(name: &str) -> Value {
    let path = format!(
        "{}/../../data/srd/srd-2024/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

static DATA: LazyLock<RulesData> = LazyLock::new(|| {
    let (classes, species, backgrounds) = (read("classes"), read("species"), read("backgrounds"));
    let (feats, items, spells) = (read("feats"), read("items"), read("spells"));
    let source = SrdSource {
        classes: &classes,
        species: &species,
        backgrounds: &backgrounds,
        feats: &feats,
        items: &items,
        spells: &spells,
    };
    load(source, FeatureRules::srd_2024()).unwrap()
});

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn some(s: &str) -> Option<String> {
    Some(s.to_string())
}

/// The first `n` cantrips (level 0) or level 1 spells of a class list.
fn spells_of(class: &str, cantrips: bool, n: usize) -> Vec<String> {
    let sc = DATA.class(class).unwrap().spellcasting.as_ref().unwrap();
    let list = if cantrips {
        &sc.cantrip_list
    } else {
        &sc.spell_list
    };
    list.iter().take(n).cloned().collect()
}

fn draft(species: &str, class: &str, background: &str, skills: &[&str]) -> CreationDraft {
    let options = &DATA.background(background).unwrap().ability_options;

    CreationDraft {
        name: format!("{species} {class}"),
        species_id: species.into(),
        class_id: class.into(),
        background_id: background.into(),
        method: AbilityMethod::StandardArray,
        scores: AbilityScores {
            strength: 15,
            dexterity: 14,
            constitution: 13,
            intelligence: 12,
            wisdom: 10,
            charisma: 8,
        },
        bonuses: AbilityBonuses::TwoAndOne {
            plus_two: options[0],
            plus_one: options[1],
        },
        skills: strs(skills),
        equipment: EquipmentChoice::Gold,
        cantrips: vec![],
        spells: vec![],
        choices: LevelOneChoices::default(),
    }
}

fn human_fighter() -> CreationDraft {
    CreationDraft {
        choices: LevelOneChoices {
            size: some("medium"),
            species: SpeciesChoices {
                skillful: some("insight"),
                versatile_feat: some("alert"),
                ..Default::default()
            },
            class: ClassChoices {
                fighting_style: some("defense"),
                weapon_masteries: strs(&["longsword", "longbow", "dagger"]),
                ..Default::default()
            },
            ..Default::default()
        },
        ..draft("human", "fighter", "soldier", &["perception", "survival"])
    }
}

fn elf_rogue() -> CreationDraft {
    CreationDraft {
        choices: LevelOneChoices {
            species: SpeciesChoices {
                lineage: some("Wood Elf"),
                lineage_ability: Some(Ability::Wis),
                keen_senses: some("perception"),
                ..Default::default()
            },
            class: ClassChoices {
                weapon_masteries: strs(&["dagger", "shortbow"]),
                expertise: strs(&["stealth", "perception"]),
                ..Default::default()
            },
            ..Default::default()
        },
        ..draft(
            "elf",
            "rogue",
            "criminal",
            &["acrobatics", "deception", "investigation", "persuasion"],
        )
    }
}

/// Sage (Magic Initiate: Wizard) + Versatile Magic Initiate on another list.
fn human_wizard() -> CreationDraft {
    let book = spells_of("wizard", false, 6);

    CreationDraft {
        cantrips: spells_of("wizard", true, 3),
        spells: book[..4].to_vec(),
        choices: LevelOneChoices {
            size: some("small"),
            species: SpeciesChoices {
                skillful: some("nature"),
                versatile_feat: some("magic-initiate"),
                ..Default::default()
            },
            spellbook: book,
            magic_initiate: vec![
                MagicInitiateChoice {
                    class: "wizard".into(),
                    ability: Ability::Int,
                    cantrips: spells_of("wizard", true, 2),
                    spell: spells_of("wizard", false, 1)[0].clone(),
                },
                MagicInitiateChoice {
                    class: "cleric".into(),
                    ability: Ability::Wis,
                    cantrips: spells_of("cleric", true, 2),
                    spell: spells_of("cleric", false, 1)[0].clone(),
                },
            ],
            ..Default::default()
        },
        ..draft("human", "wizard", "sage", &["investigation", "medicine"])
    }
}

fn errors(draft: &CreationDraft) -> Vec<CreationError> {
    validate_creation_report(&DATA, draft, None)
        .err()
        .unwrap_or_default()
}

#[test]
fn human_fighter_choices_are_accepted() {
    let c = validate_creation(&DATA, &human_fighter(), None).unwrap();

    // Skillful adds a fourth skill to the background and class ones.
    assert_eq!(
        c.skills,
        strs(&[
            "athletics",
            "intimidation",
            "perception",
            "survival",
            "insight"
        ])
    );
    // Background feat, Versatile feat, Fighting Style feat.
    assert_eq!(c.feats, strs(&["savage-attacker", "alert", "defense"]));
    assert_eq!(c.choices.class.weapon_masteries.len(), 3);
}

#[test]
fn elf_rogue_expertise_uses_species_skills() {
    let c = validate_creation(&DATA, &elf_rogue(), None).unwrap();

    // Keen Senses grants Perception, which Expertise can then use.
    assert!(c.skills.contains(&"perception".to_string()));
    assert_eq!(c.feats, strs(&["alert"]));
}

#[test]
fn human_wizard_spellbook_and_two_magic_initiates() {
    let c = validate_creation(&DATA, &human_wizard(), None).unwrap();

    assert_eq!(c.choices.spellbook.len(), 6);
    assert_eq!(c.feats, strs(&["magic-initiate", "magic-initiate"]));
}

#[test]
fn every_species_trait_and_class_order_is_accepted() {
    let cases = [
        CreationDraft {
            choices: LevelOneChoices {
                species: SpeciesChoices {
                    draconic_ancestry: some("Gold"),
                    ..Default::default()
                },
                class: ClassChoices {
                    divine_order: some("Protector"),
                    ..Default::default()
                },
                magic_initiate: vec![MagicInitiateChoice {
                    class: "cleric".into(),
                    ability: Ability::Wis,
                    cantrips: spells_of("cleric", true, 2),
                    spell: spells_of("cleric", false, 1)[0].clone(),
                }],
                ..Default::default()
            },
            cantrips: spells_of("cleric", true, 3),
            spells: spells_of("cleric", false, 4),
            ..draft("dragonborn", "cleric", "acolyte", &["history", "medicine"])
        },
        CreationDraft {
            choices: LevelOneChoices {
                size: some("medium"),
                species: SpeciesChoices {
                    fiendish_legacy: some("Infernal"),
                    lineage_ability: Some(Ability::Cha),
                    ..Default::default()
                },
                class: ClassChoices {
                    eldritch_invocation: some("Pact of the Tome"),
                    ..Default::default()
                },
                ..Default::default()
            },
            cantrips: spells_of("warlock", true, 2),
            spells: spells_of("warlock", false, 2),
            ..draft("tiefling", "warlock", "criminal", &["arcana", "deception"])
        },
        CreationDraft {
            choices: LevelOneChoices {
                species: SpeciesChoices {
                    giant_ancestry: some("Stone Giant"),
                    ..Default::default()
                },
                class: ClassChoices {
                    weapon_masteries: strs(&["greataxe", "handaxe"]),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..draft("goliath", "barbarian", "soldier", &["nature", "survival"])
        },
        CreationDraft {
            choices: LevelOneChoices {
                species: SpeciesChoices {
                    lineage: some("Rock Gnome"),
                    lineage_ability: Some(Ability::Int),
                    ..Default::default()
                },
                class: ClassChoices {
                    primal_order: some("Warden"),
                    ..Default::default()
                },
                ..Default::default()
            },
            cantrips: spells_of("druid", true, 2),
            spells: spells_of("druid", false, 4),
            ..draft("gnome", "druid", "soldier", &["insight", "nature"])
        },
    ];

    for case in cases {
        let found = errors(&case);
        assert!(
            found.is_empty(),
            "{} {}: {found:?}",
            case.species_id,
            case.class_id
        );
    }
}

#[test]
fn every_error_is_reported_at_once() {
    let mut d = human_fighter();
    d.skills = strs(&["perception"]);
    d.choices.size = some("large");
    d.choices.species.skillful = some("perception");
    d.choices.species.versatile_feat = some("grappler");
    d.choices.class.fighting_style = some("alert");
    d.choices.class.weapon_masteries = strs(&["rope", "longsword"]);
    let found = errors(&d);

    for expected in [
        CreationError::WrongSkillCount {
            expected: 2,
            got: 1,
        },
        CreationError::InvalidOption {
            choice: "size",
            value: "large".into(),
        },
        CreationError::DuplicateSkill("perception".into()),
        CreationError::NotAnOriginFeat("grappler".into()),
        CreationError::NotAFightingStyle("alert".into()),
        CreationError::WrongChoiceCount {
            choice: "weapon masteries",
            expected: 3,
            got: 2,
        },
        CreationError::NotAWeapon("rope".into()),
    ] {
        assert!(
            found.contains(&expected),
            "missing {expected:?} in {found:?}"
        );
    }
    // The single-error API returns the first of them.
    assert_eq!(
        validate_creation(&DATA, &d, None).unwrap_err(),
        CreationError::WrongSkillCount {
            expected: 2,
            got: 1
        }
    );
}

#[test]
fn origin_feat_prerequisites() {
    let feat = |background: &str, skills: &[&str], feat: &str| {
        let mut d = human_fighter();
        d.background_id = background.into();
        d.bonuses = draft("human", "fighter", background, skills).bonuses;
        d.skills = strs(skills);
        d.choices.species.versatile_feat = some(feat);
        errors(&d)
    };

    // Savage Attacker and Alert are not repeatable: not twice.
    assert_eq!(
        feat("soldier", &["perception", "survival"], "savage-attacker"),
        [CreationError::FeatAlreadyTaken("savage-attacker".into())]
    );
    assert_eq!(
        feat("criminal", &["perception", "survival"], "alert"),
        [CreationError::FeatAlreadyTaken("alert".into())]
    );
    assert_eq!(
        feat("soldier", &["perception", "survival"], "lucky"),
        [CreationError::InvalidOption {
            choice: "versatile feat",
            value: "lucky".into()
        }]
    );
}

#[test]
fn skilled_feat_grants_three_new_proficiencies() {
    let mut d = human_fighter();
    d.choices.species.versatile_feat = some("skilled");
    d.choices.species.skilled = strs(&["arcana", "history", "thieves-tools"]);
    let c = validate_creation(&DATA, &d, None).unwrap();

    assert!(c.skills.contains(&"arcana".to_string()));
    d.choices.species.skilled = strs(&["arcana", "athletics"]);
    let found = errors(&d);
    assert!(found.contains(&CreationError::WrongChoiceCount {
        choice: "skilled",
        expected: 3,
        got: 2
    }));
    assert!(found.contains(&CreationError::DuplicateSkill("athletics".into())));
}

#[test]
fn weapon_mastery_rules() {
    let mut barbarian = draft("dwarf", "barbarian", "soldier", &["nature", "survival"]);
    barbarian.choices.class.weapon_masteries = strs(&["greataxe", "longbow"]);
    assert_eq!(
        errors(&barbarian),
        [CreationError::NotAMeleeWeapon("longbow".into())]
    );

    let mut wizard = human_wizard();
    wizard.choices.class.weapon_masteries = strs(&["dagger"]);
    assert_eq!(
        errors(&wizard),
        [CreationError::UnexpectedChoice("weapon masteries")]
    );
}

#[test]
fn expertise_needs_the_skill() {
    let mut d = elf_rogue();
    d.choices.class.expertise = strs(&["arcana"]);
    let found = errors(&d);

    assert!(found.contains(&CreationError::WrongChoiceCount {
        choice: "expertise",
        expected: 2,
        got: 1
    }));
    assert!(found.contains(&CreationError::ExpertiseWithoutProficiency("arcana".into())));
}

#[test]
fn wizard_prepares_spells_from_the_spellbook() {
    let mut d = human_wizard();
    let other = spells_of("wizard", false, 7)[6].clone();
    d.spells[0] = other.clone();
    assert_eq!(errors(&d), [CreationError::SpellNotInSpellbook(other)]);

    let mut d = human_wizard();
    d.choices.spellbook.truncate(5);
    d.choices.spellbook.push("bless".into());
    assert!(errors(&d).contains(&CreationError::SpellNotAllowed {
        kind: "spellbook",
        name: "bless".into()
    }));
}

#[test]
fn magic_initiate_rules() {
    let mut wrong_list = human_wizard();
    wrong_list.choices.magic_initiate[0].class = "druid".into();
    assert!(errors(&wrong_list).contains(&CreationError::InvalidOption {
        choice: "magic initiate class",
        value: "druid".into()
    }));

    let mut same_list = human_wizard();
    same_list.choices.magic_initiate[1].class = "wizard".into();
    assert!(errors(&same_list).contains(&CreationError::InvalidOption {
        choice: "magic initiate class",
        value: "wizard".into()
    }));

    let mut bad = human_wizard();
    bad.choices.magic_initiate[1].ability = Ability::Str;
    bad.choices.magic_initiate[1].cantrips[0] = "fire-bolt".into();
    let found = errors(&bad);
    assert!(found.contains(&CreationError::InvalidAbility {
        choice: "magic initiate ability",
        ability: Ability::Str
    }));
    assert!(found.contains(&CreationError::SpellNotAllowed {
        kind: "magic initiate cantrips",
        name: "fire-bolt".into()
    }));

    let mut missing = human_wizard();
    missing.choices.magic_initiate.pop();
    assert_eq!(
        errors(&missing),
        [CreationError::WrongChoiceCount {
            choice: "magic initiate",
            expected: 2,
            got: 1
        }]
    );
}

#[test]
fn species_choices_must_match_the_species() {
    let mut dragonborn = draft(
        "dragonborn",
        "fighter",
        "soldier",
        &["perception", "survival"],
    );
    dragonborn.choices.class = human_fighter().choices.class;
    assert_eq!(
        errors(&dragonborn),
        [CreationError::MissingChoice("draconic ancestry")]
    );

    let mut elf = elf_rogue();
    elf.choices.species.keen_senses = some("athletics");
    elf.choices.species.lineage_ability = Some(Ability::Str);
    let found = errors(&elf);
    assert!(found.contains(&CreationError::InvalidOption {
        choice: "keen senses",
        value: "athletics".into()
    }));
    assert!(found.contains(&CreationError::InvalidAbility {
        choice: "lineage ability",
        ability: Ability::Str
    }));

    let mut human = human_fighter();
    human.choices.size = None;
    human.choices.species.lineage = some("Drow");
    let found = errors(&human);
    assert!(found.contains(&CreationError::MissingChoice("size")));
    assert!(found.contains(&CreationError::UnexpectedChoice("lineage")));
}

#[test]
fn class_features_must_match_the_class() {
    let mut cleric = draft("dwarf", "cleric", "soldier", &["history", "medicine"]);
    cleric.cantrips = spells_of("cleric", true, 3);
    cleric.spells = spells_of("cleric", false, 4);
    cleric.choices.class.fighting_style = some("defense");
    let found = errors(&cleric);

    assert!(found.contains(&CreationError::MissingChoice("divine order")));
    assert!(found.contains(&CreationError::UnexpectedChoice("fighting style")));
}

#[test]
fn a_draft_without_choices_still_reads_from_json() {
    let json = serde_json::json!({
        "name": "Old draft", "species_id": "dwarf", "class_id": "fighter", "background_id": "soldier",
        "method": "standard_array",
        "scores": { "strength": 15, "dexterity": 14, "constitution": 13, "intelligence": 12, "wisdom": 10, "charisma": 8 },
        "bonuses": { "kind": "three_ones" },
        "skills": ["perception", "survival"],
        "equipment": { "kind": "gold" }
    });
    let draft: CreationDraft = serde_json::from_value(json).unwrap();

    assert_eq!(draft.choices, LevelOneChoices::default());
    // The fighter's Fighting Style and Weapon Mastery are now required.
    let found = errors(&draft);
    assert!(found.contains(&CreationError::MissingChoice("fighting style")));
}
