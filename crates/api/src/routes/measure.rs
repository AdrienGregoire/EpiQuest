/*
 ** EPITECH PROJECT, 2026
 ** measure.rs
 ** File description:
 ** distance and area-of-effect template routes (stateless)
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
};
use shared::{MeasureRequest, MeasureResponse, TemplateRequest, TemplateResponse};
use sqlx::PgPool;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    grid::{MapGrid, Point},
    measure::{feet_between, squares_between},
    routes::maps::find_map,
    template::{cells, to_runs},
    vision::SightMap,
};

fn point(p: shared::GridPoint) -> Point {
    Point { x: p.x, y: p.y }
}

fn check_on_map(grid: &MapGrid, p: Point) -> Result<(), AppError> {
    if grid.in_bounds(p) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "Cell ({}, {}) is outside the map",
            p.x, p.y
        )))
    }
}

pub async fn measure(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<MeasureRequest>,
) -> Result<Json<MeasureResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let grid = map.grid().map_err(|e| AppError::Internal(e.to_string()))?;
    let (from, to) = (point(payload.from), point(payload.to));

    check_on_map(&grid, from)?;
    check_on_map(&grid, to)?;
    Ok(Json(MeasureResponse {
        squares: squares_between(from, to, payload.diagonals),
        feet: feet_between(from, to, payload.diagonals),
    }))
}

pub async fn template(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<TemplateRequest>,
) -> Result<Json<TemplateResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let grid = map.grid().map_err(|e| AppError::Internal(e.to_string()))?;
    let origin = point(payload.origin);
    let mut found = cells(
        &payload.shape,
        origin,
        payload.target.map(point),
        grid.width(),
        grid.height(),
    )
    .map_err(|e| AppError::Validation(e.to_string()))?;

    if payload.respect_walls {
        let view = SightMap::new(&grid)
            .visible_from(origin, None)
            .map_err(|e| AppError::Validation(e.to_string()))?;

        found.retain(|p| view.contains(*p));
    }
    Ok(Json(TemplateResponse {
        count: found.len(),
        runs: to_runs(&found, grid.width(), grid.height()),
    }))
}
