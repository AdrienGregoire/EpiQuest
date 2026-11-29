/*
 ** EPITECH PROJECT, 2026
 ** roll_visibility.rs
 ** File description:
 ** integration tests for roll visibility and session history
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};

struct Table {
    app: Router,
    gm: String,
    alice: String,
    bob: String,
    stranger: String,
    campaign_id: String,
}

async fn create_campaign(app: &Router, token: &str) -> String {
    let payload = json!({ "name": "Visibilité" });
    let response = call(app, "POST", "/campaigns", Some(payload), Some(token)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn join(app: &Router, gm: &str, player: &str, campaign_id: &str) {
    let uri = format!("/campaigns/{campaign_id}/invites");
    let invite = call(app, "POST", &uri, None, Some(gm)).await;
    let code = json_body(invite).await["code"]
        .as_str()
        .unwrap()
        .to_string();
    let payload = json!({ "code": code });
    let response = call(app, "POST", "/campaigns/join", Some(payload), Some(player)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
}

async fn table() -> Table {
    let app = create_app(setup_test_pool().await);
    let gm = register_and_login(&app).await;
    let alice = register_and_login(&app).await;
    let bob = register_and_login(&app).await;
    let stranger = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;

    join(&app, &gm, &alice, &campaign_id).await;
    join(&app, &gm, &bob, &campaign_id).await;
    Table {
        app,
        gm,
        alice,
        bob,
        stranger,
        campaign_id,
    }
}

async fn roll_in(t: &Table, campaign_id: &str, token: &str, body: Value) -> Value {
    let uri = format!("/campaigns/{campaign_id}/rolls");
    let response = call(&t.app, "POST", &uri, Some(body), Some(token)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    json_body(response).await
}

async fn roll(t: &Table, token: &str, notation: &str, visibility: &str) -> Value {
    let body = json!({ "notation": notation, "visibility": visibility });

    roll_in(t, &t.campaign_id, token, body).await
}

async fn history(t: &Table, token: &str, query: &str) -> Vec<Value> {
    let uri = format!("/campaigns/{}/rolls{query}", t.campaign_id);
    let response = call(&t.app, "GET", &uri, None, Some(token)).await;

    assert_eq!(response.status(), StatusCode::OK, "GET {uri}");
    json_body(response).await.as_array().unwrap().clone()
}

fn notations(rolls: &[Value]) -> Vec<&str> {
    rolls
        .iter()
        .map(|r| r["notation"].as_str().unwrap())
        .collect()
}

fn find<'a>(rolls: &'a [Value], id: &Value) -> Option<&'a Value> {
    rolls.iter().find(|r| &r["id"] == id)
}

#[tokio::test]
async fn test_visibility_defaults_to_public() {
    let t = table().await;
    let uri = format!("/campaigns/{}/rolls", t.campaign_id);
    let body = Some(json!({ "notation": "1d20" }));
    let response = call(&t.app, "POST", &uri, body, Some(&t.alice)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    assert_eq!(created["visibility"], "public");
    let seen = history(&t, &t.bob, "").await;
    assert!(find(&seen, &created["id"]).is_some());
}

#[tokio::test]
async fn test_public_roll_is_readable_by_everyone() {
    let t = table().await;
    let created = roll(&t, &t.alice, "1d20+5", "public").await;

    assert!((6..=25).contains(&created["total"].as_i64().unwrap()));
    for token in [&t.gm, &t.alice, &t.bob] {
        let seen = history(&t, token, "").await;
        let entry = find(&seen, &created["id"]).expect("public roll must be listed");

        assert_eq!(entry["notation"], "1d20+5");
        assert_eq!(entry["total"], created["total"]);
        assert!(!entry["result"].is_null());
    }
}

#[tokio::test]
async fn test_private_roll_is_readable_by_its_roller_and_the_gm_only() {
    let t = table().await;
    let created = roll(&t, &t.alice, "2d6+1", "private").await;

    assert_eq!(created["visibility"], "private");
    assert!(!created["total"].is_null());
    for token in [&t.gm, &t.alice] {
        let seen = history(&t, token, "").await;
        let entry = find(&seen, &created["id"]).expect("roller and GM must see it");

        assert_eq!(entry["notation"], "2d6+1");
        assert!(!entry["total"].is_null());
    }
    let seen_by_bob = history(&t, &t.bob, "").await;
    assert!(find(&seen_by_bob, &created["id"]).is_none());
}

#[tokio::test]
async fn test_hidden_roll_result_never_reaches_players() {
    let t = table().await;
    let uri = format!("/campaigns/{}/rolls", t.campaign_id);
    let body = Some(json!({ "notation": "7d6+13", "visibility": "hidden" }));
    let response = call(&t.app, "POST", &uri, body, Some(&t.alice)).await;

    assert_eq!(response.status(), StatusCode::CREATED);
    let created = json_body(response).await;
    assert_eq!(created["visibility"], "hidden");
    assert!(created["notation"].is_null());
    assert!(created["result"].is_null());
    assert!(created["total"].is_null());
    assert!(!created.to_string().contains("7d6+13"));

    let own = history(&t, &t.alice, "").await;
    let entry = find(&own, &created["id"]).expect("the roller knows that it happened");
    assert!(entry["notation"].is_null() && entry["result"].is_null() && entry["total"].is_null());
    assert!(!entry["username"].as_str().unwrap().is_empty());

    let seen_by_bob = history(&t, &t.bob, "").await;
    assert!(find(&seen_by_bob, &created["id"]).is_none());

    let seen_by_gm = history(&t, &t.gm, "").await;
    let entry = find(&seen_by_gm, &created["id"]).expect("the GM sees everything");
    assert_eq!(entry["notation"], "7d6+13");
    assert!((20..=55).contains(&entry["total"].as_i64().unwrap()));
    assert!(!entry["result"].is_null());
}

#[tokio::test]
async fn test_gm_secret_rolls_are_invisible_to_players() {
    let t = table().await;
    let private = roll(&t, &t.gm, "1d20+1", "private").await;
    let hidden = roll(&t, &t.gm, "1d20+2", "hidden").await;
    let public = roll(&t, &t.gm, "1d20+3", "public").await;

    for token in [&t.alice, &t.bob] {
        let seen = history(&t, token, "").await;
        assert!(find(&seen, &private["id"]).is_none());
        assert!(find(&seen, &hidden["id"]).is_none());
        assert!(find(&seen, &public["id"]).is_some());
    }
    let seen_by_gm = history(&t, &t.gm, "").await;
    for created in [&private, &hidden, &public] {
        let entry = find(&seen_by_gm, &created["id"]).unwrap();
        assert!(!entry["total"].is_null());
    }
}

#[tokio::test]
async fn test_history_is_newest_first_and_paginates_without_gaps() {
    let t = table().await;
    for n in 1..=5 {
        roll(&t, &t.alice, &format!("1d20+{n}"), "public").await;
    }

    let page1 = history(&t, &t.gm, "?limit=2").await;
    assert_eq!(notations(&page1), ["1d20+5", "1d20+4"]);
    let cursor = page1.last().unwrap()["id"].as_str().unwrap();
    let page2 = history(&t, &t.gm, &format!("?limit=2&before={cursor}")).await;
    assert_eq!(notations(&page2), ["1d20+3", "1d20+2"]);
    let cursor = page2.last().unwrap()["id"].as_str().unwrap();
    let page3 = history(&t, &t.gm, &format!("?limit=2&before={cursor}")).await;
    assert_eq!(notations(&page3), ["1d20+1"]);
    let cursor = page3.last().unwrap()["id"].as_str().unwrap();
    let page4 = history(&t, &t.gm, &format!("?limit=2&before={cursor}")).await;
    assert!(page4.is_empty());
}

#[tokio::test]
async fn test_pagination_skips_rolls_the_viewer_cannot_see() {
    let t = table().await;
    roll(&t, &t.alice, "1d4+1", "public").await;
    roll(&t, &t.alice, "1d4+2", "private").await;
    roll(&t, &t.alice, "1d4+3", "public").await;
    roll(&t, &t.alice, "1d4+4", "public").await;

    let page1 = history(&t, &t.bob, "?limit=2").await;
    assert_eq!(notations(&page1), ["1d4+4", "1d4+3"]);
    let cursor = page1.last().unwrap()["id"].as_str().unwrap();
    let page2 = history(&t, &t.bob, &format!("?limit=2&before={cursor}")).await;
    assert_eq!(notations(&page2), ["1d4+1"]);

    let all = history(&t, &t.gm, "").await;
    assert_eq!(all.len(), 4);
}

#[tokio::test]
async fn test_history_is_scoped_to_its_campaign() {
    let t = table().await;
    let other = create_campaign(&t.app, &t.gm).await;
    let elsewhere = roll_in(
        &t,
        &other,
        &t.gm,
        json!({ "notation": "1d100", "visibility": "public" }),
    )
    .await;
    let here = roll(&t, &t.gm, "1d6", "public").await;

    let seen = history(&t, &t.gm, "").await;
    assert!(find(&seen, &here["id"]).is_some());
    assert!(find(&seen, &elsewhere["id"]).is_none());
}

#[tokio::test]
async fn test_roll_names_its_roller() {
    let t = table().await;
    let me = call(&t.app, "GET", "/auth/me", None, Some(&t.alice)).await;
    let me = json_body(me).await;
    let created = roll(&t, &t.alice, "1d6", "public").await;

    assert_eq!(created["username"], me["username"]);
    assert_eq!(created["user_id"], me["id"]);
}

#[tokio::test]
async fn test_unknown_cursor_gives_an_empty_page() {
    let t = table().await;
    roll(&t, &t.alice, "1d6", "public").await;
    let unknown = uuid::Uuid::new_v4();

    assert!(
        history(&t, &t.gm, &format!("?before={unknown}"))
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn test_bad_requests_are_rejected() {
    let t = table().await;
    let uri = format!("/campaigns/{}/rolls", t.campaign_id);
    let secret = json!({ "notation": "1d6", "visibility": "secret" });
    let response = call(&t.app, "POST", &uri, Some(secret), Some(&t.alice)).await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);

    for query in ["?limit=0", "?limit=201", "?limit=-3"] {
        let response = call(&t.app, "GET", &format!("{uri}{query}"), None, Some(&t.gm)).await;
        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{query}"
        );
    }
    let response = call(
        &t.app,
        "GET",
        &format!("{uri}?before=nope"),
        None,
        Some(&t.gm),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_strangers_cannot_roll_or_read_history() {
    let t = table().await;
    let uri = format!("/campaigns/{}/rolls", t.campaign_id);
    let body = Some(json!({ "notation": "1d6", "visibility": "public" }));
    let post = call(&t.app, "POST", &uri, body, Some(&t.stranger)).await;
    let get = call(&t.app, "GET", &uri, None, Some(&t.stranger)).await;

    assert_eq!(post.status(), StatusCode::FORBIDDEN);
    assert_eq!(get.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_huge_rolls_are_refused_with_a_clear_message() {
    let t = table().await;
    let uri = format!("/campaigns/{}/rolls", t.campaign_id);

    for notation in ["4000000000d6", "1d4000000000", "1d6+4000000000"] {
        let body = Some(json!({ "notation": notation }));
        let response = call(&t.app, "POST", &uri, body, Some(&t.alice)).await;

        assert_eq!(
            response.status(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{notation}"
        );
        let error = json_body(response).await["error"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(error.contains("maximum"), "{notation}: {error}");
    }
    assert!(history(&t, &t.gm, "").await.is_empty());
}
