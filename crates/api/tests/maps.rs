/*
 ** EPITECH PROJECT, 2026
 ** maps.rs
 ** File description:
 ** integration tests for map CRUD
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};

async fn create_campaign(app: &Router, token: &str) -> String {
    let payload = json!({ "name": "Matrice" });
    let response = call(app, "POST", "/campaigns", Some(payload), Some(token)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn create_map(app: &Router, token: &str, campaign_id: &str) -> Value {
    let payload = json!({ "name": "  Crypt  ", "width": 10, "height": 8 });
    let uri = format!("/campaigns/{campaign_id}/maps");
    let response = call(app, "POST", &uri, Some(payload), Some(token)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

fn map_uri(campaign_id: &str, map: &Value) -> String {
    format!(
        "/campaigns/{campaign_id}/maps/{}",
        map["id"].as_str().unwrap()
    )
}

#[tokio::test]
async fn test_create_map_applies_defaults_and_trims_name() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;

    assert_eq!(map["name"], "Crypt");
    assert_eq!(map["campaign_id"], campaign_id.as_str());
    assert_eq!(map["grid_size"], 70);
    assert_eq!(map["cells"], json!([]));
    assert_eq!(map["walls"], json!([]));
}

#[tokio::test]
async fn test_create_map_validation() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let uri = format!("/campaigns/{campaign_id}/maps");
    let invalid = [
        json!({ "name": " ", "width": 5, "height": 5 }),
        json!({ "name": "A", "width": 0, "height": 5 }),
        json!({ "name": "A", "width": 5, "height": 201 }),
        json!({ "name": "A", "width": 5, "height": 5, "grid_size": 1 }),
        json!({ "name": "A", "width": 5, "height": 5, "background_url": "javascript:x" }),
    ];

    for payload in invalid {
        let response = call(&app, "POST", &uri, Some(payload.clone()), Some(&token)).await;

        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{payload}"
        );
    }
}

#[tokio::test]
async fn test_players_can_read_maps_but_not_change_them() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let player = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let invite_uri = format!("/campaigns/{campaign_id}/invites");
    let invite = call(&app, "POST", &invite_uri, None, Some(&gm)).await;
    let code = json_body(invite).await["code"]
        .as_str()
        .unwrap()
        .to_string();
    let join = json!({ "code": code });
    let joined = call(&app, "POST", "/campaigns/join", Some(join), Some(&player)).await;

    assert_eq!(joined.status(), StatusCode::CREATED);
    let map = create_map(&app, &gm, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);
    let list_uri = format!("/campaigns/{campaign_id}/maps");

    assert_eq!(
        call(&app, "GET", &uri, None, Some(&player)).await.status(),
        StatusCode::OK
    );
    let list = json_body(call(&app, "GET", &list_uri, None, Some(&player)).await).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert!(list[0].get("cells").is_none());
    let patch = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({ "name": "X" })),
        Some(&player),
    )
    .await;
    assert_eq!(patch.status(), StatusCode::FORBIDDEN);
    let delete = call(&app, "DELETE", &uri, None, Some(&player)).await;
    assert_eq!(delete.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_update_map_cells_name_and_background() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);
    let payload = json!({
        "name": "Deep crypt",
        "background_url": "https://cdn.test/crypt.png",
        "cells": [
            { "x": 2, "y": 3, "blocks_movement": true, "blocks_sight": true },
            { "x": 4, "y": 4 }
        ]
    });
    let response = call(&app, "PATCH", &uri, Some(payload), Some(&token)).await;

    assert_eq!(response.status(), StatusCode::OK);
    let updated = json_body(response).await;
    assert_eq!(updated["name"], "Deep crypt");
    assert_eq!(updated["background_url"], "https://cdn.test/crypt.png");
    assert_eq!(updated["cells"].as_array().unwrap().len(), 1);
    assert_eq!(updated["cells"][0]["blocks_sight"], true);
    assert_eq!(updated["walls"], json!([]));

    let cleared = json!({ "background_url": "" });
    let response = call(&app, "PATCH", &uri, Some(cleared), Some(&token)).await;
    let body = json_body(response).await;
    assert!(body["background_url"].is_null());
    assert_eq!(body["cells"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_update_map_walls_and_doors() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);
    let walls = json!([
        { "x": 1, "y": 0, "orientation": "vertical", "kind": "wall" },
        { "x": 0, "y": 1, "orientation": "horizontal", "kind": "door", "state": "closed" }
    ]);

    let updated = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({
            "cells": [{ "x": 1, "y": 1, "terrain": 2 }],
            "walls": walls
        })),
        Some(&token),
    )
    .await;

    assert_eq!(updated.status(), StatusCode::OK);
    let body = json_body(updated).await;
    assert_eq!(body["walls"].as_array().unwrap().len(), 2);
    assert_eq!(
        body["walls"],
        json!([
            {
                "x": 0,
                "y": 1,
                "orientation": "horizontal",
                "kind": "door",
                "state": "closed"
            },
            { "x": 1, "y": 0, "orientation": "vertical", "kind": "wall" }
        ])
    );
    assert_eq!(body["cells"][0]["terrain"], 2);

    let updated_cells = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({ "cells": [{ "x": 2, "y": 2, "terrain": 3 }] })),
        Some(&token),
    )
    .await;
    assert_eq!(updated_cells.status(), StatusCode::OK);
    let body = json_body(updated_cells).await;
    assert_eq!(body["walls"].as_array().unwrap().len(), 2);
    assert_eq!(body["cells"][0]["terrain"], 3);

    let opened = call(
        &app,
        "PATCH",
        &uri,
        Some(json!({
            "walls": [
                { "x": 0, "y": 1, "orientation": "horizontal", "kind": "door", "state": "open" }
            ]
        })),
        Some(&token),
    )
    .await;

    assert_eq!(opened.status(), StatusCode::OK);
    let body = json_body(opened).await;
    assert_eq!(
        body["walls"],
        json!([
            { "x": 0, "y": 1, "orientation": "horizontal", "kind": "door", "state": "open" }
        ])
    );
    assert_eq!(body["cells"][0]["terrain"], 3);
}

#[tokio::test]
async fn test_update_map_rejects_wall_edges_outside_map() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);
    let outside = json!({
        "walls": [
            { "x": 10, "y": 0, "orientation": "horizontal", "kind": "wall" }
        ]
    });

    let response = call(&app, "PATCH", &uri, Some(outside), Some(&token)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let unknown_kind = json!({
        "walls": [
            { "x": 0, "y": 0, "orientation": "vertical", "kind": "window" }
        ]
    });
    let response = call(&app, "PATCH", &uri, Some(unknown_kind), Some(&token)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_update_map_rejects_cells_outside_the_map() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);
    let outside = json!({ "cells": [{ "x": 10, "y": 0, "blocks_sight": true }] });
    let response = call(&app, "PATCH", &uri, Some(outside), Some(&token)).await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let empty = call(&app, "PATCH", &uri, Some(json!({})), Some(&token)).await;
    assert_eq!(empty.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_map_is_not_reachable_through_another_campaign() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let first = create_campaign(&app, &token).await;
    let second = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &first).await;
    let uri = map_uri(&second, &map);

    assert_eq!(
        call(&app, "GET", &uri, None, Some(&token)).await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "DELETE", &uri, None, Some(&token))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let bad_id = format!("/campaigns/{first}/maps/not-a-uuid");
    assert_eq!(
        call(&app, "GET", &bad_id, None, Some(&token))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn test_delete_map() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &token).await;
    let map = create_map(&app, &token, &campaign_id).await;
    let uri = map_uri(&campaign_id, &map);

    assert_eq!(
        call(&app, "DELETE", &uri, None, Some(&token))
            .await
            .status(),
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        call(&app, "GET", &uri, None, Some(&token)).await.status(),
        StatusCode::NOT_FOUND
    );
}
