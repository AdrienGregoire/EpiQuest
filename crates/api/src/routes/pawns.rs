/*
 ** EPITECH PROJECT, 2026
 ** pawns.rs
 ** File description:
 ** pawn handlers (game master only)
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use shared::{CreatePawnRequest, PawnResponse, UpdatePawnRequest};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    live,
    models::{layer::Layer, map::Map, pawn::Pawn},
    realtime::Hub,
    routes::maps::{find_map, validate_name},
};

const MAX_PAWN_SIZE: i16 = 4;

fn not_found() -> AppError {
    AppError::NotFound("Pawn not found".to_string())
}

fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| not_found())
}

/// A pawn covers a `size` x `size` square which must stay inside the map.
fn validate_placement(width: i32, height: i32, x: i32, y: i32, size: i16) -> Result<(), AppError> {
    if !(1..=MAX_PAWN_SIZE).contains(&size) {
        return Err(AppError::Validation(format!(
            "Size must be between 1 and {MAX_PAWN_SIZE}"
        )));
    }
    let size = i32::from(size);

    if x < 0 || y < 0 || x > width - size || y > height - size {
        return Err(AppError::Validation(
            "The pawn must stay inside the map".to_string(),
        ));
    }
    Ok(())
}

async fn check_pawn(pool: &PgPool, map: &Map, pawn: &Pawn) -> Result<(), AppError> {
    validate_placement(map.width, map.height, pawn.x, pawn.y, pawn.size)?;
    if let Some(layer_id) = pawn.layer_id
        && !Layer::exists(pool, map.id, layer_id).await?
    {
        return Err(AppError::Validation("Unknown layer".to_string()));
    }
    Ok(())
}

/// Live sync is best effort: the change is already saved, so a failure is only logged.
async fn announce(
    pool: &PgPool,
    hub: &Hub,
    map: &Map,
    before: Option<&Pawn>,
    after: Option<&Pawn>,
) {
    if let Err(err) = live::pawn_changed(pool, hub, map, before, after).await {
        tracing::warn!("live pawn event failed: {err}");
    }
}

pub async fn list_pawns(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<Vec<PawnResponse>>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let pawns = Pawn::list(&pool, map.id).await?;

    Ok(Json(pawns.into_iter().map(Into::into).collect()))
}

pub async fn create_pawn(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<CreatePawnRequest>,
) -> Result<(StatusCode, Json<PawnResponse>), AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let pawn = Pawn {
        id: Uuid::nil(),
        map_id: map.id,
        layer_id: payload.layer_id,
        name: validate_name(&payload.name)?,
        x: payload.x,
        y: payload.y,
        size: payload.size.unwrap_or(1),
        visible_to_players: payload.visible_to_players.unwrap_or(true),
    };

    check_pawn(&pool, &map, &pawn).await?;
    let pawn = Pawn::insert(&pool, &pawn).await?;

    announce(&pool, &hub, &map, None, Some(&pawn)).await;

    Ok((StatusCode::CREATED, Json(pawn.into())))
}

pub async fn update_pawn(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id, pawn_id)): Path<(String, String, String)>,
    Json(payload): Json<UpdatePawnRequest>,
) -> Result<Json<PawnResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let mut pawn = Pawn::find(&pool, map.id, parse_id(&pawn_id)?)
        .await?
        .ok_or_else(not_found)?;
    let before = pawn.clone();

    if let Some(name) = payload.name {
        pawn.name = validate_name(&name)?;
    }
    pawn.x = payload.x.unwrap_or(pawn.x);
    pawn.y = payload.y.unwrap_or(pawn.y);
    pawn.size = payload.size.unwrap_or(pawn.size);
    pawn.layer_id = payload.layer_id.or(pawn.layer_id);
    pawn.visible_to_players = payload
        .visible_to_players
        .unwrap_or(pawn.visible_to_players);
    check_pawn(&pool, &map, &pawn).await?;
    let saved = Pawn::save(&pool, &pawn).await?.ok_or_else(not_found)?;

    announce(&pool, &hub, &map, Some(&before), Some(&saved)).await;

    Ok(Json(saved.into()))
}

pub async fn delete_pawn(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id, pawn_id)): Path<(String, String, String)>,
) -> Result<StatusCode, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let id = parse_id(&pawn_id)?;
    let before = Pawn::find(&pool, map.id, id).await?.ok_or_else(not_found)?;

    if !Pawn::delete(&pool, map.id, id).await? {
        return Err(not_found());
    }
    announce(&pool, &hub, &map, Some(&before), None).await;
    Ok(StatusCode::NO_CONTENT)
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pawn_must_fit_in_the_map() {
        assert!(validate_placement(10, 8, 8, 6, 2).is_ok());
        assert!(validate_placement(10, 8, 9, 6, 2).is_err());
        assert!(validate_placement(10, 8, -1, 0, 1).is_err());
        assert!(validate_placement(10, 8, i32::MAX, 0, 1).is_err());
        assert!(validate_placement(10, 8, 0, 0, 0).is_err());
        assert!(validate_placement(10, 8, 0, 0, MAX_PAWN_SIZE + 1).is_err());
    }
}
