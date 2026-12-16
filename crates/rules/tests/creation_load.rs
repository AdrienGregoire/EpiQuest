/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** creation_load.rs
 */

//! Loads the real SRD 5.2 (2024) snapshot (`data/srd/srd-2024/*.json`) and
//! checks the resulting `RulesData` against the rules as written in the
//! snapshot's own text, so this stays accurate if the snapshot changes.

use rules::creation::load::{SrdSource, load};
use rules::stats::FeatureRules;
use serde_json::Value;
use std::fs;

const SNAPSHOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/srd/srd-2024");

fn read(name: &str) -> Value {
    let path = format!("{SNAPSHOT}/{name}.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn rules_data() -> rules::RulesData {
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

#[test]
fn loads_every_entry_of_the_snapshot() {
    let data = rules_data();

    assert_eq!(data.classes.len(), 12);
    assert_eq!(data.species.len(), 9);
    assert_eq!(data.backgrounds.len(), 4);
    assert_eq!(data.feats.len(), 17);
    assert!(!data.items.is_empty());
}

#[test]
fn wizard_has_a_six_spell_grimoire() {
    // SRD 5.2, Wizard Spellcasting: "[The spellbook] starts with six level 1
    // Wizard spells of your choice."
    let data = rules_data();
    let wizard = data.class("wizard").unwrap();
    let spellcasting = wizard.spellcasting.as_ref().unwrap();

    assert_eq!(spellcasting.grimoire_size, Some(6));
    assert_eq!(spellcasting.cantrips_known, 3);
    assert_eq!(spellcasting.spells_prepared, 4);
    assert!(
        spellcasting
            .spell_list
            .contains(&"magic-missile".to_string())
    );
    assert!(spellcasting.cantrip_list.contains(&"light".to_string()));
}

#[test]
fn barbarian_mastery_is_melee_only_fighter_is_not() {
    // SRD 5.2, Barbarian Weapon Mastery: "...two kinds of Simple or Martial
    // Melee weapons...". Fighter Weapon Mastery: "...three kinds of Simple
    // or Martial weapons..." (no Melee restriction).
    let data = rules_data();
    let barbarian = data.class("barbarian").unwrap().weapon_mastery.unwrap();
    let fighter = data.class("fighter").unwrap().weapon_mastery.unwrap();

    assert_eq!((barbarian.count, barbarian.melee_only), (2, true));
    assert_eq!((fighter.count, fighter.melee_only), (3, false));
    assert!(data.class("rogue").unwrap().weapon_mastery.is_none());
}

#[test]
fn dragonborn_has_the_ten_draconic_ancestries() {
    // SRD 5.2, Dragonborn: Draconic Ancestry table lists 10 dragons.
    let data = rules_data();
    let options = data
        .species("dragonborn")
        .unwrap()
        .traits
        .draconic_ancestry
        .clone()
        .unwrap();

    assert_eq!(options.len(), 10);
    assert!(options.contains(&"Black".to_string()));
    assert!(options.contains(&"Silver".to_string()));
}

#[test]
fn warlock_invocations_exclude_every_one_with_a_prerequisite() {
    // SRD 5.2, Warlock Eldritch Invocations at level 1: only invocations
    // with no prerequisite line can be chosen (every prerequisite in the
    // list requires level 2+).
    let data = rules_data();
    let options = data
        .class("warlock")
        .unwrap()
        .eldritch_invocations
        .clone()
        .unwrap();

    assert_eq!(
        options,
        [
            "Armor of Shadows",
            "Eldritch Mind",
            "Pact of the Blade",
            "Pact of the Chain",
            "Pact of the Tome",
        ]
    );
}

#[test]
fn versatile_offers_the_four_origin_feats() {
    // SRD 5.2, Human: Versatile — "an Origin feat of your choice".
    let data = rules_data();
    let origin: Vec<&str> = data
        .feats
        .iter()
        .filter(|f| f.is_origin)
        .map(|f| f.name.as_str())
        .collect();

    assert!(data.species("human").unwrap().traits.versatile);
    assert_eq!(
        origin,
        ["Alert", "Magic Initiate", "Savage Attacker", "Skilled"]
    );
}

#[test]
fn gnome_offers_the_two_gnomish_lineages() {
    // SRD 5.2, Gnome: Gnomish Lineage lists its options as "**Forest
    // Gnome.** ... **Rock Gnome.** ...", not a table like Elven Lineage.
    let data = rules_data();
    let gnome = data.species("gnome").unwrap();

    assert_eq!(
        gnome.traits.lineage,
        Some(vec!["Forest Gnome".to_string(), "Rock Gnome".to_string()])
    );
    assert!(gnome.traits.lineage_has_ability);
}

#[test]
fn acolyte_and_sage_grant_magic_initiate_for_a_fixed_class() {
    // SRD 5.2, Acolyte / Sage backgrounds: "Magic Initiate (Cleric)" /
    // "Magic Initiate (Wizard)" — the class list is fixed by the background.
    let data = rules_data();

    assert_eq!(
        data.background("acolyte").unwrap().magic_initiate_class,
        Some("cleric".to_string())
    );
    assert_eq!(
        data.background("sage").unwrap().magic_initiate_class,
        Some("wizard".to_string())
    );
    assert_eq!(
        data.background("criminal").unwrap().magic_initiate_class,
        None
    );
}
