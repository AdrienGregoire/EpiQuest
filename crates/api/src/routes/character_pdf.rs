/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** character sheet PDF export endpoint
 */

use axum::{
    Extension,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::{
        extractor::AuthUser,
        permissions::{CampaignContext, Role},
    },
    error::AppError,
    models::character::CharacterRow,
    pdf::{render_character_sheet_pdf, safe_pdf_filename},
};

fn parse_character_id(raw: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(raw).map_err(|_| AppError::NotFound("Character not found".to_string()))
}

pub async fn export_character_pdf(
    State(pool): State<PgPool>,
    Extension(auth): Extension<AuthUser>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, character_id)): Path<(String, String)>,
) -> Result<Response, AppError> {
    let char_id = parse_character_id(&character_id)?;
    let row = CharacterRow::find_in_campaign(&pool, ctx.campaign.id, char_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Character not found".to_string()))?;

    if ctx.role != Role::Gm && row.owner_id != auth.user.id {
        return Err(AppError::Forbidden(
            "Only the character owner or game master can export this sheet".to_string(),
        ));
    }

    let spells = CharacterRow::list_spells(&pool, row.id).await?;
    let items = CharacterRow::list_items(&pool, row.id).await?;
    let filename = safe_pdf_filename(&row.name);
    let view = row.into_sheet_view(&ctx.campaign.name, spells, items);
    let pdf_bytes = render_character_sheet_pdf(&view)?;

    let disposition = format!("attachment; filename=\"{filename}\"");
    let mut response = (StatusCode::OK, pdf_bytes).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition).unwrap_or_else(|_| {
            HeaderValue::from_static("attachment; filename=\"character-sheet.pdf\"")
        }),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    Ok(response)
}
