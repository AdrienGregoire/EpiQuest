/*
 ** EPITECH PROJECT, 2026
 ** encounters.rs
 ** File description:
 ** encounter builder: monsters picked by the GM and their difficulty for the party
 */

use std::collections::HashSet;

use axum::{
    Extension, Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{DateTime, Utc};
use rules::{EncounterRating, encounter::MAX_LEVEL, rate};
use serde::{Deserialize, Serialize};
use shared::MonsterSummary;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    models::{
        encounter::{Encounter, EncounterData, EncounterEntry, campaign_party_levels},
        monster,
    },
};

const MAX_NAME_LEN: usize = 100;
pub const MAX_ENTRIES: usize = 20;
pub const MAX_COUNT: u32 = 50;
pub const MAX_PARTY_SIZE: usize = 10;

#[derive(Debug, Deserialize)]
pub struct CreateEncounterRequest {
    pub name: String,
    #[serde(default)]
    pub monsters: Vec<EncounterEntry>,
    #[serde(default)]
    pub party_levels: Vec<u8>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateEncounterRequest {
    pub name: Option<String>,
    pub monsters: Option<Vec<EncounterEntry>>,
    pub party_levels: Option<Vec<u8>>,
}

#[derive(Debug, Deserialize)]
pub struct EvaluateRequest {
    #[serde(default)]
    pub monsters: Vec<EncounterEntry>,
    #[serde(default)]
    pub party_levels: Vec<u8>,
}

#[derive(Debug, Serialize)]
pub struct EncounterMonster {
    #[serde(flatten)]
    pub monster: MonsterSummary,
    pub count: u32,
}

/// The monsters of an encounter and how hard they are for the party.
#[derive(Debug, Serialize)]
pub struct EncounterEvaluation {
    pub monsters: Vec<EncounterMonster>,
    pub party_levels: Vec<u8>,
    /// True when the party is the campaign's characters rather than levels set by the GM.
    pub party_from_campaign: bool,
    /// `None` while the party is empty.
    pub rating: Option<EncounterRating>,
}

#[derive(Debug, Serialize)]
pub struct EncounterResponse {
    pub id: Uuid,
    pub name: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(flatten)]
    pub evaluation: EncounterEvaluation,
}

pub fn validate_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();

    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(AppError::Validation(format!(
            "name must be between 1 and {MAX_NAME_LEN} characters"
        )));
    }
    Ok(name.to_string())
}

/// Checks the shape of an encounter; whether its monsters exist is checked against the database.
pub fn validate_data(monsters: &[EncounterEntry], party_levels: &[u8]) -> Result<(), AppError> {
    let mut slugs = HashSet::new();

    if monsters.len() > MAX_ENTRIES {
        return Err(AppError::Validation(format!(
            "an encounter holds at most {MAX_ENTRIES} different monsters"
        )));
    }
    for entry in monsters {
        if !(1..=MAX_COUNT).contains(&entry.count) {
            return Err(AppError::Validation(format!(
                "count of {} must be between 1 and {MAX_COUNT}",
                entry.slug
            )));
        }
        if !slugs.insert(entry.slug.as_str()) {
            return Err(AppError::Validation(format!(
                "{} is listed twice; raise its count instead",
                entry.slug
            )));
        }
    }
    if party_levels.len() > MAX_PARTY_SIZE {
        return Err(AppError::Validation(format!(
            "a party has at most {MAX_PARTY_SIZE} characters"
        )));
    }
    if let Some(level) = party_levels
        .iter()
        .find(|level| !(1..=MAX_LEVEL).contains(*level))
    {
        return Err(AppError::Validation(format!(
            "party level {level} must be between 1 and {MAX_LEVEL}"
        )));
    }
    Ok(())
}

/// Looks the monsters up and rates the encounter; unknown monsters are rejected.
async fn evaluate_data(
    pool: &PgPool,
    campaign_id: Uuid,
    data: &EncounterData,
) -> Result<EncounterEvaluation, AppError> {
    let slugs: Vec<String> = data.monsters.iter().map(|e| e.slug.clone()).collect();
    let found = monster::find_by_slugs(pool, &slugs).await?;
    let mut monsters = Vec::with_capacity(data.monsters.len());

    for entry in &data.monsters {
        let row = found
            .iter()
            .find(|row| row.slug == entry.slug)
            .ok_or_else(|| AppError::Validation(format!("unknown monster {}", entry.slug)))?;

        monsters.push(EncounterMonster {
            monster: row.clone().into(),
            count: entry.count,
        });
    }
    let party_from_campaign = data.party_levels.is_empty();
    let party_levels = if party_from_campaign {
        campaign_party_levels(pool, campaign_id).await?
    } else {
        data.party_levels.clone()
    };
    let xp: Vec<u32> = monsters
        .iter()
        .flat_map(|m| {
            let xp = u32::try_from(m.monster.experience_points).unwrap_or(0);

            std::iter::repeat_n(xp, m.count as usize)
        })
        .collect();

    Ok(EncounterEvaluation {
        rating: rate(&party_levels, &xp).ok(),
        monsters,
        party_levels,
        party_from_campaign,
    })
}

async fn respond(pool: &PgPool, encounter: Encounter) -> Result<EncounterResponse, AppError> {
    let evaluation = evaluate_data(pool, encounter.campaign_id, &encounter.data).await?;

    Ok(EncounterResponse {
        id: encounter.id,
        name: encounter.name,
        status: encounter.status,
        created_at: encounter.created_at,
        updated_at: encounter.updated_at,
        evaluation,
    })
}

fn not_found() -> AppError {
    AppError::NotFound("Encounter not found".to_string())
}

/// Rates monsters against the party without saving anything, for the builder preview.
pub async fn evaluate(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Json(payload): Json<EvaluateRequest>,
) -> Result<Json<EncounterEvaluation>, AppError> {
    validate_data(&payload.monsters, &payload.party_levels)?;
    let data = EncounterData {
        monsters: payload.monsters,
        party_levels: payload.party_levels,
    };

    Ok(Json(evaluate_data(&pool, ctx.campaign.id, &data).await?))
}

pub async fn create_encounter(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Json(payload): Json<CreateEncounterRequest>,
) -> Result<(StatusCode, Json<EncounterResponse>), AppError> {
    let name = validate_name(&payload.name)?;

    validate_data(&payload.monsters, &payload.party_levels)?;
    let data = EncounterData {
        monsters: payload.monsters,
        party_levels: payload.party_levels,
    };
    // Rejects unknown monsters before anything is written.
    evaluate_data(&pool, ctx.campaign.id, &data).await?;
    let encounter = Encounter::create(&pool, ctx.campaign.id, &name, &data).await?;

    Ok((StatusCode::CREATED, Json(respond(&pool, encounter).await?)))
}

pub async fn list_encounters(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
) -> Result<Json<Vec<EncounterResponse>>, AppError> {
    let mut responses = Vec::new();

    for encounter in Encounter::list(&pool, ctx.campaign.id).await? {
        responses.push(respond(&pool, encounter).await?);
    }
    Ok(Json(responses))
}

pub async fn get_encounter(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, encounter_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<EncounterResponse>, AppError> {
    let encounter = Encounter::find(&pool, ctx.campaign.id, encounter_id)
        .await?
        .ok_or_else(not_found)?;

    Ok(Json(respond(&pool, encounter).await?))
}

pub async fn update_encounter(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, encounter_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateEncounterRequest>,
) -> Result<Json<EncounterResponse>, AppError> {
    if payload.name.is_none() && payload.monsters.is_none() && payload.party_levels.is_none() {
        return Err(AppError::Validation("Nothing to update".to_string()));
    }
    let current = Encounter::find(&pool, ctx.campaign.id, encounter_id)
        .await?
        .ok_or_else(not_found)?;
    let name = match &payload.name {
        Some(name) => validate_name(name)?,
        None => current.name,
    };
    let data = EncounterData {
        monsters: payload.monsters.unwrap_or(current.data.0.monsters),
        party_levels: payload.party_levels.unwrap_or(current.data.0.party_levels),
    };

    validate_data(&data.monsters, &data.party_levels)?;
    evaluate_data(&pool, ctx.campaign.id, &data).await?;
    let encounter = Encounter::update(&pool, ctx.campaign.id, encounter_id, &name, &data)
        .await?
        .ok_or_else(not_found)?;

    Ok(Json(respond(&pool, encounter).await?))
}

pub async fn delete_encounter(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, encounter_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    if Encounter::delete(&pool, ctx.campaign.id, encounter_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found())
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn entry(slug: &str, count: u32) -> EncounterEntry {
        EncounterEntry {
            slug: slug.to_string(),
            count,
        }
    }

    #[test]
    fn test_name_is_trimmed() {
        assert_eq!(validate_name("  Ambush  ").unwrap(), "Ambush");
    }

    #[test]
    fn test_invalid_names_are_rejected() {
        assert!(validate_name("   ").is_err());
        assert!(validate_name(&"a".repeat(MAX_NAME_LEN + 1)).is_err());
    }

    #[test]
    fn test_valid_data_is_accepted() {
        assert!(validate_data(&[entry("goblin", 4), entry("bugbear", 1)], &[1, 2]).is_ok());
        assert!(validate_data(&[], &[]).is_ok());
    }

    #[test]
    fn test_invalid_data_is_rejected() {
        let too_many: Vec<EncounterEntry> = (0..=MAX_ENTRIES)
            .map(|i| entry(&format!("m{i}"), 1))
            .collect();
        let invalid: [(Vec<EncounterEntry>, Vec<u8>); 6] = [
            (vec![entry("goblin", 0)], vec![]),
            (vec![entry("goblin", MAX_COUNT + 1)], vec![]),
            (vec![entry("goblin", 1), entry("goblin", 2)], vec![]),
            (too_many, vec![]),
            (vec![], vec![0]),
            (vec![], vec![1; MAX_PARTY_SIZE + 1]),
        ];

        for (monsters, levels) in invalid {
            assert!(
                validate_data(&monsters, &levels).is_err(),
                "{monsters:?} {levels:?}"
            );
        }
    }
}
