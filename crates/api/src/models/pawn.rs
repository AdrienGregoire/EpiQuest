/*
 ** EPITECH PROJECT, 2026
 ** pawn.rs
 ** File description:
 ** pawn model
 */

use shared::PawnResponse;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct Pawn {
    pub id: Uuid,
    pub map_id: Uuid,
    pub layer_id: Option<Uuid>,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub size: i16,
    pub visible_to_players: bool,
}

impl Pawn {
    pub async fn list(pool: &PgPool, map_id: Uuid) -> Result<Vec<Pawn>, sqlx::Error> {
        sqlx::query_as::<_, Pawn>(
            "SELECT id, map_id, layer_id, name, x, y, size, visible_to_players
             FROM pawns WHERE map_id = $1 ORDER BY created_at",
        )
        .bind(map_id)
        .fetch_all(pool)
        .await
    }

    pub async fn find(pool: &PgPool, map_id: Uuid, id: Uuid) -> Result<Option<Pawn>, sqlx::Error> {
        sqlx::query_as::<_, Pawn>(
            "SELECT id, map_id, layer_id, name, x, y, size, visible_to_players
             FROM pawns WHERE id = $1 AND map_id = $2",
        )
        .bind(id)
        .bind(map_id)
        .fetch_optional(pool)
        .await
    }

    /// Inserts the pawn (its `id` is ignored) and returns the stored row.
    pub async fn insert(pool: &PgPool, p: &Pawn) -> Result<Pawn, sqlx::Error> {
        sqlx::query_as::<_, Pawn>(
            "INSERT INTO pawns (map_id, layer_id, name, x, y, size, visible_to_players)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             RETURNING id, map_id, layer_id, name, x, y, size, visible_to_players",
        )
        .bind(p.map_id)
        .bind(p.layer_id)
        .bind(&p.name)
        .bind(p.x)
        .bind(p.y)
        .bind(p.size)
        .bind(p.visible_to_players)
        .fetch_one(pool)
        .await
    }

    /// Inserts a pawn standing for a bestiary monster and returns the stored row.
    pub async fn insert_monster<'e, E: PgExecutor<'e>>(
        executor: E,
        p: &Pawn,
        monster_id: Uuid,
    ) -> Result<Pawn, sqlx::Error> {
        sqlx::query_as::<_, Pawn>(
            "INSERT INTO pawns (map_id, layer_id, monster_id, name, x, y, size, visible_to_players)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
             RETURNING id, map_id, layer_id, name, x, y, size, visible_to_players",
        )
        .bind(p.map_id)
        .bind(p.layer_id)
        .bind(monster_id)
        .bind(&p.name)
        .bind(p.x)
        .bind(p.y)
        .bind(p.size)
        .bind(p.visible_to_players)
        .fetch_one(executor)
        .await
    }

    pub async fn save(pool: &PgPool, p: &Pawn) -> Result<Option<Pawn>, sqlx::Error> {
        sqlx::query_as::<_, Pawn>(
            "UPDATE pawns SET layer_id = $3, name = $4, x = $5, y = $6, size = $7,
                 visible_to_players = $8, updated_at = NOW()
             WHERE id = $1 AND map_id = $2
             RETURNING id, map_id, layer_id, name, x, y, size, visible_to_players",
        )
        .bind(p.id)
        .bind(p.map_id)
        .bind(p.layer_id)
        .bind(&p.name)
        .bind(p.x)
        .bind(p.y)
        .bind(p.size)
        .bind(p.visible_to_players)
        .fetch_optional(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, map_id: Uuid, id: Uuid) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM pawns WHERE id = $1 AND map_id = $2")
            .bind(id)
            .bind(map_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

impl From<Pawn> for PawnResponse {
    fn from(p: Pawn) -> Self {
        Self {
            id: p.id,
            map_id: p.map_id,
            layer_id: p.layer_id,
            name: p.name,
            x: p.x,
            y: p.y,
            size: p.size,
            visible_to_players: p.visible_to_players,
        }
    }
}
