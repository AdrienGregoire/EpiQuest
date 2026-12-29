/*
 ** EPITECH PROJECT, 2026
 ** fog.rs
 ** File description:
 ** fog of war model, stored in the `fog` layer of a map
 */

use serde::{Deserialize, Serialize};
use shared::FogRun;
use sqlx::{PgPool, Postgres, Transaction, types::Json};
use uuid::Uuid;

use crate::{fog::Fog, models::map::Map};

const LAYER_NAME: &str = "Fog of war";
const LAYER_Z_INDEX: i32 = 100;

#[derive(Debug, Default, Serialize, Deserialize)]
struct FogData {
    #[serde(default)]
    revealed: Vec<FogRun>,
}

pub struct FogLayer;

fn corrupted(error: crate::fog::FogError) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

fn decode(map: &Map, data: &FogData) -> Result<Fog, sqlx::Error> {
    Fog::from_runs(map.width, map.height, &data.revealed).map_err(corrupted)
}

impl FogLayer {
    /// The fog of a map. A map without a fog layer is fully hidden.
    pub async fn load(pool: &PgPool, map: &Map) -> Result<Fog, sqlx::Error> {
        let row = sqlx::query_as::<_, (Json<FogData>,)>(
            "SELECT data FROM map_layers WHERE map_id = $1 AND layer_type = 'fog'",
        )
        .bind(map.id)
        .fetch_optional(pool)
        .await?;

        match row {
            Some((data,)) => decode(map, &data.0),
            None => Fog::new(map.width, map.height).map_err(corrupted),
        }
    }

    /// Starts a change: creates the fog layer if needed, then locks it until
    /// the transaction ends, so two game masters revealing at once never
    /// overwrite each other. Commit the transaction after [`FogLayer::save`].
    pub async fn begin_edit(
        pool: &PgPool,
        map: &Map,
    ) -> Result<(Transaction<'static, Postgres>, Fog), sqlx::Error> {
        let mut tx = pool.begin().await?;

        sqlx::query(
            r#"
            INSERT INTO map_layers (map_id, name, layer_type, z_index, data)
            VALUES ($1, $2, 'fog', $3, '{"revealed": []}'::jsonb)
            ON CONFLICT (map_id) WHERE layer_type = 'fog' DO NOTHING
            "#,
        )
        .bind(map.id)
        .bind(LAYER_NAME)
        .bind(LAYER_Z_INDEX)
        .execute(&mut *tx)
        .await?;
        let (data,) = sqlx::query_as::<_, (Json<FogData>,)>(
            "SELECT data FROM map_layers WHERE map_id = $1 AND layer_type = 'fog' FOR UPDATE",
        )
        .bind(map.id)
        .fetch_one(&mut *tx)
        .await?;
        let fog = decode(map, &data.0)?;

        Ok((tx, fog))
    }

    pub async fn save(
        tx: &mut Transaction<'_, Postgres>,
        map_id: Uuid,
        fog: &Fog,
    ) -> Result<(), sqlx::Error> {
        let data = FogData {
            revealed: fog.runs(),
        };

        sqlx::query("UPDATE map_layers SET data = $2 WHERE map_id = $1 AND layer_type = 'fog'")
            .bind(map_id)
            .bind(Json(data))
            .execute(&mut **tx)
            .await?;
        Ok(())
    }
}
