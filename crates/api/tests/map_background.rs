/*
 ** EPITECH PROJECT, 2026
 ** map_background.rs
 ** File description:
 ** integration tests for the map background image and its fog masking
 */

mod common;

use api::{auth::session::SESSION_COOKIE, create_app};
use axum::{Router, body::Body, http::Request, http::StatusCode};
use common::{call, register_and_login, setup_test_pool};
use http_body_util::BodyExt;
use image::{Rgb, RgbImage, codecs::png::PngEncoder};
use serde_json::{Value, json};
use tower::ServiceExt;

const RED: [u8; 3] = [200, 10, 10];
const BLACK: [u8; 3] = [0, 0, 0];

struct Table {
    app: Router,
    gm: String,
    player: String,
    outsider: String,
    base: String,
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();

    RgbImage::from_pixel(width, height, Rgb(RED))
        .write_with_encoder(PngEncoder::new(&mut out))
        .unwrap();
    out
}

fn pixel(bytes: &[u8], x: u32, y: u32) -> [u8; 3] {
    image::load_from_memory(bytes)
        .unwrap()
        .to_rgb8()
        .get_pixel(x, y)
        .0
}

async fn raw(
    app: &Router,
    method: &str,
    uri: &str,
    body: Vec<u8>,
    token: &str,
) -> (StatusCode, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("Cookie", format!("{SESSION_COOKIE}={token}"))
        .header("Origin", "http://localhost:5173")
        .header("Content-Type", "application/octet-stream")
        .body(Body::from(body))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (status, bytes.to_vec())
}

async fn json_call(
    t: &Table,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (StatusCode, Value) {
    let response = call(&t.app, method, uri, body, Some(token)).await;
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();

    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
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
    let (_, campaign) = json_call(
        &t,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Fond" })),
        &t.gm.clone(),
    )
    .await;
    let cid = campaign["id"].as_str().unwrap().to_string();
    let (_, invite) = json_call(
        &t,
        "POST",
        &format!("/campaigns/{cid}/invites"),
        None,
        &t.gm.clone(),
    )
    .await;
    let join = json!({ "code": invite["code"].as_str().unwrap() });
    let (status, _) = json_call(&t, "POST", "/campaigns/join", Some(join), &t.player.clone()).await;

    assert_eq!(status, StatusCode::CREATED);
    let map = json!({ "name": "Crypte", "width": 10, "height": 10 });
    let (_, map) = json_call(
        &t,
        "POST",
        &format!("/campaigns/{cid}/maps"),
        Some(map),
        &t.gm.clone(),
    )
    .await;

    t.base = format!("/campaigns/{cid}/maps/{}", map["id"].as_str().unwrap());
    t
}

async fn upload(t: &Table, bytes: Vec<u8>) -> (StatusCode, Vec<u8>) {
    raw(
        &t.app,
        "PUT",
        &format!("{}/background", t.base),
        bytes,
        &t.gm,
    )
    .await
}

async fn reveal(t: &Table, x1: i32, y1: i32, x2: i32, y2: i32) {
    let body = json!({ "rects": [{ "x1": x1, "y1": y1, "x2": x2, "y2": y2 }] });
    let (status, _) = json_call(
        t,
        "POST",
        &format!("{}/fog/reveal", t.base),
        Some(body),
        &t.gm,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
}

async fn read(t: &Table, token: &str) -> (StatusCode, Vec<u8>) {
    raw(
        &t.app,
        "GET",
        &format!("{}/background", t.base),
        Vec::new(),
        token,
    )
    .await
}

#[tokio::test]
async fn test_the_gm_uploads_an_image_and_reads_it_back_untouched() {
    let t = table().await;
    let image = png(40, 40);
    let (status, body) = upload(&t, image.clone()).await;
    let map: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(status, StatusCode::OK);
    assert_eq!(map["background_url"], format!("{}/background", t.base));
    let (status, served) = read(&t, &t.gm).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(served, image);
}

#[tokio::test]
async fn test_players_only_receive_the_revealed_part_of_the_image() {
    let t = table().await;

    upload(&t, png(40, 40)).await;
    let (_, hidden) = read(&t, &t.player).await;

    assert_eq!(pixel(&hidden, 2, 2), BLACK);
    assert_eq!(pixel(&hidden, 38, 38), BLACK);
    reveal(&t, 0, 0, 4, 4).await;
    let (status, shown) = read(&t, &t.player).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(pixel(&shown, 2, 2), RED);
    assert_eq!(pixel(&shown, 19, 19), RED);
    assert_eq!(pixel(&shown, 20, 20), BLACK);
    assert_eq!(pixel(&shown, 38, 38), BLACK);
}

#[tokio::test]
async fn test_the_map_tells_players_which_version_of_the_image_to_load() {
    let t = table().await;

    upload(&t, png(40, 40)).await;
    let (_, before) = json_call(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;
    reveal(&t, 0, 0, 1, 1).await;
    let (_, after) = json_call(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;
    let (_, plain) = json_call(&t, "GET", &t.base, None, &t.player).await;
    let url = |view: &Value| view["map"]["background_url"].as_str().unwrap().to_string();

    assert!(url(&before).starts_with(&format!("{}/background?v=", t.base)));
    assert_ne!(url(&before), url(&after));
    assert_eq!(plain["background_url"], after["map"]["background_url"]);
    let (_, gm_map) = json_call(&t, "GET", &t.base, None, &t.gm).await;

    assert_eq!(gm_map["background_url"], format!("{}/background", t.base));
}

#[tokio::test]
async fn test_an_external_url_is_never_sent_to_players() {
    let t = table().await;
    let body = json!({ "background_url": "https://example.com/secret-map.png" });
    let (status, _) = json_call(&t, "PATCH", &t.base, Some(body), &t.gm).await;

    assert_eq!(status, StatusCode::OK);
    let campaign = t.base.split("/maps").next().unwrap().to_string();
    let (_, view) = json_call(
        &t,
        "GET",
        &format!("{}/player-view", t.base),
        None,
        &t.player,
    )
    .await;
    let (_, map) = json_call(&t, "GET", &t.base, None, &t.player).await;
    let (_, list) = json_call(&t, "GET", &format!("{campaign}/maps"), None, &t.player).await;

    for raw_json in [view.to_string(), map.to_string(), list.to_string()] {
        assert!(!raw_json.contains("secret-map"), "leak in {raw_json}");
    }
    let (_, gm_map) = json_call(&t, "GET", &t.base, None, &t.gm).await;

    assert_eq!(
        gm_map["background_url"],
        "https://example.com/secret-map.png"
    );
}

#[tokio::test]
async fn test_only_images_are_accepted() {
    let t = table().await;

    for bytes in [
        b"hello".to_vec(),
        b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
        Vec::new(),
    ] {
        let (status, _) = upload(&t, bytes).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let mut truncated = png(40, 40);

    truncated.truncate(60);
    assert_eq!(
        upload(&t, truncated).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        upload(&t, png(4097, 2)).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(read(&t, &t.gm).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_a_too_big_upload_is_refused() {
    let t = table().await;
    let mut big = png(8, 8);

    big.resize(9 * 1024 * 1024, 0);
    assert_eq!(upload(&t, big).await.0, StatusCode::PAYLOAD_TOO_LARGE);
}

#[tokio::test]
async fn test_only_the_gm_changes_the_image_and_only_members_read_it() {
    let t = table().await;
    let uri = format!("{}/background", t.base);

    assert_eq!(
        raw(&t.app, "PUT", &uri, png(40, 40), &t.player).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        raw(&t.app, "DELETE", &uri, Vec::new(), &t.player).await.0,
        StatusCode::FORBIDDEN
    );
    upload(&t, png(40, 40)).await;
    assert_eq!(read(&t, &t.outsider).await.0, StatusCode::FORBIDDEN);
    assert_eq!(read(&t, &t.player).await.0, StatusCode::OK);
}

#[tokio::test]
async fn test_deleting_the_image_clears_the_url() {
    let t = table().await;
    let uri = format!("{}/background", t.base);

    assert_eq!(
        raw(&t.app, "DELETE", &uri, Vec::new(), &t.gm).await.0,
        StatusCode::NOT_FOUND
    );
    upload(&t, png(40, 40)).await;
    assert_eq!(
        raw(&t.app, "DELETE", &uri, Vec::new(), &t.gm).await.0,
        StatusCode::NO_CONTENT
    );
    let (_, map) = json_call(&t, "GET", &t.base, None, &t.gm).await;

    assert!(map["background_url"].is_null());
    assert_eq!(read(&t, &t.gm).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_setting_an_external_url_replaces_the_uploaded_image() {
    let t = table().await;

    upload(&t, png(40, 40)).await;
    let body = json!({ "background_url": "https://example.com/other.png" });
    let (status, _) = json_call(&t, "PATCH", &t.base, Some(body), &t.gm).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(read(&t, &t.gm).await.0, StatusCode::NOT_FOUND);
}
