/*
 ** EPITECH PROJECT, 2026
 ** background.rs
 ** File description:
 ** uploaded background image of a map
 */

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct MapBackground {
    pub map_id: Uuid,
    pub content_type: String,
    pub data: Vec<u8>,
}

impl MapBackground {
    pub async fn find(pool: &PgPool, map_id: Uuid) -> Result<Option<Self>, sqlx::Error> {
        sqlx::query_as::<_, Self>(
            "SELECT map_id, content_type, data FROM map_backgrounds WHERE map_id = $1",
        )
        .bind(map_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn save(
        pool: &PgPool,
        map_id: Uuid,
        url: &str,
        content_type: &str,
        size: (u32, u32),
        data: &[u8],
    ) -> Result<(), sqlx::Error> {
        let mut tx = pool.begin().await?;

        sqlx::query(
            "INSERT INTO map_backgrounds (map_id, content_type, width, height, data)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (map_id) DO UPDATE SET
                content_type = EXCLUDED.content_type, width = EXCLUDED.width,
                height = EXCLUDED.height, data = EXCLUDED.data, updated_at = NOW()",
        )
        .bind(map_id)
        .bind(content_type)
        .bind(i32::try_from(size.0).unwrap_or(i32::MAX))
        .bind(i32::try_from(size.1).unwrap_or(i32::MAX))
        .bind(data)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE maps SET background_url = $2, updated_at = NOW() WHERE id = $1")
            .bind(map_id)
            .bind(url)
            .execute(&mut *tx)
            .await?;
        tx.commit().await
    }

    pub async fn discard(pool: &PgPool, map_id: Uuid) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM map_backgrounds WHERE map_id = $1")
            .bind(map_id)
            .execute(pool)
            .await?;
        Ok(())
    }

    pub async fn remove(pool: &PgPool, map_id: Uuid, url: &str) -> Result<bool, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let removed = sqlx::query("DELETE FROM map_backgrounds WHERE map_id = $1")
            .bind(map_id)
            .execute(&mut *tx)
            .await?
            .rows_affected()
            > 0;

        sqlx::query(
            "UPDATE maps SET background_url = NULL, updated_at = NOW()
             WHERE id = $1 AND background_url = $2",
        )
        .bind(map_id)
        .bind(url)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(removed)
    }
}
