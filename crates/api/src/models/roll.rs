/*
 ** EPITECH PROJECT, 2026
 ** roll.rs
 ** File description:
 ** Roll model
 */

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool, types::Json};
use uuid::Uuid;

use dice::RollResult;
use shared::RollVisibility;

#[derive(Debug, Clone, FromRow)]
pub struct Roll {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub notation: String,
    pub result: Json<RollResult>,
    pub total: i32,
    pub visibility: String,
    pub created_at: DateTime<Utc>,
}

impl Roll {
    pub async fn create(
        pool: &PgPool,
        campaign_id: Uuid,
        user_id: Uuid,
        notation: &str,
        result: &RollResult,
        total: i64,
        visibility: RollVisibility,
    ) -> Result<Roll, sqlx::Error> {
        sqlx::query_as::<_, Roll>(
            r#"
            WITH inserted AS (
                INSERT INTO rolls (
                    campaign_id, user_id, formula, total,
                    roll_type, visibility, data
                )
                VALUES ($1, $2, $3, $4, 'manual', $5, $6)
                RETURNING
                    id, campaign_id, user_id, formula,
                    data, total, visibility, created_at
            )
            SELECT
                i.id, i.campaign_id, i.user_id, u.username,
                i.formula AS notation, i.data AS result,
                i.total, i.visibility, i.created_at
            FROM inserted i
            JOIN users u ON u.id = i.user_id
            "#,
        )
        .bind(campaign_id)
        .bind(user_id)
        .bind(notation)
        .bind(total as i32)
        .bind(visibility.as_str())
        .bind(Json(result))
        .fetch_one(pool)
        .await
    }

    pub async fn list_visible(
        pool: &PgPool,
        campaign_id: Uuid,
        viewer_id: Uuid,
        viewer_is_gm: bool,
        before: Option<Uuid>,
        limit: i64,
    ) -> Result<Vec<Roll>, sqlx::Error> {
        sqlx::query_as::<_, Roll>(
            r#"
            SELECT
                r.id, r.campaign_id, r.user_id, u.username,
                r.formula AS notation, r.data AS result,
                r.total, r.visibility, r.created_at
            FROM rolls r
            JOIN users u ON u.id = r.user_id
            WHERE r.campaign_id = $1
              AND (
                    $2
                    OR r.visibility = 'public'
                    OR (
                        r.user_id = $3
                        AND r.visibility IN ('private', 'hidden')
                    )
              )
              AND (
                    $4::uuid IS NULL
                    OR (r.created_at, r.id) < (
                        SELECT b.created_at, b.id
                        FROM rolls b
                        WHERE b.id = $4
                          AND b.campaign_id = $1
                    )
              )
            ORDER BY r.created_at DESC, r.id DESC
            LIMIT $5
            "#,
        )
        .bind(campaign_id)
        .bind(viewer_is_gm)
        .bind(viewer_id)
        .bind(before)
        .bind(limit)
        .fetch_all(pool)
        .await
    }
}
