/*
 ** EPITECH PROJECT, 2026
 ** layer.rs
 ** File description:
 ** map layer model
 */

use shared::LayerResponse;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

/// Type of the layers managed by the editor. The `fog` layer is never exposed here.
const EDITOR_LAYER: &str = "tokens";

#[derive(Debug, Clone, FromRow)]
pub struct Layer {
    pub id: Uuid,
    pub map_id: Uuid,
    pub name: String,
    pub z_index: i32,
    pub visible: bool,
}

impl Layer {
    pub async fn list(pool: &PgPool, map_id: Uuid) -> Result<Vec<Layer>, sqlx::Error> {
        sqlx::query_as::<_, Layer>(
            "SELECT id, map_id, name, z_index, visible FROM map_layers
             WHERE map_id = $1 AND layer_type = $2 ORDER BY z_index, created_at",
        )
        .bind(map_id)
        .bind(EDITOR_LAYER)
        .fetch_all(pool)
        .await
    }

    pub async fn create(
        pool: &PgPool,
        map_id: Uuid,
        name: &str,
        z_index: Option<i32>,
    ) -> Result<Layer, sqlx::Error> {
        sqlx::query_as::<_, Layer>(
            "INSERT INTO map_layers (map_id, name, layer_type, z_index)
             VALUES ($1, $2, $3, COALESCE($4, (SELECT COALESCE(MAX(z_index) + 1, 0)
                 FROM map_layers WHERE map_id = $1 AND layer_type = $3)))
             RETURNING id, map_id, name, z_index, visible",
        )
        .bind(map_id)
        .bind(name)
        .bind(EDITOR_LAYER)
        .bind(z_index)
        .fetch_one(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        map_id: Uuid,
        id: Uuid,
        name: Option<&str>,
        z_index: Option<i32>,
        visible: Option<bool>,
    ) -> Result<Option<Layer>, sqlx::Error> {
        sqlx::query_as::<_, Layer>(
            "UPDATE map_layers SET name = COALESCE($4, name),
                 z_index = COALESCE($5, z_index), visible = COALESCE($6, visible)
             WHERE id = $1 AND map_id = $2 AND layer_type = $3
             RETURNING id, map_id, name, z_index, visible",
        )
        .bind(id)
        .bind(map_id)
        .bind(EDITOR_LAYER)
        .bind(name)
        .bind(z_index)
        .bind(visible)
        .fetch_optional(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, map_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result =
            sqlx::query("DELETE FROM map_layers WHERE id = $1 AND map_id = $2 AND layer_type = $3")
                .bind(id)
                .bind(map_id)
                .bind(EDITOR_LAYER)
                .execute(pool)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn exists(pool: &PgPool, map_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        Ok(Self::list(pool, map_id).await?.iter().any(|l| l.id == id))
    }
}

impl From<Layer> for LayerResponse {
    fn from(l: Layer) -> Self {
        Self {
            id: l.id,
            map_id: l.map_id,
            name: l.name,
            z_index: l.z_index,
            visible: l.visible,
        }
    }
}
