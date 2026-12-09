/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mapper.rs
 */

//! The generic mapper run on the committed SRD 5.2 snapshot.

use rules::Action;
use srd::mapper::{self, Override};
use srd::model::{Coverage, MappedAction, Snapshot};
use srd::snapshot;
use std::path::PathBuf;
use std::sync::LazyLock;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

static SNAPSHOT: LazyLock<Snapshot> =
    LazyLock::new(|| snapshot::read(&root().join("data/srd/srd-2024")).unwrap());

static MAPPED: LazyLock<Vec<MappedAction>> =
    LazyLock::new(|| mapper::map_snapshot(&SNAPSHOT, &[]).unwrap());

fn mapped(slug: &str) -> &'static MappedAction {
    MAPPED
        .iter()
        .find(|a| a.slug == slug)
        .unwrap_or_else(|| panic!("{slug} not mapped"))
}

/// Hand-written example of the effect format (ticket 2.5).
fn fixture(name: &str) -> Action {
    let path = root().join(format!("crates/rules/fixtures/actions/{name}.json"));

    Action::from_json(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The mapper must find, without any code for these entries, exactly what
/// was written by hand (the description text aside).
#[test]
fn mapper_reproduces_hand_written_examples() {
    let cases = [
        ("fireball", "spell:fireball"),
        ("fire-bolt", "spell:fire-bolt"),
        ("cure-wounds", "spell:cure-wounds"),
        ("hold-person", "spell:hold-person"),
        ("longsword", "weapon:longsword"),
        ("goblin-scimitar", "monster:goblin-warrior:scimitar"),
    ];

    for (fixture_name, slug) in cases {
        let mut expected = fixture(fixture_name);
        let mut actual = mapped(slug).action.clone().expect(slug);

        expected.description.clear();
        actual.description.clear();
        assert_eq!(actual, expected, "{slug}");
    }
}

#[test]
fn every_mapped_action_is_valid() {
    for a in MAPPED.iter() {
        match (&a.action, a.coverage) {
            (Some(action), Coverage::Full | Coverage::Partial) => {
                assert!(action.validate().is_ok(), "{}", a.slug)
            }
            (None, Coverage::Manual) => {}
            (action, coverage) => panic!("{}: {coverage:?} with {action:?}", a.slug),
        }
    }
}

#[test]
fn partial_and_manual_entries_explain_why() {
    for a in MAPPED.iter() {
        if matches!(a.coverage, Coverage::Partial | Coverage::Manual) {
            assert!(!a.notes.is_empty(), "{} has no note", a.slug);
        }
    }
}

#[test]
fn mapping_is_deterministic() {
    let again = mapper::map_snapshot(&SNAPSHOT, &[]).unwrap();

    assert_eq!(*MAPPED, again);
}

#[test]
fn committed_actions_are_up_to_date() {
    let overrides =
        mapper::overrides::load(&root().join("data/srd/overrides/srd-2024/actions")).unwrap();
    let fresh = mapper::map_snapshot(&SNAPSHOT, &overrides).unwrap();

    assert!(
        fresh == SNAPSHOT.actions,
        "data/srd/srd-2024/actions.json is stale: run `cargo run -p srd -- map`"
    );
}

#[test]
fn coverage_minimums() {
    let report = mapper::coverage_report(&MAPPED);
    let count = |kind: &str, coverage: Coverage| report[kind].get(&coverage).copied().unwrap_or(0);

    assert_eq!(
        count("weapon", Coverage::Full),
        report["weapon"].values().sum::<usize>()
    );
    // Every spell with a typed damage roll is resolvable by the engine.
    // (`damage_types` alone also lists resistances, e.g. Stoneskin.)
    let damage_spells = SNAPSHOT.spells.iter().filter(|s| {
        s.data["damage_roll"]
            .as_str()
            .is_some_and(|r| !r.is_empty())
            && s.data["damage_types"]
                .as_array()
                .is_some_and(|t| !t.is_empty())
    });
    for spell in damage_spells {
        let a = mapped(&format!("spell:{}", spell.slug));
        assert!(
            a.action.is_some(),
            "{} has damage but no action",
            spell.slug
        );
    }
    assert!(count("monster", Coverage::Full) + count("monster", Coverage::Partial) >= 500);
}

#[test]
fn open5e_errors_are_not_trusted() {
    // Flagged as an attack roll by Open5e, but the text has no attack.
    let bless = mapped("spell:bless");

    assert_eq!(bless.coverage, Coverage::Manual);
    assert!(bless.notes.iter().any(|n| n.contains("attack roll")));
    // The line width is read from the text (the structured field has 5 ft only).
    let bolt = mapped("spell:lightning-bolt").action.as_ref().unwrap();
    assert!(
        serde_json::to_string(&bolt.targeting)
            .unwrap()
            .contains("\"length_ft\":100")
    );
}

#[test]
fn overrides_replace_the_mapping() {
    let mut bless = fixture("bless");
    bless.description = "curated".into();
    let overrides = vec![Override {
        slug: "spell:bless".into(),
        note: Some("test".into()),
        action: bless.clone(),
    }];
    let actions = mapper::map_snapshot(&SNAPSHOT, &overrides).unwrap();
    let curated = actions.iter().find(|a| a.slug == "spell:bless").unwrap();

    assert_eq!(curated.coverage, Coverage::Curated);
    assert_eq!(curated.action.as_ref(), Some(&bless));
}

#[test]
fn override_of_unknown_action_is_rejected() {
    let overrides = vec![Override {
        slug: "spell:does-not-exist".into(),
        note: None,
        action: fixture("bless"),
    }];

    assert!(mapper::map_snapshot(&SNAPSHOT, &overrides).is_err());
}
