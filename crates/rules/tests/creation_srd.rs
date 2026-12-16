/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** creation_srd.rs
 */

//! End-to-end creation validation against the real SRD 5.2 (2024) snapshot:
//! one complete, valid level 1 character per class, the level 1 choices
//! `creation_load.rs` checks the data for, and one scenario per
//! [`CreationError`] code.

use rules::creation::load::{SrdSource, load};
use rules::stats::FeatureRules;
use rules::{
    AbilityBonuses, AbilityMethod, AbilityScores, ClassChoices, CreationDraft, CreationError,
    CreationReport, EquipmentChoice, MagicInitiateChoice, RulesData, Severity, SpeciesChoices,
    validate_creation_report,
};
use serde_json::Value;
use std::fs;

const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/srd/srd-2024");

fn read(name: &str) -> Value {
    let path = format!("{SNAPSHOT}/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn rules_data() -> RulesData {
    let classes = read("classes");
    let species = read("species");
    let backgrounds = read("backgrounds");
    let feats = read("feats");
    let items = read("items");
    let spells = read("spells");
    let source = SrdSource {
        classes: &classes,
        species: &species,
        backgrounds: &backgrounds,
        feats: &feats,
        items: &items,
        spells: &spells,
    };

    load(source, FeatureRules::srd_2024()).expect("the real SRD snapshot loads")
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// A level 1 draft that is empty except for its identity, its ability
/// scores (the standard array, +1 to every background ability) and a Gold
/// background equipment pick: every species/class feature choice is left
/// unanswered, so it is only ever valid once every such choice is filled.
fn bare_draft(species_id: &str, class_id: &str, background_id: &str) -> CreationDraft {
    CreationDraft {
        name: "Test".to_string(),
        species_id: species_id.to_string(),
        class_id: class_id.to_string(),
        background_id: background_id.to_string(),
        method: AbilityMethod::StandardArray,
        scores: AbilityScores {
            strength: 15,
            dexterity: 14,
            constitution: 13,
            intelligence: 12,
            wisdom: 10,
            charisma: 8,
        },
        bonuses: AbilityBonuses::ThreeOnes,
        skills: Vec::new(),
        equipment: EquipmentChoice::Package("a".to_string()),
        cantrips: Vec::new(),
        spells: Vec::new(),
        species_choices: SpeciesChoices::default(),
        background_equipment: Some(EquipmentChoice::Gold),
        magic_initiate: MagicInitiateChoice::default(),
        class_choices: ClassChoices::default(),
    }
}

#[track_caller]
fn assert_complete(report: &CreationReport) {
    assert!(
        !report.issues.iter().any(|i| i.severity == Severity::Error),
        "unexpected errors: {:#?}",
        report
            .issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .collect::<Vec<_>>()
    );
    assert!(
        report.pending_choices.is_empty(),
        "unexpected pending choices: {:#?}",
        report.pending_choices
    );
    assert!(report.character.is_some());
}

#[test]
fn barbarian_orc_acolyte_is_a_valid_level_1_character() {
    // SRD 5.2, Barbarian Weapon Mastery: "two kinds of Simple or Martial
    // Melee weapons". Acolyte grants the Magic Initiate (Cleric) feat.
    let data = rules_data();
    let mut d = bare_draft("orc", "barbarian", "acolyte");
    d.skills = strs(&["athletics", "survival"]);
    d.class_choices.weapon_mastery = strs(&["handaxe", "greataxe"]);
    d.magic_initiate.cantrips = strs(&["guidance", "light"]);
    d.magic_initiate.spell = strs(&["cure-wounds"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn bard_halfling_criminal_is_a_valid_level_1_character() {
    let data = rules_data();
    let mut d = bare_draft("halfling", "bard", "criminal");
    d.skills = strs(&["acrobatics", "performance", "persuasion"]);
    d.cantrips = strs(&["vicious-mockery", "minor-illusion"]);
    d.spells = strs(&["healing-word", "charm-person", "faerie-fire", "thunderwave"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn cleric_dwarf_soldier_is_a_valid_level_1_character() {
    // SRD 5.2, Cleric Divine Order: choose Protector or Thaumaturge.
    let data = rules_data();
    let mut d = bare_draft("dwarf", "cleric", "soldier");
    d.skills = strs(&["insight", "medicine"]);
    d.cantrips = strs(&["guidance", "light", "sacred-flame"]);
    d.spells = strs(&["bless", "cure-wounds", "guiding-bolt", "healing-word"]);
    d.class_choices.divine_order = strs(&["Protector"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn druid_goliath_criminal_is_a_valid_level_1_character() {
    // SRD 5.2, Goliath: Giant Ancestry. Druid Primal Order: Magician or
    // Warden.
    let data = rules_data();
    let mut d = bare_draft("goliath", "druid", "criminal");
    d.skills = strs(&["nature", "survival"]);
    d.cantrips = strs(&["druidcraft", "guidance"]);
    d.spells = strs(&["cure-wounds", "entangle", "goodberry", "healing-word"]);
    d.class_choices.primal_order = strs(&["Magician"]);
    d.species_choices.giant_ancestry = strs(&["Cloud Giant"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn fighter_human_soldier_is_a_valid_level_1_character() {
    // SRD 5.2, Human: Skillful (one skill), Versatile (one Origin feat),
    // and a size choice (Medium or Small). Fighter Weapon Mastery: "three
    // kinds of Simple or Martial weapons" (no melee restriction).
    let data = rules_data();
    let mut d = bare_draft("human", "fighter", "soldier");
    d.skills = strs(&["acrobatics", "history"]);
    d.class_choices.weapon_mastery = strs(&["greatsword", "flail", "longbow"]);
    d.class_choices.fighting_style = strs(&["archery"]);
    d.species_choices.skillful = strs(&["deception"]);
    d.species_choices.versatile = strs(&["skilled"]);
    d.species_choices.size = strs(&["medium"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn monk_dwarf_criminal_is_a_valid_level_1_character() {
    let data = rules_data();
    let mut d = bare_draft("dwarf", "monk", "criminal");
    d.skills = strs(&["acrobatics", "athletics"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn paladin_dragonborn_soldier_is_a_valid_level_1_character() {
    // SRD 5.2, Dragonborn: Draconic Ancestry (10 dragons).
    let data = rules_data();
    let mut d = bare_draft("dragonborn", "paladin", "soldier");
    d.skills = strs(&["medicine", "persuasion"]);
    d.spells = strs(&["bless", "cure-wounds"]);
    d.species_choices.draconic_ancestry = strs(&["Gold"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn ranger_elf_criminal_is_a_valid_level_1_character() {
    // SRD 5.2, Elf: Elven Lineage (with its Int/Wis/Cha spellcasting
    // ability) and Keen Senses (Insight, Perception or Survival).
    let data = rules_data();
    let mut d = bare_draft("elf", "ranger", "criminal");
    d.skills = strs(&["athletics", "nature", "survival"]);
    d.spells = strs(&["animal-friendship", "goodberry"]);
    d.species_choices.lineage = strs(&["Wood Elf"]);
    d.species_choices.lineage_ability = strs(&["Wisdom"]);
    d.species_choices.keen_senses = strs(&["perception"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn rogue_tiefling_soldier_is_a_valid_level_1_character() {
    // SRD 5.2, Tiefling: Fiendish Legacy (Abyssal, Chthonic or Infernal),
    // with its own Int/Wis/Cha spellcasting ability, and a size choice.
    // Rogue Expertise: two of the character's own granted skills.
    let data = rules_data();
    let mut d = bare_draft("tiefling", "rogue", "soldier");
    d.skills = strs(&["acrobatics", "deception", "insight", "investigation"]);
    d.class_choices.expertise = strs(&["athletics", "acrobatics"]);
    d.species_choices.fiendish_legacy = strs(&["Infernal"]);
    d.species_choices.fiendish_legacy_ability = strs(&["Charisma"]);
    d.species_choices.size = strs(&["medium"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn sorcerer_gnome_sage_is_a_valid_level_1_character() {
    // SRD 5.2, Gnome: Gnomish Lineage (Forest Gnome or Rock Gnome), with
    // its own Int/Wis/Cha spellcasting ability. Sage grants Magic
    // Initiate (Wizard).
    let data = rules_data();
    let mut d = bare_draft("gnome", "sorcerer", "sage");
    d.skills = strs(&["deception", "persuasion"]);
    d.cantrips = strs(&["fire-bolt", "light", "mage-hand", "minor-illusion"]);
    d.spells = strs(&["magic-missile", "shield"]);
    d.species_choices.lineage = strs(&["Rock Gnome"]);
    d.species_choices.lineage_ability = strs(&["Intelligence"]);
    d.magic_initiate.cantrips = strs(&["chill-touch", "dancing-lights"]);
    d.magic_initiate.spell = strs(&["burning-hands"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn warlock_orc_criminal_is_a_valid_level_1_character() {
    // SRD 5.2, Warlock Eldritch Invocations: one with no level 1
    // prerequisite.
    let data = rules_data();
    let mut d = bare_draft("orc", "warlock", "criminal");
    d.skills = strs(&["arcana", "nature"]);
    d.cantrips = strs(&["eldritch-blast", "mage-hand"]);
    d.spells = strs(&["charm-person", "hex"]);
    d.class_choices.eldritch_invocation = strs(&["Pact of the Tome"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn wizard_human_sage_is_a_valid_level_1_character() {
    // SRD 5.2, Wizard Spellcasting: the spellbook starts with 6 level 1
    // spells, and prepared spells must come from it. Sage grants Magic
    // Initiate (Wizard) on top of the Wizard's own spellcasting.
    let data = rules_data();
    let mut d = bare_draft("human", "wizard", "sage");
    d.skills = strs(&["insight", "investigation"]);
    d.cantrips = strs(&["fire-bolt", "light", "mage-hand"]);
    d.class_choices.grimoire = strs(&[
        "magic-missile",
        "shield",
        "mage-armor",
        "burning-hands",
        "charm-person",
        "sleep",
    ]);
    d.spells = strs(&["magic-missile", "shield", "mage-armor", "sleep"]);
    d.species_choices.skillful = strs(&["persuasion"]);
    d.species_choices.versatile = strs(&["alert"]);
    d.species_choices.size = strs(&["medium"]);
    d.magic_initiate.cantrips = strs(&["mage-hand", "dancing-lights"]);
    d.magic_initiate.spell = strs(&["alarm"]);

    let report = validate_creation_report(&data, &d, None);
    assert_complete(&report);
}

#[test]
fn pending_choices_list_every_missing_level_1_choice() {
    // An empty draft must report every choice SRD 5.2 Character Creation
    // still expects at level 1, so the client can show one prompt per
    // field instead of one error at a time.
    let data = rules_data();

    let fighter = bare_draft("human", "fighter", "soldier");
    let report = validate_creation_report(&data, &fighter, None);
    assert!(report.character.is_none());
    for path in [
        "species_choices.skillful",
        "species_choices.versatile",
        "species_choices.size",
        "class_choices.weapon_mastery",
        "class_choices.fighting_style",
    ] {
        assert!(
            report.pending_choices.iter().any(|p| p.path == path),
            "expected {path} to be pending for an empty human Fighter draft"
        );
    }

    let wizard = bare_draft("elf", "wizard", "sage");
    let report = validate_creation_report(&data, &wizard, None);
    assert!(report.character.is_none());
    for path in [
        "species_choices.lineage",
        "species_choices.lineage_ability",
        "species_choices.keen_senses",
        "class_choices.grimoire",
        "magic_initiate.cantrips",
        "magic_initiate.spell",
    ] {
        assert!(
            report.pending_choices.iter().any(|p| p.path == path),
            "expected {path} to be pending for an empty elf Wizard draft"
        );
    }
}

/// Every scenario below must set `code` to a distinct [`CreationError`]
/// variant: the match has no wildcard arm, so the compiler rejects this
/// file as soon as a variant is added here without a matching scenario.
#[test]
fn every_creation_error_code_is_reachable() {
    fn assert_covers_every_variant(code: &CreationError) {
        match code {
            CreationError::ScoreOutOfRange(_)
            | CreationError::BudgetExceeded { .. }
            | CreationError::NotStandardArray
            | CreationError::NotRolledValues
            | CreationError::RolledValuesMissing
            | CreationError::WrongSkillCount { .. }
            | CreationError::DuplicateSkill(_)
            | CreationError::SkillNotAllowed(_)
            | CreationError::InvalidName
            | CreationError::UnknownSpecies(_)
            | CreationError::UnknownClass(_)
            | CreationError::UnknownBackground(_)
            | CreationError::BonusNotAllowed(_)
            | CreationError::BonusSameAbility
            | CreationError::UnknownEquipment(_)
            | CreationError::WrongSpellCount { .. }
            | CreationError::DuplicateSpell { .. }
            | CreationError::SpellNotAllowed { .. }
            | CreationError::PreparedSpellNotInGrimoire(_)
            | CreationError::WrongChoiceCount { .. }
            | CreationError::ChoiceNotAllowed { .. }
            | CreationError::DuplicateChoice { .. }
            | CreationError::ChoicesPending
            | CreationError::ArmorNotTrained(_)
            | CreationError::HeavyArmorStrengthRequirement { .. } => {}
        }
    }

    let data = rules_data();
    let mut valid = bare_draft("human", "fighter", "soldier");
    valid.skills = strs(&["acrobatics", "history"]);
    valid.class_choices.weapon_mastery = strs(&["greatsword", "flail", "longbow"]);
    valid.class_choices.fighting_style = strs(&["archery"]);
    valid.species_choices.skillful = strs(&["deception"]);
    valid.species_choices.versatile = strs(&["skilled"]);
    valid.species_choices.size = strs(&["medium"]);
    assert!(
        validate_creation_report(&data, &valid, None)
            .character
            .is_some()
    );

    let has = |report: &CreationReport, code: CreationError| {
        assert_covers_every_variant(&code);
        report.issues.iter().any(|i| i.code == code)
    };

    let mut d = valid.clone();
    d.method = rules::AbilityMethod::PointBuy;
    d.scores.strength = 25;
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::ScoreOutOfRange(25)
    ));

    let mut d = valid.clone();
    d.method = rules::AbilityMethod::PointBuy;
    d.scores = AbilityScores {
        strength: 15,
        dexterity: 15,
        constitution: 15,
        intelligence: 15,
        wisdom: 15,
        charisma: 15,
    };
    let report = validate_creation_report(&data, &d, None);
    assert!(
        report
            .issues
            .iter()
            .any(|i| matches!(i.code, CreationError::BudgetExceeded { .. }))
    );

    let mut d = valid.clone();
    d.scores.strength = 8;
    d.scores.dexterity = 15;
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::NotStandardArray
    ));

    let mut d = valid.clone();
    d.method = rules::AbilityMethod::Rolled;
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::RolledValuesMissing
    ));
    let report = validate_creation_report(&data, &d, Some([8, 8, 8, 8, 8, 8]));
    assert!(
        report
            .issues
            .iter()
            .any(|i| i.code == CreationError::NotRolledValues)
    );

    let mut d = valid.clone();
    d.skills = strs(&["acrobatics"]);
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::WrongSkillCount {
            expected: 2,
            got: 1
        }
    ));

    let mut d = valid.clone();
    d.skills = strs(&["acrobatics", "acrobatics"]);
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::DuplicateSkill("acrobatics".to_string())
    ));

    let mut d = valid.clone();
    d.skills = strs(&["acrobatics", "arcana"]);
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::SkillNotAllowed("arcana".to_string())
    ));

    let mut d = valid.clone();
    d.name = "   ".to_string();
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::InvalidName
    ));

    let mut d = valid.clone();
    d.species_id = "beholder".to_string();
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::UnknownSpecies("beholder".to_string())
    ));

    let mut d = valid.clone();
    d.class_id = "necromancer".to_string();
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::UnknownClass("necromancer".to_string())
    ));

    let mut d = valid.clone();
    d.background_id = "pirate".to_string();
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::UnknownBackground("pirate".to_string())
    ));

    let mut d = valid.clone();
    d.bonuses = AbilityBonuses::TwoAndOne {
        plus_two: rules::Ability::Wis,
        plus_one: rules::Ability::Str,
    };
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::BonusNotAllowed(rules::Ability::Wis)
    ));

    let mut d = valid.clone();
    d.bonuses = AbilityBonuses::TwoAndOne {
        plus_two: rules::Ability::Str,
        plus_one: rules::Ability::Str,
    };
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::BonusSameAbility
    ));

    let mut d = valid.clone();
    d.equipment = EquipmentChoice::Package("z".to_string());
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::UnknownEquipment("z".to_string())
    ));

    let mut d = bare_draft("human", "wizard", "sage");
    d.skills = strs(&["insight", "investigation"]);
    d.class_choices.grimoire = strs(&[
        "magic-missile",
        "shield",
        "mage-armor",
        "burning-hands",
        "charm-person",
        "sleep",
    ]);
    d.species_choices.skillful = strs(&["persuasion"]);
    d.species_choices.versatile = strs(&["alert"]);
    d.species_choices.size = strs(&["medium"]);
    d.magic_initiate.cantrips = strs(&["mage-hand", "dancing-lights"]);
    d.magic_initiate.spell = strs(&["alarm"]);
    d.spells = strs(&["magic-missile", "shield", "mage-armor", "sleep"]);
    d.cantrips = strs(&["fire-bolt"]);
    assert!(has(
        &validate_creation_report(&data, &d, None),
        CreationError::WrongSpellCount {
            kind: "cantrips",
            expected: 3,
            got: 1
        }
    ));

    let mut d2 = d.clone();
    d2.cantrips = strs(&["fire-bolt", "fire-bolt", "light"]);
    assert!(has(
        &validate_creation_report(&data, &d2, None),
        CreationError::DuplicateSpell {
            kind: "cantrips",
            name: "fire-bolt".to_string()
        }
    ));

    let mut d3 = d.clone();
    d3.cantrips = strs(&["fire-bolt", "light", "produce-flame"]);
    assert!(has(
        &validate_creation_report(&data, &d3, None),
        CreationError::SpellNotAllowed {
            kind: "cantrips",
            name: "produce-flame".to_string()
        }
    ));

    d.cantrips = strs(&["fire-bolt", "light", "mage-hand"]);
    let mut d4 = d.clone();
    d4.spells = strs(&["magic-missile", "shield", "mage-armor", "alarm"]);
    assert!(has(
        &validate_creation_report(&data, &d4, None),
        CreationError::PreparedSpellNotInGrimoire("alarm".to_string())
    ));

    let mut d5 = d.clone();
    d5.class_choices.grimoire = strs(&["magic-missile", "shield", "mage-armor"]);
    assert!(has(
        &validate_creation_report(&data, &d5, None),
        CreationError::WrongChoiceCount {
            choice: "grimoire".to_string(),
            expected: 6,
            got: 3
        }
    ));

    let mut d6 = d.clone();
    d6.class_choices.grimoire = strs(&[
        "magic-missile",
        "shield",
        "mage-armor",
        "burning-hands",
        "charm-person",
        "fireball",
    ]);
    assert!(has(
        &validate_creation_report(&data, &d6, None),
        CreationError::ChoiceNotAllowed {
            choice: "grimoire".to_string(),
            value: "fireball".to_string()
        }
    ));

    let mut d7 = d.clone();
    d7.class_choices.grimoire = strs(&[
        "magic-missile",
        "magic-missile",
        "mage-armor",
        "burning-hands",
        "charm-person",
        "sleep",
    ]);
    assert!(has(
        &validate_creation_report(&data, &d7, None),
        CreationError::DuplicateChoice {
            choice: "grimoire".to_string(),
            value: "magic-missile".to_string()
        }
    ));

    // ArmorNotTrained and HeavyArmorStrengthRequirement are exercised in
    // tests/creation.rs (`untrained_armor_and_unmet_strength_are_warnings_not_errors`):
    // the real SRD snapshot never equips a class with armor through its
    // own standard package, so they cannot be reached from here.
    let mut d = valid.clone();
    d.class_choices.fighting_style = Vec::new();
    assert_eq!(
        rules::validate_creation(&data, &d, None),
        Err(CreationError::ChoicesPending)
    );
}
