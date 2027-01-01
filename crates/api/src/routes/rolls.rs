/*
 ** EPITECH PROJECT, 2026
 ** rolls.rs
 ** File description:
 ** Dice roll routes - server-side RNG, visibility and history
 */

use axum::{
    Extension, Json,
    extract::{Query, State},
    http::StatusCode,
};
use shared::{RollHistoryQuery, RollRequest, RollResponse, RollVisibility};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::{
        extractor::AuthUser,
        permissions::{CampaignContext, Role},
    },
    error::AppError,
    live,
    models::roll::Roll,
    realtime::Hub,
};

const MAX_NOTATION_LEN: usize = 100;
const DEFAULT_HISTORY_LIMIT: i64 = 50;
const MAX_HISTORY_LIMIT: i64 = 200;

fn can_see_result(visibility: RollVisibility, viewer: Role, viewer_is_roller: bool) -> bool {
    match viewer {
        Role::Gm => true,
        Role::Player => match visibility {
            RollVisibility::Public => true,
            RollVisibility::Private => viewer_is_roller,
            RollVisibility::Hidden => false,
        },
    }
}

pub(crate) fn to_response(
    roll: Roll,
    viewer: Role,
    viewer_id: Uuid,
) -> Result<RollResponse, AppError> {
    let visibility = roll
        .visibility
        .parse::<RollVisibility>()
        .map_err(AppError::Internal)?;
    let readable = can_see_result(visibility, viewer, roll.user_id == viewer_id);
    let result = if readable {
        Some(serde_json::to_value(&roll.result.0).map_err(|e| AppError::Internal(e.to_string()))?)
    } else {
        None
    };

    Ok(RollResponse {
        id: roll.id,
        campaign_id: roll.campaign_id,
        user_id: roll.user_id,
        username: roll.username,
        visibility,
        notation: readable.then_some(roll.notation),
        result,
        total: readable.then_some(i64::from(roll.total)),
        created_at: roll.created_at,
    })
}

pub async fn roll_dice(
    State(pool): State<PgPool>,
    auth: AuthUser,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Json(payload): Json<RollRequest>,
) -> Result<(StatusCode, Json<RollResponse>), AppError> {
    let notation = payload.notation.trim();

    if notation.is_empty() {
        return Err(AppError::Validation("Notation cannot be empty".to_string()));
    }
    if notation.len() > MAX_NOTATION_LEN {
        return Err(AppError::Validation(format!(
            "Notation too long (max {MAX_NOTATION_LEN} characters)"
        )));
    }
    let result = dice::roll(notation).map_err(|e| AppError::Validation(e.to_string()))?;
    let total = result.total;
    let roll = Roll::create(
        &pool,
        ctx.campaign.id,
        auth.user.id,
        notation,
        &result,
        total,
        payload.visibility,
    )
    .await?;

    // The roll is saved: tell the table, best effort (a failure here must not lose the roll).
    if let Err(err) = live::roll_created(&hub, &roll, ctx.role) {
        tracing::warn!("live roll event failed: {err}");
    }
    Ok((
        StatusCode::CREATED,
        Json(to_response(roll, ctx.role, auth.user.id)?),
    ))
}

pub async fn get_rolls(
    State(pool): State<PgPool>,
    auth: AuthUser,
    Extension(ctx): Extension<CampaignContext>,
    Query(query): Query<RollHistoryQuery>,
) -> Result<Json<Vec<RollResponse>>, AppError> {
    let limit = query.limit.unwrap_or(DEFAULT_HISTORY_LIMIT);

    if !(1..=MAX_HISTORY_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit must be between 1 and {MAX_HISTORY_LIMIT}"
        )));
    }
    let rolls = Roll::list_visible(
        &pool,
        ctx.campaign.id,
        auth.user.id,
        ctx.role == Role::Gm,
        query.before,
        limit,
    )
    .await?;
    let responses = rolls
        .into_iter()
        .map(|roll| to_response(roll, ctx.role, auth.user.id))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Json(responses))
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [RollVisibility; 3] = [
        RollVisibility::Public,
        RollVisibility::Private,
        RollVisibility::Hidden,
    ];

    #[test]
    fn test_gm_reads_everything() {
        for visibility in ALL {
            for is_roller in [true, false] {
                assert!(can_see_result(visibility, Role::Gm, is_roller));
            }
        }
    }

    #[test]
    fn test_player_reads_public_rolls() {
        for is_roller in [true, false] {
            assert!(can_see_result(
                RollVisibility::Public,
                Role::Player,
                is_roller
            ));
        }
    }

    #[test]
    fn test_player_reads_private_rolls_only_if_they_made_them() {
        assert!(can_see_result(RollVisibility::Private, Role::Player, true));
        assert!(!can_see_result(
            RollVisibility::Private,
            Role::Player,
            false
        ));
    }

    #[test]
    fn test_player_never_reads_hidden_rolls() {
        for is_roller in [true, false] {
            assert!(!can_see_result(
                RollVisibility::Hidden,
                Role::Player,
                is_roller
            ));
        }
    }
}
