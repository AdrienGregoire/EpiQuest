/*
 ** EPITECH PROJECT, 2026
 ** player_view.rs
 ** File description:
 ** player view projection: what the players' screen may receive
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
};
use shared::PlayerMapView;
use sqlx::PgPool;

use crate::{auth::permissions::CampaignContext, error::AppError, live, routes::maps::find_map};

pub async fn get_player_view(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<PlayerMapView>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    Ok(Json(live::player_view(&pool, map).await?))
}
