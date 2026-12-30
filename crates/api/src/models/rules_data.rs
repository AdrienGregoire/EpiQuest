/*
 ** EPITECH PROJECT, 2026
 ** rules_data.rs
 ** File description:
 ** rules engine data loaded from the imported SRD
 */

use rules::{
    RulesData,
    creation::load::{SrdSource, load},
    stats::FeatureRules,
};
use serde_json::Value;
use sqlx::{PgPool, types::Json};

async fn rows(pool: &PgPool, sql: &'static str) -> Result<Value, sqlx::Error> {
    let value: Json<Value> = sqlx::query_scalar(sql).fetch_one(pool).await?;

    Ok(value.0)
}

/// Rebuilds the JSON shape of the SRD snapshot from the tables filled by the importer.
pub async fn load_rules(pool: &PgPool) -> Result<RulesData, sqlx::Error> {
    let classes = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', c.slug, 'name', c.name, 'hit_die', c.hit_die, 'data', c.data,
        'levels', (SELECT COALESCE(jsonb_agg(jsonb_build_object('level', l.level,
            'columns', l.columns, 'features', l.features)), '[]'::jsonb)
            FROM class_levels l WHERE l.class_id = c.id)) ORDER BY c.name), '[]'::jsonb)
        FROM classes c",
    )
    .await?;
    let species = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', slug, 'name', name, 'speed', speed, 'data', data) ORDER BY name), '[]'::jsonb)
        FROM species",
    )
    .await?;
    let backgrounds = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', slug, 'name', name, 'data', data) ORDER BY name), '[]'::jsonb)
        FROM backgrounds",
    )
    .await?;
    let feats = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', slug, 'name', name, 'feat_type', feat_type, 'data', data) ORDER BY name),
        '[]'::jsonb) FROM feats",
    )
    .await?;
    let items = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', slug, 'name', name, 'item_type', item_type, 'is_magic', is_magic,
        'data', data) ORDER BY name), '[]'::jsonb) FROM items WHERE NOT is_magic",
    )
    .await?;
    let spells = rows(
        pool,
        "SELECT COALESCE(jsonb_agg(jsonb_build_object(
        'slug', s.slug, 'level', s.level,
        'classes', (SELECT COALESCE(jsonb_agg(c.slug), '[]'::jsonb) FROM class_spells cs
            JOIN classes c ON c.id = cs.class_id WHERE cs.spell_id = s.id)) ORDER BY s.name),
        '[]'::jsonb) FROM spells s WHERE s.level <= 1",
    )
    .await?;
    let source = SrdSource {
        classes: &classes,
        species: &species,
        backgrounds: &backgrounds,
        feats: &feats,
        items: &items,
        spells: &spells,
    };

    load(source, FeatureRules::srd_2024()).map_err(|e| sqlx::Error::Decode(e.into()))
}
