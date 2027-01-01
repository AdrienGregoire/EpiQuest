/*
 ** EPITECH PROJECT, 2026
 ** note.rs
 ** File description:
 ** Campaign note model: private GM notes, NPCs, places and quests
 */

use chrono::{DateTime, Utc};
use serde_json::Value;
use shared::{NoteKind, NoteRef, NoteSummary};
use sqlx::{FromRow, PgExecutor, PgPool, Postgres, Transaction, types::Json};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct Note {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub data: Json<Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Validated content of a note, ready to be written.
#[derive(Debug, Clone, PartialEq)]
pub struct NoteFields {
    pub kind: NoteKind,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub data: Value,
}

/// Validated list filters; the name fragment is already escaped for `ILIKE`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NoteFilters {
    pub kind: Option<NoteKind>,
    pub text: Option<String>,
    pub tag: Option<String>,
    pub status: Option<String>,
}

#[derive(FromRow)]
struct RefRow {
    id: Uuid,
    kind: String,
    title: String,
}

#[derive(FromRow)]
struct SummaryRow {
    id: Uuid,
    kind: String,
    title: String,
    tags: Vec<String>,
    data: Json<Value>,
    updated_at: DateTime<Utc>,
}

/// The database only holds the kinds of the CHECK constraint, so parsing cannot fail there.
fn kind(raw: &str) -> NoteKind {
    raw.parse().unwrap_or(NoteKind::Note)
}

impl From<RefRow> for NoteRef {
    fn from(row: RefRow) -> Self {
        NoteRef {
            id: row.id,
            kind: kind(&row.kind),
            title: row.title,
        }
    }
}

impl Note {
    pub fn kind(&self) -> NoteKind {
        kind(&self.kind)
    }

    pub async fn create<'e, E: PgExecutor<'e>>(
        executor: E,
        campaign_id: Uuid,
        fields: &NoteFields,
    ) -> Result<Note, sqlx::Error> {
        sqlx::query_as::<_, Note>(
            "INSERT INTO campaign_notes (campaign_id, kind, title, body, tags, data)
             VALUES ($1, $2, $3, $4, $5, $6)
             RETURNING id, campaign_id, kind, title, body, tags, data, created_at, updated_at",
        )
        .bind(campaign_id)
        .bind(fields.kind.as_str())
        .bind(&fields.title)
        .bind(&fields.body)
        .bind(&fields.tags)
        .bind(Json(&fields.data))
        .fetch_one(executor)
        .await
    }

    pub async fn find(
        pool: &PgPool,
        campaign_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Note>, sqlx::Error> {
        sqlx::query_as::<_, Note>(
            "SELECT id, campaign_id, kind, title, body, tags, data, created_at, updated_at
             FROM campaign_notes WHERE campaign_id = $1 AND id = $2",
        )
        .bind(campaign_id)
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    pub async fn update<'e, E: PgExecutor<'e>>(
        executor: E,
        campaign_id: Uuid,
        id: Uuid,
        fields: &NoteFields,
    ) -> Result<Option<Note>, sqlx::Error> {
        sqlx::query_as::<_, Note>(
            "UPDATE campaign_notes SET title = $3, body = $4, tags = $5, data = $6,
                 updated_at = NOW()
             WHERE campaign_id = $1 AND id = $2
             RETURNING id, campaign_id, kind, title, body, tags, data, created_at, updated_at",
        )
        .bind(campaign_id)
        .bind(id)
        .bind(&fields.title)
        .bind(&fields.body)
        .bind(&fields.tags)
        .bind(Json(&fields.data))
        .fetch_optional(executor)
        .await
    }

    pub async fn delete(pool: &PgPool, campaign_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM campaign_notes WHERE campaign_id = $1 AND id = $2")
            .bind(campaign_id)
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

/// Notes of the campaign matching the filters, most recently changed first.
pub async fn list(
    pool: &PgPool,
    campaign_id: Uuid,
    filters: &NoteFilters,
) -> Result<Vec<NoteSummary>, sqlx::Error> {
    let rows = sqlx::query_as::<_, SummaryRow>(
        "SELECT id, kind, title, tags, data, updated_at FROM campaign_notes
         WHERE campaign_id = $1
           AND ($2::text IS NULL OR kind = $2)
           AND ($3::text IS NULL OR title ILIKE '%' || $3 || '%' OR body ILIKE '%' || $3 || '%')
           AND ($4::text IS NULL OR $4 = ANY(tags))
           AND ($5::text IS NULL OR (kind = 'quest' AND data->>'status' = $5))
         ORDER BY updated_at DESC, title",
    )
    .bind(campaign_id)
    .bind(filters.kind.map(NoteKind::as_str))
    .bind(&filters.text)
    .bind(&filters.tag)
    .bind(&filters.status)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| NoteSummary {
            id: row.id,
            kind: kind(&row.kind),
            title: row.title,
            tags: row.tags,
            data: row.data.0,
            updated_at: row.updated_at,
        })
        .collect())
}

/// How many of `ids` are notes of the campaign.
pub async fn count_in_campaign(
    pool: &PgPool,
    campaign_id: Uuid,
    ids: &[Uuid],
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM campaign_notes WHERE campaign_id = $1 AND id = ANY($2)",
    )
    .bind(campaign_id)
    .bind(ids)
    .fetch_one(pool)
    .await
}

/// Replaces the records `note_id` points to.
pub async fn set_links(
    tx: &mut Transaction<'_, Postgres>,
    note_id: Uuid,
    links: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM campaign_note_links WHERE note_id = $1")
        .bind(note_id)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO campaign_note_links (note_id, linked_id)
         SELECT $1, unnest($2::uuid[]) ON CONFLICT DO NOTHING",
    )
    .bind(note_id)
    .bind(links)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Records `note_id` points to, and records pointing to it.
pub async fn links_of(
    pool: &PgPool,
    note_id: Uuid,
) -> Result<(Vec<NoteRef>, Vec<NoteRef>), sqlx::Error> {
    let links = sqlx::query_as::<_, RefRow>(
        "SELECT n.id, n.kind, n.title FROM campaign_note_links l
         JOIN campaign_notes n ON n.id = l.linked_id
         WHERE l.note_id = $1 ORDER BY n.title",
    )
    .bind(note_id)
    .fetch_all(pool)
    .await?;
    let linked_from = sqlx::query_as::<_, RefRow>(
        "SELECT n.id, n.kind, n.title FROM campaign_note_links l
         JOIN campaign_notes n ON n.id = l.note_id
         WHERE l.linked_id = $1 ORDER BY n.title",
    )
    .bind(note_id)
    .fetch_all(pool)
    .await?;

    Ok((
        links.into_iter().map(Into::into).collect(),
        linked_from.into_iter().map(Into::into).collect(),
    ))
}
