/*
 ** EPITECH PROJECT, 2026
 ** fog.rs
 ** File description:
 ** fog of war routes and handlers
 */

use axum::{
    Extension, Json,
    extract::{Path, State},
};
use shared::{FogChangeRequest, FogResponse, FogViewpoint, RevealFromSightRequest};
use sqlx::PgPool;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    fog::{Fog, FogError},
    grid::Point,
    live,
    models::{fog::FogLayer, map::Map},
    realtime::Hub,
    routes::maps::find_map,
    vision::{SightMap, Visibility},
};

const MAX_CELLS: usize = 1000;
const MAX_RECTS: usize = 100;
const MAX_VIEWPOINTS: usize = 50;

fn response(map: &Map, fog: &Fog) -> FogResponse {
    FogResponse {
        map_id: map.id,
        width: fog.width(),
        height: fog.height(),
        revealed: fog.runs(),
    }
}

fn validate_change(payload: &FogChangeRequest) -> Result<(), AppError> {
    let has_shapes = !payload.cells.is_empty() || !payload.rects.is_empty();

    if payload.all && has_shapes {
        return Err(AppError::Validation(
            "`all` cannot be combined with `cells` or `rects`".to_string(),
        ));
    }
    if !payload.all && !has_shapes {
        return Err(AppError::Validation(
            "Nothing to change: give `all`, `cells` or `rects`".to_string(),
        ));
    }
    if payload.cells.len() > MAX_CELLS {
        return Err(AppError::Validation(format!(
            "At most {MAX_CELLS} cells per request"
        )));
    }
    if payload.rects.len() > MAX_RECTS {
        return Err(AppError::Validation(format!(
            "At most {MAX_RECTS} rectangles per request"
        )));
    }
    Ok(())
}

fn apply_change(fog: &mut Fog, payload: &FogChangeRequest, reveal: bool) -> Result<(), FogError> {
    if payload.all {
        if reveal {
            fog.reveal_all();
        } else {
            fog.hide_all();
        }
        return Ok(());
    }
    for cell in &payload.cells {
        let p = Point {
            x: cell.x,
            y: cell.y,
        };

        if reveal {
            fog.reveal_cell(p)?;
        } else {
            fog.hide_cell(p)?;
        }
    }
    for rect in &payload.rects {
        let (a, b) = (
            Point {
                x: rect.x1,
                y: rect.y1,
            },
            Point {
                x: rect.x2,
                y: rect.y2,
            },
        );

        if reveal {
            fog.reveal_rect(a, b)?;
        } else {
            fog.hide_rect(a, b)?;
        }
    }
    Ok(())
}

fn combined_view(sight: &SightMap, viewpoints: &[FogViewpoint]) -> Result<Visibility, AppError> {
    let mut combined: Option<Visibility> = None;

    for viewpoint in viewpoints {
        let origin = Point {
            x: viewpoint.x,
            y: viewpoint.y,
        };
        let view = sight
            .visible_from(origin, viewpoint.max_distance)
            .map_err(|e| AppError::Validation(e.to_string()))?;

        match combined.as_mut() {
            Some(all) => all
                .union_with(&view)
                .map_err(|e| AppError::Internal(e.to_string()))?,
            None => combined = Some(view),
        }
    }
    combined.ok_or_else(|| AppError::Validation("At least one viewpoint is required".to_string()))
}

async fn change(
    pool: &PgPool,
    hub: &Hub,
    ctx: &CampaignContext,
    map_id: &str,
    payload: &FogChangeRequest,
    reveal: bool,
) -> Result<Json<FogResponse>, AppError> {
    validate_change(payload)?;
    let map = find_map(pool, ctx.campaign.id, map_id).await?;
    let (mut tx, mut fog) = FogLayer::begin_edit(pool, &map).await?;

    apply_change(&mut fog, payload, reveal).map_err(|e| AppError::Validation(e.to_string()))?;
    FogLayer::save(&mut tx, map.id, &fog).await?;
    tx.commit().await?;
    announce(pool, hub, &map).await;
    Ok(Json(response(&map, &fog)))
}

/// Live sync is best effort: the fog is already saved, so a failure is only logged.
async fn announce(pool: &PgPool, hub: &Hub, map: &Map) {
    if let Err(err) = live::fog_changed(pool, hub, map).await {
        tracing::warn!("live fog event failed: {err}");
    }
}

pub async fn get_fog(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, map_id)): Path<(String, String)>,
) -> Result<Json<FogResponse>, AppError> {
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let fog = FogLayer::load(&pool, &map).await?;

    Ok(Json(response(&map, &fog)))
}

pub async fn reveal(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<FogChangeRequest>,
) -> Result<Json<FogResponse>, AppError> {
    change(&pool, &hub, &ctx, &map_id, &payload, true).await
}

pub async fn hide(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<FogChangeRequest>,
) -> Result<Json<FogResponse>, AppError> {
    change(&pool, &hub, &ctx, &map_id, &payload, false).await
}

pub async fn reveal_from_sight(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Path((_, map_id)): Path<(String, String)>,
    Json(payload): Json<RevealFromSightRequest>,
) -> Result<Json<FogResponse>, AppError> {
    if payload.viewpoints.is_empty() || payload.viewpoints.len() > MAX_VIEWPOINTS {
        return Err(AppError::Validation(format!(
            "Give between 1 and {MAX_VIEWPOINTS} viewpoints"
        )));
    }
    let map = find_map(&pool, ctx.campaign.id, &map_id).await?;
    let grid = map.grid().map_err(|e| AppError::Internal(e.to_string()))?;
    let seen = combined_view(&SightMap::new(&grid), &payload.viewpoints)?;
    let (mut tx, mut fog) = FogLayer::begin_edit(&pool, &map).await?;

    fog.reveal_visibility(&seen)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    FogLayer::save(&mut tx, map.id, &fog).await?;
    tx.commit().await?;
    announce(&pool, &hub, &map).await;
    Ok(Json(response(&map, &fog)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::{FogCell, FogRect};

    fn cell(x: i32, y: i32) -> FogCell {
        FogCell { x, y }
    }

    fn rect(x1: i32, y1: i32, x2: i32, y2: i32) -> FogRect {
        FogRect { x1, y1, x2, y2 }
    }

    fn change_of(all: bool, cells: Vec<FogCell>, rects: Vec<FogRect>) -> FogChangeRequest {
        FogChangeRequest { all, cells, rects }
    }

    #[test]
    fn test_a_change_needs_all_or_shapes() {
        assert!(validate_change(&change_of(true, vec![], vec![])).is_ok());
        assert!(validate_change(&change_of(false, vec![cell(0, 0)], vec![])).is_ok());
        assert!(validate_change(&change_of(false, vec![], vec![rect(0, 0, 1, 1)])).is_ok());
        assert!(validate_change(&change_of(false, vec![], vec![])).is_err());
    }

    #[test]
    fn test_all_cannot_be_mixed_with_shapes() {
        assert!(validate_change(&change_of(true, vec![cell(0, 0)], vec![])).is_err());
        assert!(validate_change(&change_of(true, vec![], vec![rect(0, 0, 1, 1)])).is_err());
    }

    #[test]
    fn test_a_change_is_bounded() {
        let many_cells = vec![cell(0, 0); MAX_CELLS + 1];
        let many_rects = vec![rect(0, 0, 0, 0); MAX_RECTS + 1];

        assert!(validate_change(&change_of(false, many_cells, vec![])).is_err());
        assert!(validate_change(&change_of(false, vec![], many_rects)).is_err());
        assert!(validate_change(&change_of(false, vec![cell(0, 0); MAX_CELLS], vec![])).is_ok());
    }

    #[test]
    fn test_apply_reveals_then_hides() {
        let mut fog = Fog::new(5, 5).unwrap();
        let shapes = change_of(false, vec![cell(4, 4)], vec![rect(0, 0, 1, 1)]);

        apply_change(&mut fog, &shapes, true).unwrap();
        assert_eq!(fog.count(), 5);
        apply_change(&mut fog, &change_of(false, vec![cell(0, 0)], vec![]), false).unwrap();
        assert_eq!(fog.count(), 4);
        apply_change(&mut fog, &change_of(true, vec![], vec![]), false).unwrap();
        assert_eq!(fog.count(), 0);
        apply_change(&mut fog, &change_of(true, vec![], vec![]), true).unwrap();
        assert_eq!(fog.count(), 25);
    }

    #[test]
    fn test_apply_reports_a_shape_outside_the_map() {
        let mut fog = Fog::new(5, 5).unwrap();
        let outside = change_of(false, vec![cell(5, 0)], vec![]);

        assert!(apply_change(&mut fog, &outside, true).is_err());
    }
}
