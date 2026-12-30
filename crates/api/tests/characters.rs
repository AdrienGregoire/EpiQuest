/*
 ** EPITECH PROJECT, 2026
 ** characters.rs
 ** File description:
 ** integration tests for character creation
 */

mod common;

use api::create_app;
use axum::http::StatusCode;
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::json;

/// Needs the SRD to be imported in the test database.
#[tokio::test]
async fn test_create_fighter_and_reject_invalid_draft() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign = call(
        &app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "C" })),
        Some(&token),
    )
    .await;
    let id = json_body(campaign).await["id"]
        .as_str()
        .unwrap()
        .to_string();
    let base = format!("/campaigns/{id}");

    let options = call(
        &app,
        "GET",
        &format!("{base}/character-options"),
        None,
        Some(&token),
    )
    .await;
    let options = json_body(options).await;
    if options["data"]["classes"] == json!([]) {
        eprintln!("SRD not imported: test skipped");
        return;
    }
    let data = &options["data"];
    let find = |kind: &str, slug: &str| {
        data[kind]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["id"] == slug)
            .unwrap()
            .clone()
    };
    let background = find("backgrounds", "soldier");
    let fighter = find("classes", "fighter");
    let skills: Vec<_> = fighter["skill_choices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| !background["skills"].as_array().unwrap().contains(s))
        .take(2)
        .collect();
    let weapons: Vec<_> = data["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| !i["weapon_melee"].is_null())
        .take(3)
        .map(|i| i["id"].clone())
        .collect();
    let style = data["feats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["is_fighting_style"] == true)
        .unwrap();
    let mut draft = json!({
        "name": "Bran", "species_id": "dwarf", "class_id": "fighter", "background_id": "soldier",
        "method": "standard_array",
        "scores": { "strength": 15, "dexterity": 13, "constitution": 14,
                    "intelligence": 8, "wisdom": 12, "charisma": 10 },
        "bonuses": { "kind": "three_ones" },
        "skills": skills, "equipment": { "kind": "gold" },
        "choices": { "class": { "weapon_masteries": weapons, "fighting_style": style["id"] } }
    });
    let uri = format!("{base}/characters");
    let response = call(&app, "POST", &uri, Some(draft.clone()), Some(&token)).await;
    let status = response.status();
    let body = json_body(response).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    let pdf = format!("{uri}/{}/pdf", body["id"].as_str().unwrap());
    let response = call(&app, "GET", &pdf, None, Some(&token)).await;
    assert_eq!(response.status(), StatusCode::OK);

    draft["skills"] = json!([]);
    let response = call(&app, "POST", &uri, Some(draft), Some(&token)).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}
