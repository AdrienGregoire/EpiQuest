/*
 ** EPITECH PROJECT, 2026
 ** map.rs
 ** File description:
 ** map model
 */

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use shared::{MapCellEntry, MapEdgeEntry, MapResponse, MapSummary};
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use crate::grid::{GridError, MapGrid};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MapData {
    #[serde(default)]
    pub cells: Vec<MapCellEntry>,
    #[serde(default)]
    pub walls: Vec<MapEdgeEntry>,
}

#[derive(Debug, Clone, FromRow)]
pub struct Map {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub grid_size: i32,
    pub background_url: Option<String>,
    pub data: Json<MapData>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Map {
    pub async fn create(
        pool: &PgPool,
        campaign_id: Uuid,
        name: &str,
        width: i32,
        height: i32,
        grid_size: i32,
        background_url: Option<&str>,
    ) -> Result<Map, sqlx::Error> {
        sqlx::query_as::<_, Map>(
            r#"
            INSERT INTO maps (campaign_id, name, width, height, grid_size, background_url)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, campaign_id, name, width, height, grid_size, background_url,
                      data, created_at, updated_at
            "#,
        )
        .bind(campaign_id)
        .bind(name)
        .bind(width)
        .bind(height)
        .bind(grid_size)
        .bind(background_url)
        .fetch_one(pool)
        .await
    }

    pub async fn find_in_campaign(
        pool: &PgPool,
        campaign_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Map>, sqlx::Error> {
        sqlx::query_as::<_, Map>(
            r#"
            SELECT id, campaign_id, name, width, height, grid_size, background_url,
                   data, created_at, updated_at
            FROM maps
            WHERE id = $1 AND campaign_id = $2
            "#,
        )
        .bind(id)
        .bind(campaign_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn list_by_campaign(
        pool: &PgPool,
        campaign_id: Uuid,
    ) -> Result<Vec<Map>, sqlx::Error> {
        sqlx::query_as::<_, Map>(
            r#"
            SELECT id, campaign_id, name, width, height, grid_size, background_url,
                   data, created_at, updated_at
            FROM maps
            WHERE campaign_id = $1
            ORDER BY created_at
            "#,
        )
        .bind(campaign_id)
        .fetch_all(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        campaign_id: Uuid,
        id: Uuid,
        name: Option<&str>,
        background_url: Option<&str>,
        cells: Option<&[MapCellEntry]>,
        walls: Option<&[MapEdgeEntry]>,
    ) -> Result<Option<Map>, sqlx::Error> {
        sqlx::query_as::<_, Map>(
            r#"
            UPDATE maps
            SET name = COALESCE($3::text, name),
                background_url = CASE
                    WHEN $4::text IS NULL THEN background_url
                    WHEN $4::text = '' THEN NULL
                    ELSE $4::text
                END,
                data = CASE
                    WHEN $5::jsonb IS NOT NULL AND $6::jsonb IS NOT NULL
                        THEN jsonb_set(jsonb_set(data, '{cells}', $5::jsonb), '{walls}', $6::jsonb)
                    WHEN $5::jsonb IS NOT NULL THEN jsonb_set(data, '{cells}', $5::jsonb)
                    WHEN $6::jsonb IS NOT NULL THEN jsonb_set(data, '{walls}', $6::jsonb)
                    ELSE data
                END,
                updated_at = NOW()
            WHERE id = $1 AND campaign_id = $2
            RETURNING id, campaign_id, name, width, height, grid_size, background_url,
                      data, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(campaign_id)
        .bind(name)
        .bind(background_url)
        .bind(cells.map(Json))
        .bind(walls.map(Json))
        .fetch_optional(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, campaign_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM maps WHERE id = $1 AND campaign_id = $2")
            .bind(id)
            .bind(campaign_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub fn grid(&self) -> Result<MapGrid, GridError> {
        MapGrid::from_map_data(
            self.width,
            self.height,
            self.grid_size,
            &self.data.0.cells,
            &self.data.0.walls,
        )
    }
}

impl From<Map> for MapSummary {
    fn from(map: Map) -> Self {
        Self {
            id: map.id,
            campaign_id: map.campaign_id,
            name: map.name,
            width: map.width,
            height: map.height,
            grid_size: map.grid_size,
            background_url: map.background_url,
            created_at: map.created_at,
            updated_at: map.updated_at,
        }
    }
}

impl From<Map> for MapResponse {
    fn from(map: Map) -> Self {
        Self {
            id: map.id,
            campaign_id: map.campaign_id,
            name: map.name,
            width: map.width,
            height: map.height,
            grid_size: map.grid_size,
            background_url: map.background_url,
            cells: map.data.0.cells,
            walls: map.data.0.walls,
            created_at: map.created_at,
            updated_at: map.updated_at,
        }
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;
    use shared::MapCell;

    fn map_with(data: serde_json::Value) -> Map {
        Map {
            id: Uuid::new_v4(),
            campaign_id: Uuid::new_v4(),
            name: "Dungeon".to_string(),
            width: 4,
            height: 3,
            grid_size: 70,
            background_url: None,
            data: Json(serde_json::from_value(data).unwrap()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_empty_data_is_an_empty_grid() {
        let map = map_with(serde_json::json!({}));

        assert!(map.grid().unwrap().to_entries().is_empty());
    }

    #[test]
    fn test_unknown_keys_in_data_are_ignored() {
        let map = map_with(serde_json::json!({
            "cells": [{ "x": 1, "y": 1, "blocks_sight": true }],
            "future_property": [[0, 0, "E"]]
        }));
        let cell = map.grid().unwrap().cell(crate::grid::Point { x: 1, y: 1 });

        assert_eq!(
            cell,
            Some(MapCell {
                blocks_sight: true,
                ..MapCell::default()
            })
        );
        assert!(map.data.0.walls.is_empty());
    }

    #[test]
    fn test_out_of_bounds_cell_in_data_is_an_error() {
        let map = map_with(serde_json::json!({ "cells": [{ "x": 9, "y": 9 }] }));

        assert!(map.grid().is_err());
    }
}
