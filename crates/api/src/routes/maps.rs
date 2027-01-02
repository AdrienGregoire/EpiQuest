/*
 ** EPITECH PROJECT, 2026
 ** maps.rs
 ** File description:
 ** map routes and handlers
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use shared::{CreateMapRequest, MapResponse, MapSummary, UpdateMapRequest};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::{CampaignContext, Role},
    background,
    error::AppError,
    grid::{DEFAULT_GRID_SIZE, MapGrid, validate_dimensions},
    live,
    models::{background::MapBackground, fog::FogLayer, map::Map},
    projection,
    realtime::Hub,
};

const MAX_NAME_LEN: usize = 100;
const MAX_URL_LEN: usize = 2048;

pub(super) fn validate_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();

    if name.is_empty() {
        return Err(AppError::Validation("Name cannot be empty".to_string()));
    }
    if name.chars().count() > MAX_NAME_LEN || name.chars().any(char::is_control) {
        return Err(AppError::Validation(format!(
            "Name must be at most {MAX_NAME_LEN} characters without control characters"
        )));
    }
    Ok(name.to_string())
}

fn validate_background_url(raw: &str) -> Result<String, AppError> {
    if raw.chars().any(char::is_control) {
        return Err(AppError::Validation(format!(
            "Background URL must be at most {MAX_URL_LEN} characters without control characters"
        )));
    }
    let url = raw.trim();

    if url.chars().count() > MAX_URL_LEN {
        return Err(AppError::Validation(format!(
            "Background URL must be at most {MAX_URL_LEN} characters without control characters"
        )));
    }
    if !url.is_empty() && !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(AppError::Validation(
            "Background URL must start with http:// or https://".to_string(),
        ));
    }
    Ok(url.to_string())
}

fn parse_map_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::NotFound("Map not found".to_string()))
}

pub(super) async fn find_map(
    pool: &PgPool,
    campaign_id: Uuid,
    raw_id: &str,
) -> Result<Map, AppError> {
    Map::find_in_campaign(pool, campaign_id, parse_map_id(raw_id)?)
        .await?
        .ok_or_else(|| AppError::NotFound("Map not found".to_string()))
}

pub async fn create_map(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Json(payload): Json<CreateMapRequest>,
) -> Result<(StatusCode, Json<MapResponse>), AppError> {
    let name = validate_name(&payload.name)?;
    let grid_size = payload.grid_size.unwrap_or(DEFAULT_GRID_SIZE);
    let background_url = payload
        .background_url
        .as_deref()
        .map(validate_background_url)
        .transpose()?
        .filter(|url| !url.is_empty());

    validate_dimensions(payload.width, payload.height, grid_size)
        .map_err(|e| AppError::Validation(e.to_string()))?;
    let map = Map::create(
        &pool,
        ctx.campaign.id,
        &name,
        payload.width,
        payload.height,
        grid_size,
        background_url.as_deref(),
    )
    .await?;

    Ok((StatusCode::CREATED, Json(map.into())))
}

pub async fn list_maps(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
) -> Result<Json<Vec<MapSummary>>, AppError> {
    let maps = Map::list_by_campaign(&pool, ctx.campaign.id).await?;

    let is_gm = ctx.role == Role::Gm;

    Ok(Json(
        maps.into_iter()
            .map(|map| {
                let mut summary = MapSummary::from(map);

                if !is_gm {
                    summary.background_url =
                        background::player_url(summary.background_url.as_deref(), None);
                }
                summary
            })
            .collect(),
    ))
}

pub async fn get_map(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<MapResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;

    if ctx.role == Role::Gm {
        return Ok(Json(map.into()));
    }

    let fog = FogLayer::load(&pool, &map).await?;

    Ok(Json(projection::project_map(map.into(), &fog)))
}

pub async fn update_map(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<UpdateMapRequest>,
) -> Result<Json<MapResponse>, AppError> {
    if payload.name.is_none()
        && payload.background_url.is_none()
        && payload.cells.is_none()
        && payload.walls.is_none()
    {
        return Err(AppError::Validation("Nothing to update".to_string()));
    }
    let current = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let name = payload.name.as_deref().map(validate_name).transpose()?;
    let background_url = payload
        .background_url
        .as_deref()
        .map(validate_background_url)
        .transpose()?;
    let cells = payload
        .cells
        .map(|entries| {
            MapGrid::from_entries(current.width, current.height, current.grid_size, &entries)
                .map(|grid| grid.to_entries())
                .map_err(|e| AppError::Validation(e.to_string()))
        })
        .transpose()?;
    let walls = payload
        .walls
        .map(|entries| {
            MapGrid::from_map_data(
                current.width,
                current.height,
                current.grid_size,
                &[],
                &entries,
            )
            .map(|grid| grid.to_edge_entries())
            .map_err(|e| AppError::Validation(e.to_string()))
        })
        .transpose()?;
    let updated = Map::update(
        &pool,
        ctx.campaign.id,
        current.id,
        name.as_deref(),
        background_url.as_deref(),
        cells.as_deref(),
        walls.as_deref(),
    )
    .await?
    .ok_or_else(|| AppError::NotFound("Map not found".to_string()))?;

    if background_url.is_some() {
        MapBackground::discard(&pool, updated.id).await?;
    }
    if let Err(err) = live::map_changed(&pool, &hub, &updated).await {
        tracing::warn!("live map event failed: {err}");
    }
    Ok(Json(updated.into()))
}

pub async fn delete_map(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<StatusCode, AppError> {
    if !Map::delete(&pool, ctx.campaign.id, parse_map_id(&map_id)?).await? {
        return Err(AppError::NotFound("Map not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_name_is_trimmed_and_bounded() {
        assert_eq!(validate_name("  Crypt ").unwrap(), "Crypt");
        assert!(validate_name("   ").is_err());
        assert!(validate_name("Crypt\0").is_err());
        assert!(validate_name(&"a".repeat(MAX_NAME_LEN + 1)).is_err());
    }

    #[test]
    fn test_background_url_must_be_http() {
        assert!(validate_background_url("https://cdn.test/map.png").is_ok());
        assert!(validate_background_url("javascript:alert(1)").is_err());
        assert!(validate_background_url("//cdn.test/map.png").is_err());
        assert!(validate_background_url("https://cdn.test/map.png\r\n").is_err());
        assert_eq!(validate_background_url("").unwrap(), "");
    }

    #[test]
    fn test_invalid_map_id_is_not_found() {
        assert!(matches!(
            parse_map_id("not-a-uuid"),
            Err(AppError::NotFound(_))
        ));
    }
}
