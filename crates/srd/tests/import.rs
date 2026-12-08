/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** import.rs
 */

use serde_json::json;
use sqlx::{PgPool, postgres::PgPoolOptions};
use srd::model::{
    Background, BackgroundData, Class, ClassData, ClassLevel, Condition, Coverage, EquipmentEntry,
    EquipmentOption, Feat, FeatData, Feature, Item, LevelFeature, MappedAction, Monster, Rule,
    SkillChoice, Species, SpeciesData, Spell, Subclass, SubclassData,
};
use srd::{FORMAT_VERSION, ImportOptions, ImportOutcome, MAX_LEVEL, Manifest, Snapshot, snapshot};
use std::collections::BTreeMap;

async fn setup_pool() -> PgPool {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://app:app@localhost:5432/app".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("Failed to connect to test database");

    srd::MIGRATOR
        .run(&pool)
        .await
        .expect("Failed to run migrations");
    pool
}

fn feature(name: &str) -> Feature {
    Feature {
        name: name.into(),
        desc: format!("{name} description"),
        detail: None,
    }
}

fn levels() -> Vec<ClassLevel> {
    (1..=MAX_LEVEL)
        .map(|level| ClassLevel {
            level,
            proficiency_bonus: 2 + (level - 1) / 4,
            spell_slots: vec![0; 9],
            columns: BTreeMap::from([("second-wind".to_string(), "2".to_string())]),
            features: vec![feature(&format!("Feature {level}"))],
        })
        .collect()
}

fn equipment(rope: &str) -> Vec<EquipmentOption> {
    vec![
        EquipmentOption {
            label: "A".into(),
            items: vec![EquipmentEntry {
                name: "Rope".into(),
                quantity: 1,
                item_slug: Some(rope.to_string()),
                choices: Vec::new(),
            }],
            gold: 4,
        },
        EquipmentOption {
            label: "B".into(),
            items: Vec::new(),
            gold: 50,
        },
    ]
}

fn fixture() -> Snapshot {
    let id = uuid::Uuid::new_v4().simple().to_string();
    let s = |name: &str| format!("t{}-{name}", &id[..12]);

    Snapshot {
        manifest: Manifest {
            format_version: FORMAT_VERSION,
            document: s("doc"),
            document_name: "Test fixture".into(),
            source: "manual".into(),
            source_url: None,
            license: "CC-BY-4.0".into(),
            generated_at: "2026-01-01T00:00:00Z".into(),
            files: BTreeMap::new(),
            checksum: String::new(),
        },
        classes: vec![Class {
            slug: s("fighter"),
            name: "Fighter".into(),
            hit_die: 10,
            levels: levels(),
            data: ClassData {
                caster_type: None,
                primary_ability: "Strength".into(),
                saving_throws: vec!["Strength".into(), "Constitution".into()],
                skills: SkillChoice {
                    count: 2,
                    from: vec!["Athletics".into(), "History".into(), "Survival".into()],
                },
                weapon_proficiencies: "Simple and Martial weapons".into(),
                armor_training: "All armor and Shields".into(),
                tool_proficiencies: None,
                hit_points_at_1st_level: "10 + CON".into(),
                hit_points_at_higher_levels: "1d10 + CON".into(),
                starting_equipment: equipment(&s("rope")),
                feature_options: Vec::new(),
            },
        }],
        subclasses: vec![Subclass {
            slug: s("champion"),
            name: "Champion".into(),
            class_slug: s("fighter"),
            data: SubclassData {
                desc: String::new(),
                features: vec![LevelFeature {
                    level: 3,
                    feature: feature("Improved Critical"),
                }],
            },
        }],
        backgrounds: vec![Background {
            slug: s("soldier"),
            name: "Soldier".into(),
            data: BackgroundData {
                desc: String::new(),
                ability_scores: vec!["Strength".into(), "Dexterity".into(), "Constitution".into()],
                skills: vec!["Athletics".into(), "Intimidation".into()],
                tool_proficiency: None,
                feat: Some("Savage Attacker".into()),
                feat_slug: Some(s("savage-attacker")),
                starting_equipment: equipment(&s("rope")),
            },
        }],
        species: vec![Species {
            slug: s("human"),
            name: "Human".into(),
            speed: 30,
            size: "Medium".into(),
            data: SpeciesData {
                desc: String::new(),
                sizes: vec!["Medium".into(), "Small".into()],
                traits: vec![feature("Resourceful")],
            },
        }],
        spells: vec![Spell {
            slug: s("fireball"),
            name: "Fireball".into(),
            level: 3,
            school: "Evocation".into(),
            casting_time: "action".into(),
            range: "150 feet".into(),
            duration: "instantaneous".into(),
            components: "V, S, M".into(),
            concentration: false,
            ritual: false,
            classes: vec![s("fighter")],
            data: json!({"damage_roll": "8d6"}),
        }],
        items: vec![Item {
            slug: s("rope"),
            name: "Rope".into(),
            item_type: "Adventuring Gear".into(),
            rarity: None,
            is_magic: false,
            requires_attunement: false,
            data: json!({"magic": false}),
        }],
        monsters: vec![Monster {
            slug: s("rat"),
            name: "Rat".into(),
            challenge_rating: 0.125,
            size: "Tiny".into(),
            monster_type: "Beast".into(),
            armor_class: 10,
            hit_points: 1,
            hit_dice: "1d4 - 1".into(),
            experience_points: 25,
            data: json!({}),
        }],
        conditions: vec![Condition {
            slug: s("grappled"),
            name: "Grappled".into(),
            description: "Speed 0.".into(),
            data: json!({}),
        }],
        feats: vec![Feat {
            slug: s("savage-attacker"),
            name: "Savage Attacker".into(),
            feat_type: "Origin".into(),
            prerequisite: None,
            data: FeatData {
                desc: String::new(),
                benefits: vec!["Roll damage twice.".into()],
                repeatable: false,
            },
        }],
        rules: vec![Rule {
            slug: s("combat_the-order-of-combat"),
            chapter_slug: s("combat"),
            chapter: "Combat".into(),
            position: 1,
            name: "The Order of Combat".into(),
            description: "Initiative.".into(),
        }],
        actions: vec![
            MappedAction {
                slug: format!("spell:{}", s("fireball")),
                source_kind: rules::effect::SourceKind::Spell,
                source_slug: s("fireball"),
                name: "Fireball".into(),
                coverage: Coverage::Full,
                notes: vec![],
                action: Some(
                    serde_json::from_value(json!({
                        "format_version": 1,
                        "name": "Fireball",
                        "source": { "kind": "spell", "slug": s("fireball"), "spell_level": 3 },
                        "activation": "action",
                        "cost": [{ "kind": "spell_slot", "level": 3 }],
                        "range": { "kind": "feet", "normal": 150 },
                        "targeting": { "kind": "area", "area": { "shape": "sphere", "radius_ft": 20 } },
                        "resolution": {
                            "kind": "saving_throw", "ability": "dex", "dc": "@spell_dc",
                            "on_fail": [{ "type": "damage", "formula": "8d6", "damage_type": "fire" }],
                            "on_success": [{ "type": "half_damage" }]
                        },
                        "duration": { "kind": "instantaneous" }
                    }))
                    .unwrap(),
                ),
            },
            MappedAction {
                slug: format!("monster:{}:multiattack", s("rat")),
                source_kind: rules::effect::SourceKind::Monster,
                source_slug: s("rat"),
                name: "Multiattack".into(),
                coverage: Coverage::Manual,
                notes: vec!["multiattack".into()],
                action: None,
            },
        ],
    }
}

fn round_trip(snap: &Snapshot) -> Snapshot {
    let dir = std::env::temp_dir().join(format!("srd-test-{}", uuid::Uuid::new_v4()));
    snapshot::write(snap, &dir).unwrap();
    let read = snapshot::read(&dir).unwrap();

    std::fs::remove_dir_all(&dir).ok();
    read
}

fn reports(outcome: ImportOutcome) -> BTreeMap<String, srd::KindReport> {
    match outcome {
        ImportOutcome::Imported { reports } | ImportOutcome::DryRun { reports } => reports,
        ImportOutcome::UpToDate { .. } => panic!("expected an import, got UpToDate"),
    }
}

#[test]
fn snapshot_round_trip_is_deterministic() {
    let snap = fixture();
    let a = round_trip(&snap);
    let b = round_trip(&snap);

    assert_eq!(a.manifest.checksum, b.manifest.checksum);
    assert_eq!(a.spells, snap.spells);
}

#[test]
fn tampered_file_is_rejected() {
    let dir = std::env::temp_dir().join(format!("srd-test-{}", uuid::Uuid::new_v4()));

    snapshot::write(&fixture(), &dir).unwrap();
    std::fs::write(dir.join("conditions.json"), "[]\n").unwrap();
    assert!(matches!(
        snapshot::read(&dir),
        Err(srd::SrdError::ChecksumMismatch { .. })
    ));
    snapshot::rehash(&dir).unwrap();
    assert!(snapshot::read(&dir).unwrap().conditions.is_empty());
    std::fs::remove_dir_all(&dir).ok();
}

#[tokio::test]
async fn import_is_replayable() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());

    let first = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );
    // One row of each kind, two mapped actions.
    assert!(
        first
            .iter()
            .all(|(kind, r)| r.inserted == r.total
                && r.total == if kind == "actions" { 2 } else { 1 })
    );

    let second = srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    assert!(matches!(second, ImportOutcome::UpToDate { .. }));

    let force = ImportOptions {
        force: true,
        ..Default::default()
    };
    let forced = reports(srd::import(&pool, &snap, force).await.unwrap());
    assert!(
        forced
            .values()
            .all(|r| r.unchanged == r.total && r.inserted == 0)
    );

    let cr: f64 =
        sqlx::query_scalar("SELECT challenge_rating::float8 FROM monsters WHERE slug = $1")
            .bind(&snap.monsters[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(cr, 0.125);
}

#[tokio::test]
async fn changed_entry_is_updated_and_keeps_its_id() {
    let pool = setup_pool().await;
    let mut snap = round_trip(&fixture());

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    let id_before: uuid::Uuid = sqlx::query_scalar("SELECT id FROM spells WHERE slug = $1")
        .bind(&snap.spells[0].slug)
        .fetch_one(&pool)
        .await
        .unwrap();

    snap.spells[0].data = json!({"damage_roll": "9d6"});
    let snap = round_trip(&snap);
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    assert_eq!(r["spells"].updated, 1);
    assert_eq!(r["monsters"].unchanged, 1);
    let id_after: uuid::Uuid = sqlx::query_scalar("SELECT id FROM spells WHERE slug = $1")
        .bind(&snap.spells[0].slug)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(id_before, id_after);
}

#[tokio::test]
async fn dry_run_writes_nothing() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());
    let dry = ImportOptions {
        dry_run: true,
        ..Default::default()
    };

    reports(srd::import(&pool, &snap, dry).await.unwrap());
    let last = srd::importer::last_checksum(&pool, &snap.manifest.document)
        .await
        .unwrap();
    assert!(last.is_none());
}

#[tokio::test]
async fn removed_entry_is_reported_stale() {
    let pool = setup_pool().await;
    let mut snap = round_trip(&fixture());

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    snap.monsters.clear();
    snap.actions
        .retain(|a| a.source_kind != rules::effect::SourceKind::Monster);
    let snap = round_trip(&snap);
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    assert_eq!(r["monsters"].stale, 1);
}

async fn level_rows(pool: &PgPool, class_slug: &str) -> Vec<(i16, i16, String)> {
    sqlx::query_as(
        r#"
        SELECT l.level, l.proficiency_bonus, l.features->0->>'name'
        FROM class_levels l JOIN classes c ON c.id = l.class_id
        WHERE c.slug = $1 ORDER BY l.level
        "#,
    )
    .bind(class_slug)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn class_levels_subclasses_and_backgrounds_are_imported() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    let rows = level_rows(&pool, &snap.classes[0].slug).await;
    assert_eq!(rows.len(), MAX_LEVEL as usize);
    assert_eq!(rows[4], (5, 3, "Feature 5".to_string()));

    let parent: String = sqlx::query_scalar(
        "SELECT c.slug FROM subclasses s JOIN classes c ON c.id = s.class_id WHERE s.slug = $1",
    )
    .bind(&snap.subclasses[0].slug)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(parent, snap.classes[0].slug);

    let (feat, gold): (String, i32) = sqlx::query_as(
        r#"
        SELECT data->>'feat', (data->'starting_equipment'->1->>'gold')::int
        FROM backgrounds WHERE slug = $1
        "#,
    )
    .bind(&snap.backgrounds[0].slug)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((feat.as_str(), gold), ("Savage Attacker", 50));

    let sizes: serde_json::Value =
        sqlx::query_scalar("SELECT data->'sizes' FROM species WHERE slug = $1")
            .bind(&snap.species[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(sizes, json!(["Medium", "Small"]));
}

#[tokio::test]
async fn changed_class_level_is_rewritten() {
    let pool = setup_pool().await;
    let mut snap = round_trip(&fixture());

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    snap.classes[0].levels[2].features = vec![feature("Fighter Subclass")];
    let snap = round_trip(&snap);
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    assert_eq!(r["classes"].updated, 1);
    assert_eq!(r["subclasses"].unchanged, 1);
    let rows = level_rows(&pool, &snap.classes[0].slug).await;
    assert_eq!(rows.len(), MAX_LEVEL as usize);
    assert_eq!(rows[2].2, "Fighter Subclass");
}

#[test]
fn unknown_equipment_item_is_rejected() {
    let mut snap = fixture();

    snap.backgrounds[0].data.starting_equipment[0].items[0].item_slug = Some("nope".into());
    let errors = snap.validate().unwrap_err();
    assert!(errors.iter().any(|e| e.contains("unknown item 'nope'")));
}

#[test]
fn subclass_with_unknown_class_is_rejected() {
    let mut snap = fixture();

    snap.subclasses[0].class_slug = "nope".into();
    assert!(snap.validate().is_err());
}

#[tokio::test]
async fn conditions_feats_and_rules_are_imported() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    for kind in ["conditions", "feats", "rules"] {
        assert_eq!(r[kind].inserted, 1, "{kind}");
    }
    let description: String =
        sqlx::query_scalar("SELECT description FROM conditions WHERE slug = $1")
            .bind(&snap.conditions[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(description, "Speed 0.");

    let (feat_type, prerequisite): (String, Option<String>) =
        sqlx::query_as("SELECT feat_type, prerequisite FROM feats WHERE slug = $1")
            .bind(&snap.feats[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((feat_type.as_str(), prerequisite), ("Origin", None));

    let (chapter, position): (String, i16) =
        sqlx::query_as("SELECT chapter, position FROM rules WHERE slug = $1")
            .bind(&snap.rules[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((chapter.as_str(), position), ("Combat", 1));
}

#[tokio::test]
async fn monster_and_item_columns_are_filled() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    let stats: (i32, i32, String, i32) = sqlx::query_as(
        "SELECT armor_class, hit_points, hit_dice, experience_points FROM monsters WHERE slug = $1",
    )
    .bind(&snap.monsters[0].slug)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stats, (10, 1, "1d4 - 1".to_string(), 25));

    let magic: (bool, bool) =
        sqlx::query_as("SELECT is_magic, requires_attunement FROM items WHERE slug = $1")
            .bind(&snap.items[0].slug)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(magic, (false, false));
}

async fn spell_classes(pool: &PgPool, spell_slug: &str) -> Vec<String> {
    sqlx::query_scalar(
        r#"
        SELECT c.slug FROM class_spells cs
        JOIN classes c ON c.id = cs.class_id
        JOIN spells s ON s.id = cs.spell_id
        WHERE s.slug = $1 ORDER BY c.slug
        "#,
    )
    .bind(spell_slug)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn spell_lists_follow_snapshot_changes() {
    let pool = setup_pool().await;
    let mut snap = round_trip(&fixture());
    let spell = snap.spells[0].slug.clone();

    srd::import(&pool, &snap, ImportOptions::default())
        .await
        .unwrap();
    assert_eq!(
        spell_classes(&pool, &spell).await,
        [snap.classes[0].slug.clone()]
    );

    snap.spells[0].classes.clear();
    snap.spells[0].concentration = true;
    let snap = round_trip(&snap);
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    assert_eq!(r["spells"].updated, 1);
    assert!(spell_classes(&pool, &spell).await.is_empty());
    let concentration: bool =
        sqlx::query_scalar("SELECT concentration FROM spells WHERE slug = $1")
            .bind(&spell)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(concentration);
}

#[test]
fn spell_with_unknown_class_is_rejected() {
    let mut snap = fixture();

    snap.spells[0].classes = vec!["nope".into()];
    let errors = snap.validate().unwrap_err();
    assert!(errors.iter().any(|e| e.contains("unknown class 'nope'")));
}

#[test]
fn background_with_unknown_feat_is_rejected() {
    let mut snap = fixture();

    snap.backgrounds[0].data.feat_slug = Some("nope".into());
    let errors = snap.validate().unwrap_err();
    assert!(errors.iter().any(|e| e.contains("unknown feat 'nope'")));
}

#[tokio::test]
async fn mapped_actions_are_imported() {
    let pool = setup_pool().await;
    let snap = round_trip(&fixture());
    let r = reports(
        srd::import(&pool, &snap, ImportOptions::default())
            .await
            .unwrap(),
    );

    assert_eq!(r["actions"].inserted, 2);
    let rows: Vec<(String, String, Option<serde_json::Value>)> = sqlx::query_as(
        "SELECT slug, coverage, action FROM srd_actions WHERE source_slug = ANY($1) ORDER BY slug",
    )
    .bind(vec![
        snap.spells[0].slug.clone(),
        snap.monsters[0].slug.clone(),
    ])
    .fetch_all(&pool)
    .await
    .unwrap();

    assert_eq!(rows.len(), 2);
    let (_, coverage, action) = rows
        .iter()
        .find(|(s, _, _)| s.starts_with("monster:"))
        .unwrap();
    assert_eq!((coverage.as_str(), action), ("manual", &None));
    let (_, coverage, action) = rows
        .iter()
        .find(|(s, _, _)| s.starts_with("spell:"))
        .unwrap();
    assert_eq!(coverage, "full");
    assert_eq!(
        action.as_ref().unwrap()["resolution"]["dc"],
        json!("@spell_dc")
    );
}

#[test]
fn action_of_unknown_source_is_rejected() {
    let mut snap = fixture();

    snap.actions[0].source_slug = "nope".into();
    let errors = snap.validate().unwrap_err();
    assert!(errors.iter().any(|e| e.contains("unknown source 'nope'")));
}
