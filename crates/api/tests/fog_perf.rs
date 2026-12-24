/*
 ** EPITECH PROJECT, 2026
 ** fog_perf.rs
 ** File description:
 ** end-to-end timings of the fog routes (ignored by default)
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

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

const SIZE: i32 = 200;
const ROUNDS: usize = 20;
const WARM_UP: usize = 3;
const BUDGET: Duration = Duration::from_secs(2);

fn walls() -> Value {
    let mut state: u64 = 42;
    let mut next = |bound: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % bound
    };
    let mut edges = Vec::new();

    for y in 0..SIZE {
        for x in 0..SIZE {
            for orientation in ["vertical", "horizontal"] {
                if next(100) < 5 {
                    edges.push(
                        json!({ "x": x, "y": y, "orientation": orientation, "kind": "wall" }),
                    );
                }
            }
        }
    }
    Value::Array(edges)
}

async fn timed(
    app: &Router,
    label: &str,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> Duration {
    let mut times = Vec::new();

    for _ in 0..WARM_UP {
        send(app, method, uri, body.clone(), token).await;
    }

    for _ in 0..ROUNDS {
        let started = Instant::now();
        let (status, _) = send(app, method, uri, body.clone(), token).await;

        times.push(started.elapsed());
        assert_eq!(status, StatusCode::OK);
    }
    times.sort();
    println!(
        "{label:<44} median {:>9.2?}  max {:>9.2?}",
        times[ROUNDS / 2],
        times[ROUNDS - 1]
    );
    times[ROUNDS / 2]
}

#[tokio::test]
#[ignore = "timing run, needs a quiet machine; see docs/developer/maps.md"]
async fn test_fog_routes_on_a_full_size_map() {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;
    let map_id = create_map(&app, &gm, &campaign_id, SIZE, SIZE).await;
    let map_uri = format!("/campaigns/{campaign_id}/maps/{map_id}");
    let (status, _) = send(
        &app,
        "PATCH",
        &map_uri,
        Some(json!({ "walls": walls() })),
        &gm,
    )
    .await;
    let viewpoints = |count: i32| {
        let points: Vec<Value> = (0..count)
            .map(|i| json!({ "x": (i * 37) % SIZE, "y": (i * 91) % SIZE }))
            .collect();

        json!({ "viewpoints": points })
    };

    assert_eq!(status, StatusCode::OK);
    println!(
        "{SIZE}x{SIZE} map, 5 % walls, {ROUNDS} requests each (HTTP layer, auth and Postgres included)"
    );
    let reveal = format!("{map_uri}/fog/reveal-from-sight");
    let party = timed(
        &app,
        "reveal-from-sight, 6 viewpoints",
        "POST",
        &reveal,
        Some(viewpoints(6)),
        &gm,
    )
    .await;
    let limit = timed(
        &app,
        "reveal-from-sight, 50 viewpoints",
        "POST",
        &reveal,
        Some(viewpoints(50)),
        &gm,
    )
    .await;
    let read = timed(&app, "GET fog", "GET", &format!("{map_uri}/fog"), None, &gm).await;
    let manual = timed(
        &app,
        "reveal, one 100x100 rectangle",
        "POST",
        &format!("{map_uri}/fog/reveal"),
        Some(json!({ "rects": [{ "x1": 0, "y1": 0, "x2": 99, "y2": 99 }] })),
        &gm,
    )
    .await;

    for median in [party, limit, read, manual] {
        assert!(median < BUDGET, "{median:?} is over the {BUDGET:?} budget");
    }
}
