/*
 ** EPITECH PROJECT, 2026
 ** layers.rs
 ** File description:
 ** map layer handlers (game master only)
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use shared::{CreateLayerRequest, LayerResponse, UpdateLayerRequest};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    live,
    models::{layer::Layer, map::Map},
    realtime::Hub,
    routes::maps::{find_map, validate_name},
};

fn not_found() -> AppError {
    AppError::NotFound("Layer not found".to_string())
}

fn parse_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| not_found())
}

/// A layer can hide pawns from the players: tell the table once it is saved.
async fn announce(pool: &PgPool, hub: &Hub, map: &Map) {
    if let Err(err) = live::map_changed(pool, hub, map).await {
        tracing::warn!("live layer event failed: {err}");
    }
}

pub async fn list_layers(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<Vec<LayerResponse>>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let layers = Layer::list(&pool, map.id).await?;

    Ok(Json(layers.into_iter().map(Into::into).collect()))
}

pub async fn create_layer(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<CreateLayerRequest>,
) -> Result<(StatusCode, Json<LayerResponse>), AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let name = validate_name(&payload.name)?;
    let layer = Layer::create(&pool, map.id, &name, payload.z_index).await?;

    Ok((StatusCode::CREATED, Json(layer.into())))
}

pub async fn update_layer(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id, layer_id)): Path<(String, String, String)>,
    Json(payload): Json<UpdateLayerRequest>,
) -> Result<Json<LayerResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let name = payload.name.as_deref().map(validate_name).transpose()?;
    let layer = Layer::update(
        &pool,
        map.id,
        parse_id(&layer_id)?,
        name.as_deref(),
        payload.z_index,
        payload.visible,
    )
    .await?
    .ok_or_else(not_found)?;

    announce(&pool, &hub, &map).await;
    Ok(Json(layer.into()))
}

pub async fn delete_layer(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id, layer_id)): Path<(String, String, String)>,
) -> Result<StatusCode, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    if !Layer::delete(&pool, map.id, parse_id(&layer_id)?).await? {
        return Err(not_found());
    }
    announce(&pool, &hub, &map).await;
    Ok(StatusCode::NO_CONTENT)
}
