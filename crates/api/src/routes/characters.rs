/*
 ** EPITECH PROJECT, 2026
 ** characters.rs
 ** File description:
 ** character creation through the rules engine
 */

use axum::{Extension, Json, extract::State, http::StatusCode};
use rules::{
    Ability, RulesData,
    creation::{Character, CreationDraft, SKILLS, modifier, validate_creation_report},
};
use serde::Serialize;
use serde_json::json;
use shared::CharacterSummary;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::{extractor::AuthUser, permissions::CampaignContext},
    error::AppError,
    models::rules_data::load_rules,
};

#[derive(Serialize, sqlx::FromRow)]
pub struct SpellName {
    slug: String,
    name: String,
}

#[derive(Serialize)]
pub struct CharacterOptions {
    data: RulesData,
    skills: [&'static str; 18],
    spells: Vec<SpellName>,
}

pub async fn options(State(pool): State<PgPool>) -> Result<Json<CharacterOptions>, AppError> {
    let data = load_rules(&pool).await?;
    let spells = sqlx::query_as::<_, SpellName>("SELECT slug, name FROM spells WHERE level <= 1")
        .fetch_all(&pool)
        .await?;

    Ok(Json(CharacterOptions {
        data,
        skills: SKILLS,
        spells,
    }))
}

/// Lists the characters of the current user in the campaign.
pub async fn list_mine(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    auth: AuthUser,
) -> Result<Json<Vec<CharacterSummary>>, AppError> {
    let rows: Vec<(Uuid, String, String, String, i16, i32, i32)> = sqlx::query_as(
        "SELECT c.id, c.name, cl.name, sp.name, c.level, c.hp_max, c.armor_class
         FROM characters c
         JOIN classes cl ON cl.id = c.class_id
         JOIN species sp ON sp.id = c.species_id
         WHERE c.campaign_id = $1 AND c.owner_id = $2
         ORDER BY c.created_at",
    )
    .bind(ctx.campaign.id)
    .bind(auth.user.id)
    .fetch_all(&pool)
    .await?;
    let characters = rows
        .into_iter()
        .map(
            |(id, name, class_name, species_name, level, max_hp, armor_class)| CharacterSummary {
                id,
                name,
                class_name,
                species_name,
                level,
                max_hp,
                armor_class,
            },
        )
        .collect();

    Ok(Json(characters))
}

async fn insert(
    pool: &PgPool,
    campaign_id: Uuid,
    owner_id: Uuid,
    rules: &RulesData,
    character: &Character,
) -> Result<CharacterSummary, AppError> {
    let missing = || AppError::Internal("validated character refers to unknown data".to_string());
    let class = rules.class(&character.class_id).ok_or_else(missing)?;
    let species = rules.species(&character.species_id).ok_or_else(missing)?;
    let background = rules
        .background(&character.background_id)
        .ok_or_else(missing)?;
    // Unarmored armor class: equipment is not worn at creation.
    let armor_class = 10 + i32::from(modifier(character.ability_scores.dexterity));
    let saves: Vec<&str> = character
        .saving_throws
        .iter()
        .map(|a: &Ability| a.name())
        .collect();
    let data = json!({
        "background_name": background.name,
        "ability_scores": character.ability_scores,
        "saving_throws": saves,
        "skills": character.skills,
        "feats": character.feats,
        "proficiency_bonus": character.proficiency_bonus,
        "speed_ft": character.speed,
        "currency": { "cp": 0, "sp": 0, "ep": 0, "gp": character.gold, "pp": 0 },
        "character": character,
    });
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO characters
             (campaign_id, owner_id, name, class_id, species_id, level,
              hp_current, hp_max, armor_class, data)
         SELECT $1, $2, $3, c.id, s.id, 1, $6, $6, $7, $8
         FROM classes c, species s WHERE c.slug = $4 AND s.slug = $5
         RETURNING id",
    )
    .bind(campaign_id)
    .bind(owner_id)
    .bind(&character.name)
    .bind(&character.class_id)
    .bind(&character.species_id)
    .bind(character.max_hp)
    .bind(armor_class)
    .bind(data)
    .fetch_one(&mut *tx)
    .await?;

    let mut spells = character.cantrips.clone();
    spells.extend(character.spells.clone());
    sqlx::query(
        "INSERT INTO character_spells (character_id, spell_id, prepared)
         SELECT $1, id, true FROM spells WHERE slug = ANY($2)",
    )
    .bind(id)
    .bind(spells)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO character_items (character_id, item_id, quantity)
         SELECT $1, i.id, COUNT(*)::int FROM unnest($2::text[]) AS e(slug)
         JOIN items i ON i.slug = e.slug GROUP BY i.id",
    )
    .bind(id)
    .bind(&character.equipment)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    Ok(CharacterSummary {
        id,
        name: character.name.clone(),
        class_name: class.name.clone(),
        species_name: species.name.clone(),
        level: 1,
        max_hp: character.max_hp,
        armor_class,
    })
}

pub async fn create(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    auth: AuthUser,
    Json(draft): Json<CreationDraft>,
) -> Result<(StatusCode, Json<CharacterSummary>), AppError> {
    let rules = load_rules(&pool).await?;
    let character = validate_creation_report(&rules, &draft, None).map_err(|errors| {
        let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
        AppError::Validation(messages.join("\n"))
    })?;
    let summary = insert(&pool, ctx.campaign.id, auth.user.id, &rules, &character).await?;

    Ok((StatusCode::CREATED, Json(summary)))
}
