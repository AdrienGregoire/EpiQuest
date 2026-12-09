/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** importer.rs
 */

use crate::error::Result;
use crate::model::{
    Background, Class, Condition, Feat, Item, MappedAction, Monster, Rule, Snapshot, Species,
    Spell, Subclass,
};
use crate::snapshot::sha256_hex;
use serde::Serialize;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use std::collections::BTreeMap;

const IMPORT_LOCK_ID: i64 = 0x5352_4449_4d50;

#[derive(Debug, Clone, Copy, Default)]
pub struct ImportOptions {
    pub force: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct KindReport {
    pub total: usize,
    pub inserted: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub stale: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportOutcome {
    UpToDate {
        checksum: String,
    },
    Imported {
        reports: BTreeMap<String, KindReport>,
    },
    DryRun {
        reports: BTreeMap<String, KindReport>,
    },
}

fn row_hash<T: Serialize>(entry: &T) -> String {
    sha256_hex(&serde_json::to_vec(entry).expect("SRD entries are always serializable"))
}

fn count(report: &mut KindReport, outcome: Option<bool>) {
    report.total += 1;
    match outcome {
        Some(true) => report.inserted += 1,
        Some(false) => report.updated += 1,
        None => report.unchanged += 1,
    }
}

async fn stale(
    tx: &mut Transaction<'_, Postgres>,
    sql: &'static str,
    document: &str,
    slugs: Vec<String>,
) -> Result<i64> {
    Ok(sqlx::query_scalar(sql)
        .bind(document)
        .bind(slugs)
        .fetch_one(&mut **tx)
        .await?)
}

fn json<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).expect("SRD entries are always serializable")
}

async fn sync_class_levels(tx: &mut Transaction<'_, Postgres>, class: &Class) -> Result<()> {
    sqlx::query(
        "DELETE FROM class_levels WHERE class_id = (SELECT id FROM classes WHERE slug = $1)",
    )
    .bind(&class.slug)
    .execute(&mut **tx)
    .await?;
    for level in &class.levels {
        sqlx::query(
            r#"
            INSERT INTO class_levels (class_id, level, proficiency_bonus, spell_slots,
                                      columns, features)
            SELECT id, $2, $3, $4, $5, $6 FROM classes WHERE slug = $1
            "#,
        )
        .bind(&class.slug)
        .bind(level.level)
        .bind(level.proficiency_bonus)
        .bind(&level.spell_slots)
        .bind(json(&level.columns))
        .bind(json(&level.features))
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

async fn upsert_classes(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Class],
    force: bool,
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO classes (slug, name, hit_die, data, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, hit_die = EXCLUDED.hit_die, data = EXCLUDED.data,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE classes.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(row.hit_die)
        .bind(json(&row.data))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        if outcome.is_some() || force {
            sync_class_levels(tx, row).await?;
        }
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM classes WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_species(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Species],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO species (slug, name, speed, size, data, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, speed = EXCLUDED.speed, size = EXCLUDED.size,
                data = EXCLUDED.data, source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE species.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(row.speed)
        .bind(&row.size)
        .bind(json(&row.data))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM species WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_subclasses(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Subclass],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO subclasses (class_id, slug, name, data, source_document, content_hash)
            VALUES ((SELECT id FROM classes WHERE slug = $1), $2, $3, $4, $5, $6)
            ON CONFLICT (slug) DO UPDATE SET
                class_id = EXCLUDED.class_id, name = EXCLUDED.name, data = EXCLUDED.data,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE subclasses.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.class_slug)
        .bind(&row.slug)
        .bind(&row.name)
        .bind(json(&row.data))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM subclasses WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_backgrounds(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Background],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO backgrounds (slug, name, data, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, data = EXCLUDED.data,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE backgrounds.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(json(&row.data))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM backgrounds WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn sync_class_spells(tx: &mut Transaction<'_, Postgres>, spell: &Spell) -> Result<()> {
    sqlx::query(
        "DELETE FROM class_spells WHERE spell_id = (SELECT id FROM spells WHERE slug = $1)",
    )
    .bind(&spell.slug)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        r#"
        INSERT INTO class_spells (class_id, spell_id)
        SELECT c.id, s.id FROM classes c, spells s
        WHERE c.slug = ANY($1) AND s.slug = $2
        "#,
    )
    .bind(&spell.classes)
    .bind(&spell.slug)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn upsert_spells(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Spell],
    force: bool,
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO spells (slug, name, level, school, casting_time, range, duration,
                                components, concentration, ritual, data,
                                source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, level = EXCLUDED.level, school = EXCLUDED.school,
                casting_time = EXCLUDED.casting_time, range = EXCLUDED.range,
                duration = EXCLUDED.duration, components = EXCLUDED.components,
                concentration = EXCLUDED.concentration, ritual = EXCLUDED.ritual,
                data = EXCLUDED.data, source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE spells.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(row.level)
        .bind(&row.school)
        .bind(&row.casting_time)
        .bind(&row.range)
        .bind(&row.duration)
        .bind(&row.components)
        .bind(row.concentration)
        .bind(row.ritual)
        .bind(&row.data)
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        if outcome.is_some() || force {
            sync_class_spells(tx, row).await?;
        }
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM spells WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_items(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Item],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO items (slug, name, item_type, rarity, is_magic, requires_attunement,
                               data, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, item_type = EXCLUDED.item_type,
                rarity = EXCLUDED.rarity, is_magic = EXCLUDED.is_magic,
                requires_attunement = EXCLUDED.requires_attunement, data = EXCLUDED.data,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE items.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(&row.item_type)
        .bind(&row.rarity)
        .bind(row.is_magic)
        .bind(row.requires_attunement)
        .bind(&row.data)
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM items WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_monsters(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Monster],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO monsters (slug, name, challenge_rating, size, monster_type,
                                  armor_class, hit_points, hit_dice, experience_points,
                                  data, source_document, content_hash)
            VALUES ($1, $2, $3::float8::numeric, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, challenge_rating = EXCLUDED.challenge_rating,
                size = EXCLUDED.size, monster_type = EXCLUDED.monster_type,
                armor_class = EXCLUDED.armor_class, hit_points = EXCLUDED.hit_points,
                hit_dice = EXCLUDED.hit_dice, experience_points = EXCLUDED.experience_points,
                data = EXCLUDED.data, source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE monsters.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(row.challenge_rating)
        .bind(&row.size)
        .bind(&row.monster_type)
        .bind(row.armor_class)
        .bind(row.hit_points)
        .bind(&row.hit_dice)
        .bind(row.experience_points)
        .bind(&row.data)
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM monsters WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_conditions(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Condition],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO conditions (slug, name, description, data, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, description = EXCLUDED.description,
                data = EXCLUDED.data, source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE conditions.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(&row.description)
        .bind(&row.data)
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM conditions WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_feats(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Feat],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO feats (slug, name, feat_type, prerequisite, data,
                               source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (slug) DO UPDATE SET
                name = EXCLUDED.name, feat_type = EXCLUDED.feat_type,
                prerequisite = EXCLUDED.prerequisite, data = EXCLUDED.data,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE feats.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.name)
        .bind(&row.feat_type)
        .bind(&row.prerequisite)
        .bind(json(&row.data))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM feats WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

/// Must run after spells, items and monsters: actions point to them by slug.
async fn upsert_actions(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[MappedAction],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO srd_actions (slug, source_kind, source_slug, name, coverage, action,
                                     notes, source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (slug) DO UPDATE SET
                source_kind = EXCLUDED.source_kind, source_slug = EXCLUDED.source_slug,
                name = EXCLUDED.name, coverage = EXCLUDED.coverage, action = EXCLUDED.action,
                notes = EXCLUDED.notes, source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE srd_actions.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(
            json(&row.source_kind)
                .as_str()
                .unwrap_or_default()
                .to_string(),
        )
        .bind(&row.source_slug)
        .bind(&row.name)
        .bind(json(&row.coverage).as_str().unwrap_or_default().to_string())
        .bind(row.action.as_ref().map(json))
        .bind(json(&row.notes))
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM srd_actions WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

async fn upsert_rules(
    tx: &mut Transaction<'_, Postgres>,
    doc: &str,
    rows: &[Rule],
) -> Result<KindReport> {
    let mut report = KindReport::default();

    for row in rows {
        let outcome: Option<bool> = sqlx::query_scalar(
            r#"
            INSERT INTO rules (slug, chapter_slug, chapter, position, name, description,
                               source_document, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (slug) DO UPDATE SET
                chapter_slug = EXCLUDED.chapter_slug, chapter = EXCLUDED.chapter,
                position = EXCLUDED.position, name = EXCLUDED.name,
                description = EXCLUDED.description,
                source_document = EXCLUDED.source_document,
                content_hash = EXCLUDED.content_hash, updated_at = NOW()
            WHERE rules.content_hash IS DISTINCT FROM EXCLUDED.content_hash
            RETURNING (xmax = 0)
            "#,
        )
        .bind(&row.slug)
        .bind(&row.chapter_slug)
        .bind(&row.chapter)
        .bind(row.position)
        .bind(&row.name)
        .bind(&row.description)
        .bind(doc)
        .bind(row_hash(row))
        .fetch_optional(&mut **tx)
        .await?;
        count(&mut report, outcome);
    }
    report.stale = stale(
        tx,
        "SELECT COUNT(*) FROM rules WHERE source_document = $1 AND slug <> ALL($2)",
        doc,
        rows.iter().map(|r| r.slug.clone()).collect(),
    )
    .await?;
    Ok(report)
}

pub async fn last_checksum(pool: &PgPool, document: &str) -> Result<Option<String>> {
    Ok(sqlx::query_scalar(
        "SELECT checksum FROM srd_imports WHERE document = $1 ORDER BY imported_at DESC LIMIT 1",
    )
    .bind(document)
    .fetch_optional(pool)
    .await?)
}

pub async fn import(
    pool: &PgPool,
    snapshot: &Snapshot,
    options: ImportOptions,
) -> Result<ImportOutcome> {
    let manifest = &snapshot.manifest;
    let doc = manifest.document.as_str();
    let mut tx = pool.begin().await?;

    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(IMPORT_LOCK_ID)
        .execute(&mut *tx)
        .await?;
    let last: Option<String> = sqlx::query_scalar(
        "SELECT checksum FROM srd_imports WHERE document = $1 ORDER BY imported_at DESC LIMIT 1",
    )
    .bind(doc)
    .fetch_optional(&mut *tx)
    .await?;

    if !options.force && last.as_deref() == Some(manifest.checksum.as_str()) {
        tx.rollback().await?;
        return Ok(ImportOutcome::UpToDate {
            checksum: manifest.checksum.clone(),
        });
    }
    let mut reports = BTreeMap::new();

    reports.insert(
        "classes".into(),
        upsert_classes(&mut tx, doc, &snapshot.classes, options.force).await?,
    );
    reports.insert(
        "subclasses".into(),
        upsert_subclasses(&mut tx, doc, &snapshot.subclasses).await?,
    );
    reports.insert(
        "feats".into(),
        upsert_feats(&mut tx, doc, &snapshot.feats).await?,
    );
    reports.insert(
        "backgrounds".into(),
        upsert_backgrounds(&mut tx, doc, &snapshot.backgrounds).await?,
    );
    reports.insert(
        "species".into(),
        upsert_species(&mut tx, doc, &snapshot.species).await?,
    );
    reports.insert(
        "spells".into(),
        upsert_spells(&mut tx, doc, &snapshot.spells, options.force).await?,
    );
    reports.insert(
        "items".into(),
        upsert_items(&mut tx, doc, &snapshot.items).await?,
    );
    reports.insert(
        "monsters".into(),
        upsert_monsters(&mut tx, doc, &snapshot.monsters).await?,
    );
    reports.insert(
        "conditions".into(),
        upsert_conditions(&mut tx, doc, &snapshot.conditions).await?,
    );
    reports.insert(
        "rules".into(),
        upsert_rules(&mut tx, doc, &snapshot.rules).await?,
    );
    reports.insert(
        "actions".into(),
        upsert_actions(&mut tx, doc, &snapshot.actions).await?,
    );
    if options.dry_run {
        tx.rollback().await?;
        return Ok(ImportOutcome::DryRun { reports });
    }
    sqlx::query(
        r#"
        INSERT INTO srd_imports (document, format_version, checksum, source, counts)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(doc)
    .bind(manifest.format_version as i32)
    .bind(&manifest.checksum)
    .bind(&manifest.source)
    .bind(serde_json::to_value(&reports).expect("reports are serializable"))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(ImportOutcome::Imported { reports })
}
