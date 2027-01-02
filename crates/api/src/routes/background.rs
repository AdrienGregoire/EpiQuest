/*
 ** EPITECH PROJECT, 2026
 ** background.rs
 ** File description:
 ** upload and read the background image of a map, hidden under the fog for players
 */

use axum::{
    Extension, Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use shared::MapResponse;
use sqlx::PgPool;

use crate::{
    auth::permissions::{CampaignContext, Role},
    background::{self, BackgroundError},
    error::AppError,
    live,
    models::{background::MapBackground, fog::FogLayer},
    realtime::Hub,
    routes::maps::find_map,
};

fn invalid(err: &BackgroundError) -> AppError {
    AppError::Validation(err.to_string())
}

fn no_background() -> AppError {
    AppError::NotFound("This map has no background image".to_string())
}

pub async fn put_background(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    body: Bytes,
) -> Result<Json<MapResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    if body.len() > background::MAX_BYTES {
        return Err(AppError::Validation(format!(
            "The image must be at most {} MiB",
            background::MAX_BYTES / (1024 * 1024)
        )));
    }
    let bytes = body.to_vec();
    let info =
        tokio::task::spawn_blocking(move || background::inspect(&bytes).map(|info| (info, bytes)))
            .await
            .map_err(|err| AppError::Internal(err.to_string()))?
            .map_err(|err| invalid(&err))?;
    let (info, bytes) = info;
    let url = background::route(map.campaign_id, map.id);

    MapBackground::save(
        &pool,
        map.id,
        &url,
        info.content_type,
        (info.width, info.height),
        &bytes,
    )
    .await?;
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    if let Err(err) = live::map_changed(&pool, &hub, &map).await {
        tracing::warn!("live background event failed: {err}");
    }
    Ok(Json(map.into()))
}

pub async fn get_background(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Response, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let stored = MapBackground::find(&pool, map.id)
        .await?
        .ok_or_else(no_background)?;
    let (content_type, data) = if ctx.role == Role::Gm {
        (stored.content_type, stored.data)
    } else {
        let fog = FogLayer::load(&pool, &map).await?;
        let masked = tokio::task::spawn_blocking(move || background::mask(&stored.data, &fog))
            .await
            .map_err(|err| AppError::Internal(err.to_string()))?
            .map_err(|err| AppError::Internal(err.to_string()))?;

        ("image/png".to_string(), masked)
    };
    let mut response = data.into_response();
    let headers = response.headers_mut();

    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type).map_err(|err| AppError::Internal(err.to_string()))?,
    );
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    Ok(response)
}

pub async fn delete_background(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let url = background::route(map.campaign_id, map.id);

    if !MapBackground::remove(&pool, map.id, &url).await? {
        return Err(no_background());
    }
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    if let Err(err) = live::map_changed(&pool, &hub, &map).await {
        tracing::warn!("live background event failed: {err}");
    }
    Ok(StatusCode::NO_CONTENT)
}
