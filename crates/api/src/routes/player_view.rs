/*
 ** EPITECH PROJECT, 2026
 ** player_view.rs
 ** File description:
 ** player view projection: what the players' screen may receive
 */

use std::collections::HashSet;

use axum::{
    Extension, Json,
    extract::{Path, State},
};
use shared::{FogResponse, MapResponse, PlayerMapView};
use sqlx::PgPool;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    models::{fog::FogLayer, layer::Layer, pawn::Pawn},
    projection,
    routes::maps::find_map,
};

pub async fn get_player_view(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<PlayerMapView>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let fog = FogLayer::load(&pool, &map).await?;
    let hidden_layers: HashSet<_> = Layer::list(&pool, map.id)
        .await?
        .into_iter()
        .filter(|layer| !layer.visible)
        .map(|layer| layer.id)
        .collect();
    let pawns = Pawn::list(&pool, map.id).await?;
    let fog_response = FogResponse {
        map_id: map.id,
        width: fog.width(),
        height: fog.height(),
        revealed: fog.runs(),
    };

    Ok(Json(PlayerMapView {
        pawns: projection::visible_pawns(pawns, &fog, &hidden_layers),
        map: projection::project_map(MapResponse::from(map), &fog),
        fog: fog_response,
    }))
}
