/*
 ** EPITECH PROJECT, 2026
 ** map_editor.rs
 ** File description:
 ** integration tests for map layers and pawns
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};

async fn post(app: &Router, token: &str, uri: &str, body: Value) -> Value {
    let response = call(app, "POST", uri, Some(body), Some(token)).await;

    assert_eq!(response.status(), StatusCode::CREATED, "{uri}");
    json_body(response).await
}

async fn setup_map(app: &Router, token: &str) -> String {
    let campaign = post(app, token, "/campaigns", json!({ "name": "Matrice" })).await;
    let maps = format!("/campaigns/{}/maps", campaign["id"].as_str().unwrap());
    let body = json!({ "name": "Crypt", "width": 10, "height": 8 });
    let map = post(app, token, &maps, body).await;

    format!("{maps}/{}", map["id"].as_str().unwrap())
}

#[tokio::test]
async fn test_deleting_a_layer_keeps_its_pawns() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let map = setup_map(&app, &token).await;
    let layer = post(
        &app,
        &token,
        &format!("{map}/layers"),
        json!({ "name": "A" }),
    )
    .await;
    let pawn = json!({ "name": "Orc", "x": 1, "y": 1, "layer_id": layer["id"] });
    post(&app, &token, &format!("{map}/pawns"), pawn).await;

    let uri = format!("{map}/layers/{}", layer["id"].as_str().unwrap());
    let response = call(&app, "DELETE", &uri, None, Some(&token)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = call(&app, "GET", &format!("{map}/pawns"), None, Some(&token)).await;
    let pawns = json_body(response).await;
    assert_eq!(pawns[0]["name"], "Orc");
    assert_eq!(pawns[0]["layer_id"], Value::Null);
}

#[tokio::test]
async fn test_pawn_stays_in_the_map_and_on_its_own_layers() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let map = setup_map(&app, &token).await;
    let other = setup_map(&app, &token).await;
    let foreign = post(
        &app,
        &token,
        &format!("{other}/layers"),
        json!({ "name": "B" }),
    )
    .await;
    let invalid = [
        json!({ "name": "Orc", "x": 10, "y": 0 }),
        json!({ "name": "Orc", "x": 0, "y": 0, "layer_id": foreign["id"] }),
    ];

    for body in invalid {
        let response = call(
            &app,
            "POST",
            &format!("{map}/pawns"),
            Some(body),
            Some(&token),
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[tokio::test]
async fn test_players_cannot_use_the_editor_routes() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let map = setup_map(&app, &gm).await;
    let stranger = register_and_login(&app).await;

    for uri in [format!("{map}/layers"), format!("{map}/pawns")] {
        let response = call(&app, "GET", &uri, None, Some(&stranger)).await;
        assert!(response.status().is_client_error());
    }
}
