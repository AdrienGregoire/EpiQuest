/*
 ** EPITECH PROJECT, 2026
 ** probability.rs
 ** File description:
 ** Integration tests for the probability display route
 */

mod common;

use api::create_app;
use axum::http::StatusCode;
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::json;

#[tokio::test]
async fn test_probability_of_2d6_plus_3() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let payload = json!({ "notation": "2d6+3" });
    let response = call(
        &app,
        "POST",
        "/dice/probability",
        Some(payload),
        Some(&token),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;

    assert_eq!(body["notation"], "2d6+3");
    assert_eq!(body["min"], 5);
    assert_eq!(body["max"], 15);
    assert!((body["mean"].as_f64().unwrap() - 10.0).abs() < 1e-9);
    assert_eq!(body["distribution"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn test_probability_of_exploding_die_has_no_max() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;
    let payload = json!({ "notation": "1d6!" });
    let response = call(
        &app,
        "POST",
        "/dice/probability",
        Some(payload),
        Some(&token),
    )
    .await;

    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;

    assert_eq!(body["min"], 1);
    assert!(body["max"].is_null());
}

#[tokio::test]
async fn test_probability_rejects_bad_notations() {
    let app = create_app(setup_test_pool().await);
    let token = register_and_login(&app).await;

    for notation in ["", "xyz", "100d1000", &"1d6+".repeat(40)] {
        let payload = json!({ "notation": notation });
        let response = call(
            &app,
            "POST",
            "/dice/probability",
            Some(payload),
            Some(&token),
        )
        .await;

        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "notation {notation:?}"
        );
    }
}

#[tokio::test]
async fn test_probability_requires_authentication() {
    let app = create_app(setup_test_pool().await);
    let payload = json!({ "notation": "2d6" });
    let response = call(&app, "POST", "/dice/probability", Some(payload), None).await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
