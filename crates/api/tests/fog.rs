/*
 ** EPITECH PROJECT, 2026
 ** fog.rs
 ** File description:
 ** integration tests for the fog of war
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (StatusCode, Value) {
    let response = call(app, method, uri, body, Some(token)).await;
    let status = response.status();

    (status, json_body(response).await)
}

async fn create_campaign(app: &Router, token: &str) -> String {
    let payload = json!({ "name": "Matrice" });
    let (status, body) = send(app, "POST", "/campaigns", Some(payload), token).await;

    assert_eq!(status, StatusCode::CREATED);
    body["id"].as_str().unwrap().to_string()
}

async fn create_map(
    app: &Router,
    token: &str,
    campaign_id: &str,
    width: i32,
    height: i32,
) -> String {
    let payload = json!({ "name": "Crypt", "width": width, "height": height });
    let uri = format!("/campaigns/{campaign_id}/maps");
    let (status, body) = send(app, "POST", &uri, Some(payload), token).await;

    assert_eq!(status, StatusCode::CREATED);
    body["id"].as_str().unwrap().to_string()
}

async fn join_campaign(app: &Router, gm: &str, campaign_id: &str) -> String {
    let player = register_and_login(app).await;
    let invite_uri = format!("/campaigns/{campaign_id}/invites");
    let (_, invite) = send(app, "POST", &invite_uri, None, gm).await;
    let join = json!({ "code": invite["code"].as_str().unwrap() });
    let (status, _) = send(app, "POST", "/campaigns/join", Some(join), &player).await;

    assert_eq!(status, StatusCode::CREATED);
    player
}

fn fog_uri(campaign_id: &str, map_id: &str, action: &str) -> String {
    format!("/campaigns/{campaign_id}/maps/{map_id}/fog{action}")
}

async fn set_walls(app: &Router, gm: &str, campaign_id: &str, map_id: &str, walls: Value) {
    let uri = format!("/campaigns/{campaign_id}/maps/{map_id}");
    let (status, _) = send(app, "PATCH", &uri, Some(json!({ "walls": walls })), gm).await;

    assert_eq!(status, StatusCode::OK);
}

async fn fog_layers(pool: &PgPool, map_id: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM map_layers WHERE map_id = $1 AND layer_type = 'fog'")
        .bind(Uuid::parse_str(map_id).unwrap())
        .fetch_one(pool)
        .await
        .unwrap()
}

fn run(y: i32, x1: i32, x2: i32) -> Value {
    json!({ "y": y, "x1": x1, "x2": x2 })
}

#[tokio::test]
async fn test_a_new_map_is_fully_hidden_and_reading_creates_nothing() {
    let pool = setup_test_pool().await;
    let app = create_app(pool.clone());
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let (status, fog) = send(&app, "GET", &fog_uri(&campaign_id, &map_id, ""), None, &gm).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["map_id"], map_id.as_str());
    assert_eq!(
        (fog["width"].as_i64(), fog["height"].as_i64()),
        (Some(10), Some(8))
    );
    assert_eq!(fog["revealed"], json!([]));
    assert_eq!(fog_layers(&pool, &map_id).await, 0);
}

#[tokio::test]
async fn test_game_master_reveals_and_members_see_the_result() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let player = join_campaign(&app, &gm, &campaign_id).await;
    let payload = json!({
        "rects": [{ "x1": 3, "y1": 2, "x2": 1, "y2": 1 }],
        "cells": [{ "x": 9, "y": 7 }]
    });
    let (status, fog) = send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/reveal"),
        Some(payload),
        &gm,
    )
    .await;
    let expected = json!([run(1, 1, 3), run(2, 1, 3), run(7, 9, 9)]);

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["revealed"], expected);
    let (status, seen) = send(
        &app,
        "GET",
        &fog_uri(&campaign_id, &map_id, ""),
        None,
        &player,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(seen["revealed"], expected);
}

#[tokio::test]
async fn test_hide_covers_cells_again() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let reveal = json!({ "rects": [{ "x1": 0, "y1": 0, "x2": 4, "y2": 0 }] });
    let hide = json!({ "cells": [{ "x": 2, "y": 0 }] });

    send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/reveal"),
        Some(reveal),
        &gm,
    )
    .await;
    let (status, fog) = send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/hide"),
        Some(hide),
        &gm,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["revealed"], json!([run(0, 0, 1), run(0, 3, 4)]));
}

#[tokio::test]
async fn test_all_reveals_and_hides_the_whole_map() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 4, 3).await;
    let all = json!({ "all": true });
    let (_, revealed) = send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/reveal"),
        Some(all.clone()),
        &gm,
    )
    .await;
    let (_, hidden) = send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/hide"),
        Some(all),
        &gm,
    )
    .await;

    assert_eq!(
        revealed["revealed"],
        json!([run(0, 0, 3), run(1, 0, 3), run(2, 0, 3)])
    );
    assert_eq!(hidden["revealed"], json!([]));
}

#[tokio::test]
async fn test_only_the_game_master_can_change_the_fog() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 5, 5).await;
    let player = join_campaign(&app, &gm, &campaign_id).await;
    let outsider = register_and_login(&app).await;
    let changes = [
        ("/reveal", json!({ "all": true })),
        ("/hide", json!({ "all": true })),
        (
            "/reveal-from-sight",
            json!({ "viewpoints": [{ "x": 0, "y": 0 }] }),
        ),
    ];

    for (action, body) in changes {
        let uri = fog_uri(&campaign_id, &map_id, action);
        let (status, _) = send(&app, "POST", &uri, Some(body.clone()), &player).await;

        assert_eq!(status, StatusCode::FORBIDDEN, "{action} as a player");
        let anonymous = call(&app, "POST", &uri, Some(body), None).await;

        assert_eq!(
            anonymous.status(),
            StatusCode::UNAUTHORIZED,
            "{action} anonymous"
        );
    }
    let uri = fog_uri(&campaign_id, &map_id, "");
    let (status, fog) = send(&app, "GET", &uri, None, &gm).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["revealed"], json!([]));
    assert_eq!(
        send(&app, "GET", &uri, None, &outsider).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(&app, "GET", &uri, None, None).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn test_invalid_changes_are_rejected_and_leave_the_fog_untouched() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let invalid = [
        json!({}),
        json!({ "cells": [] }),
        json!({ "all": true, "cells": [{ "x": 0, "y": 0 }] }),
        json!({ "cells": [{ "x": 10, "y": 0 }] }),
        json!({ "cells": [{ "x": 0, "y": -1 }] }),
        json!({ "rects": [{ "x1": 0, "y1": 0, "x2": 3, "y2": 8 }] }),
        // The first cell is valid: the whole request must still be refused.
        json!({ "cells": [{ "x": 0, "y": 0 }, { "x": 99, "y": 0 }] }),
    ];

    for action in ["/reveal", "/hide"] {
        for payload in &invalid {
            let uri = fog_uri(&campaign_id, &map_id, action);
            let (status, _) = send(&app, "POST", &uri, Some(payload.clone()), &gm).await;

            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "{action} {payload}"
            );
        }
    }
    let (_, fog) = send(&app, "GET", &fog_uri(&campaign_id, &map_id, ""), None, &gm).await;

    assert_eq!(fog["revealed"], json!([]));
}

#[tokio::test]
async fn test_unknown_or_foreign_maps_are_not_found() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let other_campaign = create_campaign(&app, &gm).await;
    let foreign_map = create_map(&app, &gm, &other_campaign, 5, 5).await;
    let unknown = Uuid::new_v4().to_string();

    for map_id in [unknown.as_str(), "not-a-uuid", foreign_map.as_str()] {
        let (status, _) = send(&app, "GET", &fog_uri(&campaign_id, map_id, ""), None, &gm).await;
        let reveal = fog_uri(&campaign_id, map_id, "/reveal");
        let (changed, _) = send(&app, "POST", &reveal, Some(json!({ "all": true })), &gm).await;

        assert_eq!(status, StatusCode::NOT_FOUND, "GET {map_id}");
        assert_eq!(changed, StatusCode::NOT_FOUND, "POST {map_id}");
    }
}

#[tokio::test]
async fn test_reveal_from_sight_stops_at_walls_and_closed_doors() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 5, 1).await;
    let door = |state: &str| json!([{ "x": 2, "y": 0, "orientation": "vertical", "kind": "door", "state": state }]);
    let uri = fog_uri(&campaign_id, &map_id, "/reveal-from-sight");
    let from_start = json!({ "viewpoints": [{ "x": 0, "y": 0 }] });

    set_walls(&app, &gm, &campaign_id, &map_id, door("closed")).await;
    let (status, fog) = send(&app, "POST", &uri, Some(from_start.clone()), &gm).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["revealed"], json!([run(0, 0, 1)]));
    set_walls(&app, &gm, &campaign_id, &map_id, door("open")).await;
    let (_, fog) = send(&app, "POST", &uri, Some(from_start), &gm).await;

    assert_eq!(fog["revealed"], json!([run(0, 0, 4)]));
}

#[tokio::test]
async fn test_reveal_from_sight_merges_viewpoints_and_keeps_earlier_reveals() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let manual = json!({ "cells": [{ "x": 9, "y": 7 }] });
    let party = json!({ "viewpoints": [
        { "x": 5, "y": 4, "max_distance": 1 },
        { "x": 0, "y": 0, "max_distance": 0 }
    ]});

    send(
        &app,
        "POST",
        &fog_uri(&campaign_id, &map_id, "/reveal"),
        Some(manual),
        &gm,
    )
    .await;
    let uri = fog_uri(&campaign_id, &map_id, "/reveal-from-sight");
    let (status, fog) = send(&app, "POST", &uri, Some(party.clone()), &gm).await;
    let expected = json!([
        run(0, 0, 0),
        run(3, 4, 6),
        run(4, 4, 6),
        run(5, 4, 6),
        run(7, 9, 9)
    ]);

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fog["revealed"], expected);
    let (_, again) = send(&app, "POST", &uri, Some(party), &gm).await;

    assert_eq!(again["revealed"], expected);
}

#[tokio::test]
async fn test_reveal_from_sight_validation() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 5, 5).await;
    let too_many: Vec<Value> = (0..51).map(|_| json!({ "x": 0, "y": 0 })).collect();
    let invalid = [
        json!({ "viewpoints": [] }),
        json!({ "viewpoints": too_many }),
        // The first viewpoint is valid: nothing must be revealed.
        json!({ "viewpoints": [{ "x": 0, "y": 0 }, { "x": 5, "y": 0 }] }),
        json!({ "viewpoints": [{ "x": -1, "y": 0 }] }),
    ];
    let uri = fog_uri(&campaign_id, &map_id, "/reveal-from-sight");

    for payload in invalid {
        let (status, _) = send(&app, "POST", &uri, Some(payload.clone()), &gm).await;

        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            payload.to_string().chars().take(80).collect::<String>()
        );
    }
    let (_, fog) = send(&app, "GET", &fog_uri(&campaign_id, &map_id, ""), None, &gm).await;

    assert_eq!(fog["revealed"], json!([]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn test_simultaneous_reveals_are_all_kept() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 8).await;
    let uri = fog_uri(&campaign_id, &map_id, "/reveal");
    let tasks: Vec<_> = (0..20)
        .map(|i| {
            let (app, uri, gm) = (app.clone(), uri.clone(), gm.clone());
            let body = json!({ "cells": [{ "x": i % 10, "y": i / 10 }] });

            tokio::spawn(async move {
                call(&app, "POST", &uri, Some(body), Some(&gm))
                    .await
                    .status()
            })
        })
        .collect();

    for task in tasks {
        assert_eq!(task.await.unwrap(), StatusCode::OK);
    }
    let (_, fog) = send(&app, "GET", &fog_uri(&campaign_id, &map_id, ""), None, &gm).await;

    assert_eq!(fog["revealed"], json!([run(0, 0, 9), run(1, 0, 9)]));
}

#[tokio::test]
async fn test_a_map_has_one_fog_layer_and_deleting_the_map_removes_it() {
    let pool = setup_test_pool().await;
    let app = create_app(pool.clone());
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 5, 5).await;
    let reveal = fog_uri(&campaign_id, &map_id, "/reveal");

    for x in 0..3 {
        let body = json!({ "cells": [{ "x": x, "y": 0 }] });

        assert_eq!(
            send(&app, "POST", &reveal, Some(body), &gm).await.0,
            StatusCode::OK
        );
    }
    assert_eq!(fog_layers(&pool, &map_id).await, 1);
    let delete = call(
        &app,
        "DELETE",
        &format!("/campaigns/{campaign_id}/maps/{map_id}"),
        None,
        Some(&gm),
    )
    .await;

    assert_eq!(delete.status(), StatusCode::NO_CONTENT);
    assert_eq!(fog_layers(&pool, &map_id).await, 0);
}
