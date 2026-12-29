/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** integration tests for character sheet PDF export
 */

mod common;

use api::create_app;
use axum::http::{StatusCode, header};
use common::{call, json_body, register_and_login, setup_test_pool};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn create_campaign(app: &axum::Router, token: &str) -> Uuid {
    let response = call(
        app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "PDF Export Campaign", "description": "Test" })),
        Some(token),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = json_body(response).await;
    Uuid::parse_str(body["id"].as_str().unwrap()).unwrap()
}

async fn invite_and_join(
    app: &axum::Router,
    gm_token: &str,
    player_token: &str,
    campaign_id: Uuid,
) {
    let invite_res = call(
        app,
        "POST",
        &format!("/campaigns/{campaign_id}/invites"),
        None,
        Some(gm_token),
    )
    .await;
    assert_eq!(invite_res.status(), StatusCode::CREATED);
    let code = json_body(invite_res).await["code"]
        .as_str()
        .unwrap()
        .to_string();

    let join_res = call(
        app,
        "POST",
        "/campaigns/join",
        Some(json!({ "code": code })),
        Some(player_token),
    )
    .await;
    assert_eq!(join_res.status(), StatusCode::CREATED);
}

async fn current_user_id(app: &axum::Router, token: &str) -> Uuid {
    let response = call(app, "GET", "/auth/me", None, Some(token)).await;
    assert_eq!(response.status(), StatusCode::OK);
    Uuid::parse_str(json_body(response).await["id"].as_str().unwrap()).unwrap()
}

async fn seed_character(pool: &PgPool, campaign_id: Uuid, owner_id: Uuid, name: &str) -> Uuid {
    let suffix = Uuid::new_v4();
    let class_id: Uuid = sqlx::query_scalar(
        "INSERT INTO classes (slug, name, hit_die) VALUES ($1, 'Wizard', 6) RETURNING id",
    )
    .bind(format!("wizard-{suffix}"))
    .fetch_one(pool)
    .await
    .unwrap();

    let species_id: Uuid = sqlx::query_scalar(
        "INSERT INTO species (slug, name, speed, size) VALUES ($1, 'Elf', 30, 'Medium') RETURNING id",
    )
    .bind(format!("elf-{suffix}"))
    .fetch_one(pool)
    .await
    .unwrap();

    let spell_id: Uuid = sqlx::query_scalar(
        "INSERT INTO spells (slug, name, level, school, casting_time, range, duration) \
         VALUES ($1, 'Fire Bolt', 0, 'Evocation', '1 action', '120 ft', 'Instant') RETURNING id",
    )
    .bind(format!("fire-bolt-{suffix}"))
    .fetch_one(pool)
    .await
    .unwrap();

    let item_id: Uuid = sqlx::query_scalar(
        "INSERT INTO items (slug, name, item_type, data) \
         VALUES ($1, 'Quarterstaff', 'weapon', $2) RETURNING id",
    )
    .bind(format!("quarterstaff-{suffix}"))
    .bind(json!({ "weight_lb": 4.0, "equipped": true }))
    .fetch_one(pool)
    .await
    .unwrap();

    let data = json!({
        "background_name": "Sage",
        "ability_scores": {
            "strength": 8,
            "dexterity": 14,
            "constitution": 12,
            "intelligence": 16,
            "wisdom": 13,
            "charisma": 10
        },
        "saving_throws": ["Intelligence", "Wisdom"],
        "skills": ["Arcana", "History"],
        "currency": { "gp": 25 },
        "notes": [{ "title": "Goal", "body": "Find the lost grimoire." }]
    });

    let char_id: Uuid = sqlx::query_scalar(
        "INSERT INTO characters \
         (campaign_id, owner_id, name, class_id, species_id, level, hp_current, hp_max, armor_class, data) \
         VALUES ($1, $2, $3, $4, $5, 3, 18, 20, 12, $6) RETURNING id",
    )
    .bind(campaign_id)
    .bind(owner_id)
    .bind(name)
    .bind(class_id)
    .bind(species_id)
    .bind(data)
    .fetch_one(pool)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO character_spells (character_id, spell_id, prepared) VALUES ($1, $2, true)",
    )
    .bind(char_id)
    .bind(spell_id)
    .execute(pool)
    .await
    .unwrap();

    sqlx::query("INSERT INTO character_items (character_id, item_id, quantity) VALUES ($1, $2, 1)")
        .bind(char_id)
        .bind(item_id)
        .execute(pool)
        .await
        .unwrap();

    char_id
}

#[tokio::test]
async fn owner_and_gm_can_export_character_pdf() {
    let pool = setup_test_pool().await;
    let app = create_app(pool.clone());
    let gm_token = register_and_login(&app).await;
    let owner_token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm_token).await;
    invite_and_join(&app, &gm_token, &owner_token, campaign_id).await;
    let owner_id = current_user_id(&app, &owner_token).await;
    let char_id = seed_character(&pool, campaign_id, owner_id, "Lyra Étoile").await;

    let path = format!("/campaigns/{campaign_id}/characters/{char_id}/pdf");
    for token in [&owner_token, &gm_token] {
        let response = call(&app, "GET", &path, None, Some(token)).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/pdf"
        );
        assert_eq!(
            response.headers().get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"lyra-etoile.pdf\""
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
        assert_eq!(
            response
                .headers()
                .get(header::X_CONTENT_TYPE_OPTIONS)
                .unwrap(),
            "nosniff"
        );
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
    }
}

#[tokio::test]
async fn enforces_auth_permissions_and_not_found() {
    let pool = setup_test_pool().await;
    let app = create_app(pool.clone());
    let gm_token = register_and_login(&app).await;
    let owner_token = register_and_login(&app).await;
    let other_player_token = register_and_login(&app).await;
    let outsider_token = register_and_login(&app).await;

    let campaign_id = create_campaign(&app, &gm_token).await;
    invite_and_join(&app, &gm_token, &owner_token, campaign_id).await;
    invite_and_join(&app, &gm_token, &other_player_token, campaign_id).await;
    let owner_id = current_user_id(&app, &owner_token).await;
    let char_id = seed_character(&pool, campaign_id, owner_id, "Torin").await;

    let path = format!("/campaigns/{campaign_id}/characters/{char_id}/pdf");

    let unauth = call(&app, "GET", &path, None, None).await;
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let outsider = call(&app, "GET", &path, None, Some(&outsider_token)).await;
    assert_eq!(outsider.status(), StatusCode::FORBIDDEN);

    let other_player = call(&app, "GET", &path, None, Some(&other_player_token)).await;
    assert_eq!(other_player.status(), StatusCode::FORBIDDEN);

    let invalid_id = call(
        &app,
        "GET",
        &format!("/campaigns/{campaign_id}/characters/not-a-uuid/pdf"),
        None,
        Some(&gm_token),
    )
    .await;
    assert_eq!(invalid_id.status(), StatusCode::NOT_FOUND);

    let missing_id = call(
        &app,
        "GET",
        &format!("/campaigns/{campaign_id}/characters/{}/pdf", Uuid::new_v4()),
        None,
        Some(&gm_token),
    )
    .await;
    assert_eq!(missing_id.status(), StatusCode::NOT_FOUND);
}
