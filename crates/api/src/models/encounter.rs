/*
 ** EPITECH PROJECT, 2026
 ** encounter.rs
 ** File description:
 ** Encounter model: the monsters a GM prepares for a combat
 */

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgExecutor, PgPool, types::Json};
use uuid::Uuid;

/// One line of an encounter: a monster and how many of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterEntry {
    pub slug: String,
    pub count: u32,
}

/// What the `data` column of an encounter holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncounterData {
    #[serde(default)]
    pub monsters: Vec<EncounterEntry>,
    /// Levels the difficulty is computed for; empty means the campaign's characters.
    #[serde(default)]
    pub party_levels: Vec<u8>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Encounter {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub map_id: Option<Uuid>,
    pub name: String,
    pub status: String,
    pub data: Json<EncounterData>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Encounter {
    pub async fn create(
        pool: &PgPool,
        campaign_id: Uuid,
        name: &str,
        data: &EncounterData,
    ) -> Result<Encounter, sqlx::Error> {
        sqlx::query_as::<_, Encounter>(
            "INSERT INTO encounters (campaign_id, name, data) VALUES ($1, $2, $3)
             RETURNING id, campaign_id, map_id, name, status, data, created_at, updated_at",
        )
        .bind(campaign_id)
        .bind(name)
        .bind(Json(data))
        .fetch_one(pool)
        .await
    }

    pub async fn list(pool: &PgPool, campaign_id: Uuid) -> Result<Vec<Encounter>, sqlx::Error> {
        sqlx::query_as::<_, Encounter>(
            "SELECT id, campaign_id, map_id, name, status, data, created_at, updated_at
             FROM encounters WHERE campaign_id = $1 ORDER BY created_at",
        )
        .bind(campaign_id)
        .fetch_all(pool)
        .await
    }

    pub async fn find(
        pool: &PgPool,
        campaign_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Encounter>, sqlx::Error> {
        sqlx::query_as::<_, Encounter>(
            "SELECT id, campaign_id, map_id, name, status, data, created_at, updated_at
             FROM encounters WHERE campaign_id = $1 AND id = $2",
        )
        .bind(campaign_id)
        .bind(id)
        .fetch_optional(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        campaign_id: Uuid,
        id: Uuid,
        name: &str,
        data: &EncounterData,
    ) -> Result<Option<Encounter>, sqlx::Error> {
        sqlx::query_as::<_, Encounter>(
            "UPDATE encounters SET name = $3, data = $4, updated_at = NOW()
             WHERE campaign_id = $1 AND id = $2
             RETURNING id, campaign_id, map_id, name, status, data, created_at, updated_at",
        )
        .bind(campaign_id)
        .bind(id)
        .bind(name)
        .bind(Json(data))
        .fetch_optional(pool)
        .await
    }

    /// Records that the encounter was dropped on `map_id`.
    pub async fn mark_placed<'e, E: PgExecutor<'e>>(
        executor: E,
        id: Uuid,
        map_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "UPDATE encounters SET map_id = $2, status = 'placed', updated_at = NOW() WHERE id = $1",
        )
        .bind(id)
        .bind(map_id)
        .execute(executor)
        .await?;
        Ok(())
    }

    pub async fn delete(pool: &PgPool, campaign_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM encounters WHERE campaign_id = $1 AND id = $2")
            .bind(campaign_id)
            .bind(id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

/// Levels of the characters created in the campaign.
pub async fn campaign_party_levels(
    pool: &PgPool,
    campaign_id: Uuid,
) -> Result<Vec<u8>, sqlx::Error> {
    let levels: Vec<i16> = sqlx::query_scalar(
        "SELECT level FROM characters WHERE campaign_id = $1 ORDER BY created_at",
    )
    .bind(campaign_id)
    .fetch_all(pool)
    .await?;

    Ok(levels
        .into_iter()
        .map(|level| u8::try_from(level).unwrap_or(u8::MAX))
        .collect())
}
