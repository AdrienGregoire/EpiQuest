/*
 ** EPITECH PROJECT, 2026
 ** player_view.rs
 ** File description:
 ** integration tests for the player view projection
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};

struct Table {
    app: Router,
    gm: String,
    player: String,
    outsider: String,
    base: String,
}

async fn send(
    t: &Table,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (StatusCode, Value) {
    let response = call(&t.app, method, uri, body, Some(token)).await;
    let status = response.status();

    (status, json_body(response).await)
}

async fn table() -> Table {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let player = register_and_login(&app).await;
    let outsider = register_and_login(&app).await;
    let mut t = Table {
        app,
        gm,
        player,
        outsider,
        base: String::new(),
    };

    let (_, campaign) = send(
        &t,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Vue joueurs" })),
        &t.gm.clone(),
    )
    .await;
    let campaign_id = campaign["id"].as_str().unwrap().to_string();
    let (_, invite) = send(
        &t,
        "POST",
        &format!("/campaigns/{campaign_id}/invites"),
        None,
        &t.gm.clone(),
    )
    .await;
    let join = json!({ "code": invite["code"].as_str().unwrap() });
    let (status, _) = send(&t, "POST", "/campaigns/join", Some(join), &t.player.clone()).await;

    assert_eq!(status, StatusCode::CREATED);
    let (status, map) = send(
        &t,
        "POST",
        &format!("/campaigns/{campaign_id}/maps"),
        Some(json!({ "name": "Crypte", "width": 10, "height": 10 })),
        &t.gm.clone(),
    )
    .await;

    assert_eq!(status, StatusCode::CREATED);
    t.base = format!(
        "/campaigns/{campaign_id}/maps/{}",
        map["id"].as_str().unwrap()
    );
    t
}

async fn gm_patch_map(t: &Table, body: Value) {
    let (status, _) = send(t, "PATCH", &t.base, Some(body), &t.gm).await;

    assert_eq!(status, StatusCode::OK);
}

async fn gm_pawn(t: &Table, name: &str, x: i32, y: i32, visible: bool) {
    let body = json!({ "name": name, "x": x, "y": y, "visible_to_players": visible });
    let (status, _) = send(t, "POST", &format!("{}/pawns", t.base), Some(body), &t.gm).await;

    assert_eq!(status, StatusCode::CREATED);
}

async fn reveal(t: &Table, x1: i32, y1: i32, x2: i32, y2: i32) {
    let body = json!({ "rects": [{ "x1": x1, "y1": y1, "x2": x2, "y2": y2 }] });
    let (status, _) = send(
        t,
        "POST",
        &format!("{}/fog/reveal", t.base),
        Some(body),
        &t.gm,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
}

fn names(view: &Value) -> Vec<&str> {
    view["pawns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn test_player_view_never_contains_pawns_under_the_fog_or_hidden() {
    let t = table().await;

    gm_pawn(&t, "Thorin", 1, 1, true).await;
    gm_pawn(&t, "Goblin caché", 2, 2, false).await;
    gm_pawn(&t, "Ogre sous le brouillard", 8, 8, true).await;
    reveal(&t, 0, 0, 4, 4).await;

    let (status, view) = send(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;
    let raw = view.to_string();

    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&view), ["Thorin"]);
    assert!(!raw.contains("Goblin"));
    assert!(!raw.contains("Ogre"));
    assert!(!raw.contains("visible_to_players"));
    assert!(!raw.contains("layer_id"));
}

#[tokio::test]
async fn test_player_view_only_sends_revealed_terrain_and_walls() {
    let t = table().await;

    gm_patch_map(
        &t,
        json!({
            "cells": [
                { "x": 1, "y": 1, "blocks_sight": true },
                { "x": 8, "y": 8, "blocks_sight": true }
            ],
            "walls": [
                { "x": 2, "y": 1, "orientation": "vertical", "kind": "wall" },
                {
                    "x": 8,
                    "y": 8,
                    "orientation": "horizontal",
                    "kind": "door",
                    "state": "closed"
                }
            ]
        }),
    )
    .await;
    reveal(&t, 0, 0, 3, 3).await;

    let (_, view) = send(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;

    assert_eq!(view["map"]["cells"].as_array().unwrap().len(), 1);
    assert_eq!(view["map"]["walls"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_get_map_is_filtered_for_players_but_complete_for_the_gm() {
    let t = table().await;

    gm_patch_map(
        &t,
        json!({ "cells": [{ "x": 8, "y": 8, "blocks_movement": true }] }),
    )
    .await;
    reveal(&t, 0, 0, 2, 2).await;

    let (_, as_player) = send(&t, "GET", &t.base, None, &t.player).await;
    let (_, as_gm) = send(&t, "GET", &t.base, None, &t.gm).await;

    assert!(as_player["cells"].as_array().unwrap().is_empty());
    assert_eq!(as_gm["cells"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn test_player_view_is_closed_to_non_members() {
    let t = table().await;
    let (status, _) = send(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.outsider,
    )
    .await;

    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_a_fully_hidden_map_sends_nothing() {
    let t = table().await;

    gm_pawn(&t, "Thorin", 1, 1, true).await;
    gm_patch_map(
        &t,
        json!({ "cells": [{ "x": 1, "y": 1, "blocks_sight": true }] }),
    )
    .await;

    let (_, view) = send(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;

    assert!(view["pawns"].as_array().unwrap().is_empty());
    assert!(view["map"]["cells"].as_array().unwrap().is_empty());
    assert!(view["fog"]["revealed"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_player_view_hides_the_pawns_of_a_hidden_layer() {
    let t = table().await;
    let layers = format!("{}/layers", t.base);
    let (status, layer) = send(
        &t,
        "POST",
        &layers,
        Some(json!({ "name": "Pièges", "z_index": 1 })),
        &t.gm,
    )
    .await;
    let layer_id = layer["id"].as_str().unwrap().to_string();

    assert_eq!(status, StatusCode::CREATED);
    let trap = json!({ "name": "Piège", "x": 1, "y": 1, "layer_id": layer_id });
    let (status, _) = send(&t, "POST", &format!("{}/pawns", t.base), Some(trap), &t.gm).await;

    assert_eq!(status, StatusCode::CREATED);
    gm_pawn(&t, "Thorin", 2, 2, true).await;
    reveal(&t, 0, 0, 4, 4).await;
    let view_uri = format!("{}/player-view", t.base);
    let (_, shown) = send(&t, "GET", &view_uri, None, &t.player).await;

    assert_eq!(names(&shown), ["Piège", "Thorin"]);
    let hide = json!({ "visible": false });
    let (status, _) = send(
        &t,
        "PATCH",
        &format!("{layers}/{layer_id}"),
        Some(hide),
        &t.gm,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    let (_, hidden) = send(&t, "GET", &view_uri, None, &t.player).await;

    assert_eq!(names(&hidden), ["Thorin"]);
    assert!(!hidden.to_string().contains("Piège"));
    let (_, all) = send(&t, "GET", &format!("{}/pawns", t.base), None, &t.gm).await;

    assert_eq!(all.as_array().unwrap().len(), 2);
}
