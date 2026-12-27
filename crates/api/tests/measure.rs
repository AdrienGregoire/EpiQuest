/*
 ** EPITECH PROJECT, 2026
 ** measure.rs
 ** File description:
 ** integration tests for distances and area-of-effect templates
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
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

fn uri(campaign_id: &str, map_id: &str, action: &str) -> String {
    format!("/campaigns/{campaign_id}/maps/{map_id}/{action}")
}

async fn set_walls(app: &Router, gm: &str, campaign_id: &str, map_id: &str, walls: Value) {
    let uri = format!("/campaigns/{campaign_id}/maps/{map_id}");
    let (status, _) = send(app, "PATCH", &uri, Some(json!({ "walls": walls })), gm).await;

    assert_eq!(status, StatusCode::OK);
}

fn run(y: i32, x1: i32, x2: i32) -> Value {
    json!({ "y": y, "x1": x1, "x2": x2 })
}

#[tokio::test]
async fn test_measure_uses_5_ft_squares_and_the_chosen_diagonal_rule() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 10).await;
    let player = join_campaign(&app, &gm, &campaign_id).await;
    let target = uri(&campaign_id, &map_id, "measure");
    let simple = json!({ "from": { "x": 0, "y": 0 }, "to": { "x": 4, "y": 4 } });
    let alternate =
        json!({ "from": { "x": 0, "y": 0 }, "to": { "x": 4, "y": 4 }, "diagonals": "alternate" });

    // Any member can measure.
    let (status, body) = send(&app, "POST", &target, Some(simple), &player).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "squares": 4, "feet": 20 }));
    let (_, body) = send(&app, "POST", &target, Some(alternate), &gm).await;

    assert_eq!(body, json!({ "squares": 6, "feet": 30 }));
}

#[tokio::test]
async fn test_measure_rejects_cells_outside_the_map_and_unknown_rules() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 10).await;
    let target = uri(&campaign_id, &map_id, "measure");
    let outside = json!({ "from": { "x": 0, "y": 0 }, "to": { "x": 10, "y": 0 } });
    let unknown =
        json!({ "from": { "x": 0, "y": 0 }, "to": { "x": 1, "y": 0 }, "diagonals": "euclid" });
    let (status, _) = send(&app, "POST", &target, Some(outside), &gm).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let response = call(&app, "POST", &target, Some(unknown), Some(&gm)).await;

    assert!(response.status().is_client_error());
}

#[tokio::test]
async fn test_template_sphere_line_cone_and_cube() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 20, 20).await;
    let target = uri(&campaign_id, &map_id, "template");
    let ask = |payload: Value| {
        let (app, target, gm) = (app.clone(), target.clone(), gm.clone());
        async move { send(&app, "POST", &target, Some(payload), &gm).await }
    };

    let (status, sphere) = ask(json!({
        "shape": "sphere", "radius_ft": 20, "origin": { "x": 10, "y": 10 }
    }))
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sphere["count"], 49);
    assert_eq!(sphere["runs"][1], run(7, 8, 12));

    let (_, line) = ask(json!({
        "shape": "line", "length_ft": 30, "width_ft": 5,
        "origin": { "x": 2, "y": 3 }, "target": { "x": 9, "y": 3 }
    }))
    .await;
    assert_eq!(line, json!({ "count": 6, "runs": [run(3, 3, 8)] }));

    let (_, cone) = ask(json!({
        "shape": "cone", "length_ft": 15,
        "origin": { "x": 10, "y": 10 }, "target": { "x": 15, "y": 10 }
    }))
    .await;
    assert_eq!(cone["count"], 7);

    let (_, cube) = ask(json!({
        "shape": "cube", "size_ft": 15,
        "origin": { "x": 10, "y": 10 }, "target": { "x": 10, "y": 19 }
    }))
    .await;
    assert_eq!(
        cube,
        json!({ "count": 9, "runs": [run(11, 9, 11), run(12, 9, 11), run(13, 9, 11)] })
    );
}

#[tokio::test]
async fn test_template_stops_at_walls_unless_told_otherwise() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 1).await;
    let target = uri(&campaign_id, &map_id, "template");
    let wall = json!([{ "x": 3, "y": 0, "orientation": "vertical", "kind": "wall" }]);
    let line = json!({
        "shape": "line", "length_ft": 40, "width_ft": 5,
        "origin": { "x": 0, "y": 0 }, "target": { "x": 9, "y": 0 }
    });
    let mut ignoring = line.clone();

    ignoring["respect_walls"] = json!(false);
    set_walls(&app, &gm, &campaign_id, &map_id, wall).await;
    let (_, blocked) = send(&app, "POST", &target, Some(line), &gm).await;
    let (_, free) = send(&app, "POST", &target, Some(ignoring), &gm).await;

    assert_eq!(blocked["runs"], json!([run(0, 1, 2)]));
    assert_eq!(free["runs"], json!([run(0, 1, 8)]));
}

#[tokio::test]
async fn test_template_validation() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 10).await;
    let target = uri(&campaign_id, &map_id, "template");
    let invalid = [
        json!({ "shape": "cone", "length_ft": 15, "origin": { "x": 1, "y": 1 } }),
        json!({ "shape": "cone", "length_ft": 15, "origin": { "x": 1, "y": 1 }, "target": { "x": 1, "y": 1 } }),
        json!({ "shape": "sphere", "radius_ft": 0, "origin": { "x": 1, "y": 1 } }),
        json!({ "shape": "sphere", "radius_ft": 10, "origin": { "x": 10, "y": 1 } }),
        json!({ "shape": "cube", "size_ft": 12, "origin": { "x": 1, "y": 1 }, "target": { "x": 4, "y": 1 } }),
    ];

    for payload in invalid {
        let (status, _) = send(&app, "POST", &target, Some(payload.clone()), &gm).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{payload}");
    }
    let unknown = json!({ "shape": "pyramid", "origin": { "x": 1, "y": 1 } });
    let response = call(&app, "POST", &target, Some(unknown), Some(&gm)).await;

    assert!(response.status().is_client_error());
}

#[tokio::test]
async fn test_measure_and_template_need_authentication_membership_and_a_known_map() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let outsider = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, 10, 10).await;
    let measure = json!({ "from": { "x": 0, "y": 0 }, "to": { "x": 1, "y": 0 } });
    let template = json!({ "shape": "sphere", "radius_ft": 10, "origin": { "x": 1, "y": 1 } });
    let unknown_map = Uuid::new_v4().to_string();

    for (action, payload) in [("measure", &measure), ("template", &template)] {
        let target = uri(&campaign_id, &map_id, action);
        let anonymous = call(&app, "POST", &target, Some(payload.clone()), None).await;
        let (denied, _) = send(&app, "POST", &target, Some(payload.clone()), &outsider).await;
        let missing = uri(&campaign_id, &unknown_map, action);
        let (not_found, _) = send(&app, "POST", &missing, Some(payload.clone()), &gm).await;

        assert_eq!(anonymous.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(denied, StatusCode::FORBIDDEN);
        assert_eq!(not_found, StatusCode::NOT_FOUND);
    }
}
