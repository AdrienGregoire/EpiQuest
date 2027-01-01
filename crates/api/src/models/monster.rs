/*
 ** EPITECH PROJECT, 2026
 ** monster.rs
 ** File description:
 ** Monster model, read from the imported SRD bestiary
 */

use serde_json::Value;
use shared::{MonsterDetail, MonsterFilters, MonsterSummary};
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

// Macros rather than constants so the queries stay `&'static str` through `concat!`.
macro_rules! summary_columns {
    () => {
        "id, slug, name, challenge_rating::float8 AS challenge_rating, \
         size, monster_type, armor_class, hit_points, experience_points"
    };
}

// Every filter is optional: a NULL parameter disables its condition.
macro_rules! search_conditions {
    () => {
        "($1::text IS NULL OR name ILIKE '%' || $1 || '%')
         AND ($2::text IS NULL OR lower(monster_type) = lower($2))
         AND ($3::text IS NULL OR lower(size) = lower($3))
         AND ($4::float8 IS NULL OR challenge_rating >= $4::numeric)
         AND ($5::float8 IS NULL OR challenge_rating <= $5::numeric)"
    };
}

/// Validated bestiary filters, ready to be bound to the search query.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MonsterSearch {
    /// Name fragment, already escaped for `ILIKE`.
    pub name: Option<String>,
    pub monster_type: Option<String>,
    pub size: Option<String>,
    pub cr_min: Option<f64>,
    pub cr_max: Option<f64>,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Clone, FromRow)]
pub struct MonsterRow {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub challenge_rating: f64,
    pub size: String,
    pub monster_type: String,
    pub armor_class: i32,
    pub hit_points: i32,
    pub experience_points: i32,
}

impl From<MonsterRow> for MonsterSummary {
    fn from(row: MonsterRow) -> Self {
        MonsterSummary {
            id: row.id,
            slug: row.slug,
            name: row.name,
            challenge_rating: row.challenge_rating,
            size: row.size,
            monster_type: row.monster_type,
            armor_class: row.armor_class,
            hit_points: row.hit_points,
            experience_points: row.experience_points,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
struct MonsterDetailRow {
    #[sqlx(flatten)]
    summary: MonsterRow,
    hit_dice: String,
    source_document: Option<String>,
    data: Json<Value>,
}

/// Escapes the `ILIKE` wildcards so a search matches them literally.
pub fn escape_like(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

pub async fn search(
    pool: &PgPool,
    filters: &MonsterSearch,
) -> Result<(Vec<MonsterSummary>, i64), sqlx::Error> {
    let rows_sql = concat!(
        "SELECT ",
        summary_columns!(),
        " FROM monsters WHERE ",
        search_conditions!(),
        " ORDER BY challenge_rating, name LIMIT $6 OFFSET $7"
    );
    let count_sql = concat!("SELECT COUNT(*) FROM monsters WHERE ", search_conditions!());
    let rows = sqlx::query_as::<_, MonsterRow>(rows_sql)
        .bind(&filters.name)
        .bind(&filters.monster_type)
        .bind(&filters.size)
        .bind(filters.cr_min)
        .bind(filters.cr_max)
        .bind(filters.limit)
        .bind(filters.offset)
        .fetch_all(pool)
        .await?;
    let total: i64 = sqlx::query_scalar(count_sql)
        .bind(&filters.name)
        .bind(&filters.monster_type)
        .bind(&filters.size)
        .bind(filters.cr_min)
        .bind(filters.cr_max)
        .fetch_one(pool)
        .await?;

    Ok((rows.into_iter().map(Into::into).collect(), total))
}

pub async fn find_by_slug(pool: &PgPool, slug: &str) -> Result<Option<MonsterDetail>, sqlx::Error> {
    let sql = concat!(
        "SELECT ",
        summary_columns!(),
        ", hit_dice, source_document, data FROM monsters WHERE slug = $1"
    );
    let row = sqlx::query_as::<_, MonsterDetailRow>(sql)
        .bind(slug)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(|row| MonsterDetail {
        summary: row.summary.into(),
        hit_dice: row.hit_dice,
        source_document: row.source_document,
        data: row.data.0,
    }))
}

/// Monsters of the bestiary with one of the given slugs.
pub async fn find_by_slugs(
    pool: &PgPool,
    slugs: &[String],
) -> Result<Vec<MonsterRow>, sqlx::Error> {
    sqlx::query_as::<_, MonsterRow>(concat!(
        "SELECT ",
        summary_columns!(),
        " FROM monsters WHERE slug = ANY($1)"
    ))
    .bind(slugs)
    .fetch_all(pool)
    .await
}

/// Distinct types, sizes and challenge ratings found in the bestiary.
pub async fn filters(pool: &PgPool) -> Result<MonsterFilters, sqlx::Error> {
    let monster_types =
        sqlx::query_scalar("SELECT DISTINCT monster_type FROM monsters ORDER BY monster_type")
            .fetch_all(pool)
            .await?;
    let sizes = sqlx::query_scalar(
        "SELECT size FROM monsters GROUP BY size ORDER BY MIN(CASE lower(size)
             WHEN 'tiny' THEN 0 WHEN 'small' THEN 1 WHEN 'medium' THEN 2
             WHEN 'large' THEN 3 WHEN 'huge' THEN 4 WHEN 'gargantuan' THEN 5 ELSE 6 END), size",
    )
    .fetch_all(pool)
    .await?;
    let challenge_ratings =
        sqlx::query_scalar("SELECT DISTINCT challenge_rating::float8 FROM monsters ORDER BY 1")
            .fetch_all(pool)
            .await?;

    Ok(MonsterFilters {
        monster_types,
        sizes,
        challenge_ratings,
    })
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_like_keeps_plain_text() {
        assert_eq!(escape_like("Goblin Boss"), "Goblin Boss");
    }

    #[test]
    fn test_escape_like_escapes_wildcards() {
        assert_eq!(escape_like("50%_a\\b"), "50\\%\\_a\\\\b");
    }
}
