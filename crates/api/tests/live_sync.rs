/*
 ** EPITECH PROJECT, 2026
 ** live_sync.rs
 ** File description:
 ** integration tests for the live state sync (what each client is told)
 */

mod common;

use std::{net::SocketAddr, time::Duration};

use api::{auth::session::SESSION_COOKIE, create_app_with_hub, realtime::Hub};
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error, Message, client::IntoClientRequest},
};

type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

const ORIGIN: &str = "http://localhost:5173";
const WAIT: Duration = Duration::from_secs(3);

struct Table {
    app: Router,
    addr: SocketAddr,
    gm: String,
    player: String,
    campaign_id: String,
}

async fn serve(app: Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });
    addr
}

async fn table() -> Table {
    let app = create_app_with_hub(setup_test_pool().await, Hub::new());
    let gm = register_and_login(&app).await;
    let player = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;

    join(&app, &gm, &player, &campaign_id).await;
    let addr = serve(app.clone()).await;
    Table {
        app,
        addr,
        gm,
        player,
        campaign_id,
    }
}

async fn create_campaign(app: &Router, token: &str) -> String {
    let payload = json!({ "name": "Temps réel" });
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

async fn connect(
    t: &Table,
    campaign_id: &str,
    token: Option<&str>,
    origin: Option<&str>,
) -> Result<Client, Error> {
    let url = format!("ws://{}/campaigns/{campaign_id}/ws", t.addr);
    let mut request = url.into_client_request().unwrap();

    if let Some(token) = token {
        let cookie = format!("{SESSION_COOKIE}={token}");
        request
            .headers_mut()
            .insert("Cookie", cookie.parse().unwrap());
    }
    if let Some(origin) = origin {
        request
            .headers_mut()
            .insert("Origin", origin.parse().unwrap());
    }
    connect_async(request).await.map(|(client, _)| client)
}

async fn open(t: &Table, token: &str) -> Client {
    connect(t, &t.campaign_id, Some(token), Some(ORIGIN))
        .await
        .unwrap()
}

async fn next_json(client: &mut Client) -> Value {
    loop {
        let frame = timeout(WAIT, client.next())
            .await
            .expect("no frame received")
            .expect("connection closed")
            .unwrap();

        if let Message::Text(text) = frame {
            return serde_json::from_str(&text).unwrap();
        }
    }
}

async fn send(t: &Table, method: &str, uri: &str, body: Option<Value>, token: &str) -> Value {
    let response = call(&t.app, method, uri, body, Some(token)).await;
    let status = response.status();
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);

    assert!(status.is_success(), "{method} {uri}: {status} {json}");
    json
}

async fn gm(t: &Table, method: &str, uri: &str, body: Option<Value>) -> Value {
    send(t, method, uri, body, &t.gm).await
}

async fn drain(client: &mut Client) -> Vec<Value> {
    let mut frames = Vec::new();

    while let Ok(frame) = timeout(Duration::from_millis(250), next_json(client)).await {
        frames.push(frame);
    }
    frames
}

fn events(frames: &[Value]) -> Vec<(&str, &Value)> {
    frames
        .iter()
        .filter(|f| f["type"] == "event")
        .map(|f| (f["kind"].as_str().unwrap(), &f["data"]))
        .collect()
}

fn kinds(frames: &[Value]) -> Vec<&str> {
    events(frames).iter().map(|(kind, _)| *kind).collect()
}

struct Live {
    t: Table,
    gm: Client,
    player: Client,
    base: String,
}

async fn live() -> Live {
    let t = table().await;
    let uri = format!("/campaigns/{}/maps", t.campaign_id);
    let map = gm(
        &t,
        "POST",
        &uri,
        Some(json!({ "name": "Crypte", "width": 10, "height": 10 })),
    )
    .await;
    let base = format!("{uri}/{}", map["id"].as_str().unwrap());

    gm(
        &t,
        "POST",
        &format!("{base}/fog/reveal"),
        Some(json!({ "rects": [{ "x1": 0, "y1": 0, "x2": 4, "y2": 4 }] })),
    )
    .await;
    let mut gm_client = open(&t, &t.gm).await;
    let mut player = open(&t, &t.player).await;

    drain(&mut gm_client).await;
    drain(&mut player).await;
    Live {
        t,
        gm: gm_client,
        player,
        base,
    }
}

impl Live {
    async fn pawn(&self, name: &str, x: i32, y: i32, visible: bool) -> String {
        let pawn = gm(
            &self.t,
            "POST",
            &format!("{}/pawns", self.base),
            Some(json!({ "name": name, "x": x, "y": y, "visible_to_players": visible })),
        )
        .await;

        pawn["id"].as_str().unwrap().to_string()
    }

    async fn move_pawn(&self, id: &str, x: i32, y: i32) {
        gm(
            &self.t,
            "PATCH",
            &format!("{}/pawns/{id}", self.base),
            Some(json!({ "x": x, "y": y })),
        )
        .await;
    }

    async fn frames(&mut self) -> (Vec<Value>, Vec<Value>) {
        (drain(&mut self.gm).await, drain(&mut self.player).await)
    }
}

#[tokio::test]
async fn a_visible_pawn_is_announced_to_everybody() {
    let mut l = live().await;

    l.pawn("Thorin", 1, 1, true).await;
    let (gm_frames, player_frames) = l.frames().await;
    let (gm_events, player_events) = (events(&gm_frames), events(&player_frames));

    assert_eq!(gm_events.len(), 1);
    assert_eq!(gm_events[0].0, "pawn_upserted");
    assert_eq!(gm_events[0].1["pawn"]["visible_to_players"], true);
    assert_eq!(player_events.len(), 1);
    assert_eq!(player_events[0].0, "pawn_upserted");
    assert_eq!(player_events[0].1["pawn"]["name"], "Thorin");
    assert!(
        player_events[0].1["pawn"]
            .get("visible_to_players")
            .is_none()
    );
    assert!(player_events[0].1["pawn"].get("layer_id").is_none());
}

#[tokio::test]
async fn a_pawn_under_the_fog_or_hidden_never_reaches_the_players() {
    let mut l = live().await;

    let ogre = l.pawn("Ogre", 8, 8, true).await;
    l.pawn("Embusqué", 2, 2, false).await;
    l.move_pawn(&ogre, 9, 9).await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["pawn_upserted"; 3]);
    assert!(player_frames.is_empty(), "{player_frames:?}");
}

#[tokio::test]
async fn a_pawn_appears_and_disappears_as_it_crosses_the_fog() {
    let mut l = live().await;
    let ogre = l.pawn("Ogre", 8, 8, true).await;

    l.frames().await;
    l.move_pawn(&ogre, 2, 2).await;
    let (_, entering) = l.frames().await;

    assert_eq!(kinds(&entering), ["pawn_upserted"]);
    assert_eq!(events(&entering)[0].1["pawn"]["x"], 2);
    l.move_pawn(&ogre, 9, 9).await;
    let (_, leaving) = l.frames().await;

    assert_eq!(kinds(&leaving), ["pawn_removed"]);
    assert_eq!(events(&leaving)[0].1["pawn_id"], ogre.as_str());
    assert!(!serde_json::to_string(&leaving).unwrap().contains("\"x\""));
}

#[tokio::test]
async fn deleting_a_pawn_is_announced_only_to_those_who_saw_it() {
    let mut l = live().await;
    let seen = l.pawn("Thorin", 1, 1, true).await;
    let unseen = l.pawn("Ogre", 8, 8, true).await;

    l.frames().await;
    gm(&l.t, "DELETE", &format!("{}/pawns/{unseen}", l.base), None).await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["pawn_removed"]);
    assert!(player_frames.is_empty());
    gm(&l.t, "DELETE", &format!("{}/pawns/{seen}", l.base), None).await;
    let (_, player_frames) = l.frames().await;

    assert_eq!(kinds(&player_frames), ["pawn_removed"]);
}

#[tokio::test]
async fn revealing_the_fog_sends_the_players_their_new_view() {
    let mut l = live().await;

    l.pawn("Ogre", 8, 8, true).await;
    l.frames().await;
    gm(
        &l.t,
        "POST",
        &format!("{}/fog/reveal", l.base),
        Some(json!({ "rects": [{ "x1": 6, "y1": 6, "x2": 9, "y2": 9 }] })),
    )
    .await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["fog_changed"]);
    assert_eq!(kinds(&player_frames), ["map_view"]);
    let view = events(&player_frames)[0].1;

    assert_eq!(view["pawns"][0]["name"], "Ogre");
    assert_eq!(view["fog"]["revealed"].as_array().unwrap().len(), 9);
}

#[tokio::test]
async fn hiding_the_fog_again_takes_the_pawn_off_the_players_screen() {
    let mut l = live().await;

    l.pawn("Thorin", 1, 1, true).await;
    l.frames().await;
    gm(
        &l.t,
        "POST",
        &format!("{}/fog/hide", l.base),
        Some(json!({ "all": true })),
    )
    .await;
    let (_, player_frames) = l.frames().await;
    let view = events(&player_frames)[0].1;

    assert!(view["pawns"].as_array().unwrap().is_empty());
    assert!(view["map"]["cells"].as_array().unwrap().is_empty());
    assert!(view["fog"]["revealed"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn opening_a_door_reaches_the_players_only_where_they_can_see_it() {
    let mut l = live().await;
    let door = |x: i32, y: i32, state: &str| json!({ "x": x, "y": y, "orientation": "vertical", "kind": "door", "state": state });

    gm(
        &l.t,
        "PATCH",
        &l.base,
        Some(json!({ "walls": [door(3, 3, "closed"), door(8, 8, "closed")] })),
    )
    .await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["map_changed"]);
    assert_eq!(kinds(&player_frames), ["map_view"]);
    assert_eq!(
        events(&player_frames)[0].1["map"]["walls"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    gm(
        &l.t,
        "PATCH",
        &l.base,
        Some(json!({ "walls": [door(3, 3, "open"), door(8, 8, "open")] })),
    )
    .await;
    let (_, player_frames) = l.frames().await;
    let walls = &events(&player_frames)[0].1["map"]["walls"];

    assert_eq!(walls.as_array().unwrap().len(), 1);
    assert_eq!(walls[0]["state"], "open");
    assert!(
        !serde_json::to_string(&player_frames)
            .unwrap()
            .contains("\"x\":8")
    );
}

#[tokio::test]
async fn a_hidden_layer_takes_its_pawns_away_from_the_players() {
    let mut l = live().await;
    let layers = format!("{}/layers", l.base);
    let layer = gm(
        &l.t,
        "POST",
        &layers,
        Some(json!({ "name": "Pièges", "z_index": 1 })),
    )
    .await;
    let layer_id = layer["id"].as_str().unwrap().to_string();
    let pawn = gm(
        &l.t,
        "POST",
        &format!("{}/pawns", l.base),
        Some(json!({ "name": "Piège", "x": 1, "y": 1, "layer_id": layer_id })),
    )
    .await;
    let pawn_id = pawn["id"].as_str().unwrap().to_string();

    l.frames().await;
    gm(
        &l.t,
        "PATCH",
        &format!("{layers}/{layer_id}"),
        Some(json!({ "visible": false })),
    )
    .await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["map_changed"]);
    assert!(
        events(&player_frames)[0].1["pawns"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    l.move_pawn(&pawn_id, 2, 2).await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["pawn_upserted"]);
    assert!(player_frames.is_empty());
}

async fn roll(l: &Live, token: &str, visibility: &str) {
    let uri = format!("/campaigns/{}/rolls", l.t.campaign_id);

    send(
        &l.t,
        "POST",
        &uri,
        Some(json!({ "notation": "1d1+4", "visibility": visibility })),
        token,
    )
    .await;
}

#[tokio::test]
async fn a_public_roll_is_read_by_everybody() {
    let mut l = live().await;

    roll(&l, &l.t.player.clone(), "public").await;
    let (gm_frames, player_frames) = l.frames().await;

    for frames in [&gm_frames, &player_frames] {
        assert_eq!(kinds(frames), ["roll"]);
        assert_eq!(events(frames)[0].1["total"], 5);
    }
}

#[tokio::test]
async fn a_private_roll_is_read_by_its_roller_and_the_gm_only() {
    let mut l = live().await;
    let mut other = open(&l.t, &l.t.player).await;

    drain(&mut other).await;
    drain(&mut l.gm).await;
    drain(&mut l.player).await;
    roll(&l, &l.t.player.clone(), "private").await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(events(&gm_frames)[0].1["total"], 5);
    assert_eq!(events(&player_frames)[0].1["total"], 5);
    assert_eq!(kinds(&drain(&mut other).await), ["roll"]);
}

#[tokio::test]
async fn another_player_never_hears_of_a_private_or_hidden_roll() {
    let t = table().await;
    let second = register_and_login(&t.app).await;

    join(&t.app, &t.gm, &second, &t.campaign_id).await;
    let mut gm_client = open(&t, &t.gm).await;
    let mut roller = open(&t, &t.player).await;
    let mut bystander = open(&t, &second).await;

    for c in [&mut gm_client, &mut roller, &mut bystander] {
        drain(c).await;
    }
    let l = Live {
        t,
        gm: gm_client,
        player: roller,
        base: String::new(),
    };

    roll(&l, &l.t.player.clone(), "private").await;
    roll(&l, &l.t.player.clone(), "hidden").await;
    roll(&l, &l.t.gm.clone(), "hidden").await;
    let mut bystander = bystander;

    assert!(drain(&mut bystander).await.is_empty());
}

#[tokio::test]
async fn a_hidden_roll_is_read_by_the_gm_and_only_announced_to_its_roller() {
    let mut l = live().await;

    roll(&l, &l.t.player.clone(), "hidden").await;
    let (gm_frames, player_frames) = l.frames().await;
    let seen_by_roller = events(&player_frames)[0].1;

    assert_eq!(events(&gm_frames)[0].1["total"], 5);
    assert_eq!(events(&gm_frames)[0].1["notation"], "1d1+4");
    assert_eq!(seen_by_roller["visibility"], "hidden");
    assert!(seen_by_roller["total"].is_null());
    assert!(seen_by_roller["notation"].is_null());
    assert!(seen_by_roller["result"].is_null());
}

#[tokio::test]
async fn a_hidden_roll_of_the_gm_stays_with_the_gm() {
    let mut l = live().await;

    roll(&l, &l.t.gm.clone(), "hidden").await;
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(kinds(&gm_frames), ["roll"]);
    assert!(player_frames.is_empty());
}

#[tokio::test]
async fn a_new_background_reaches_the_players_as_a_fresh_view() {
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    let mut l = live().await;
    let mut image = Vec::new();

    image::RgbImage::new(20, 20)
        .write_with_encoder(image::codecs::png::PngEncoder::new(&mut image))
        .unwrap();
    l.frames().await;
    let request = Request::builder()
        .method("PUT")
        .uri(format!("{}/background", l.base))
        .header("Cookie", format!("{SESSION_COOKIE}={}", l.t.gm))
        .header("Origin", ORIGIN)
        .body(Body::from(image))
        .unwrap();
    let status = l.t.app.clone().oneshot(request).await.unwrap().status();
    let (gm_frames, player_frames) = l.frames().await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(kinds(&gm_frames), ["map_changed"]);
    assert_eq!(kinds(&player_frames), ["map_view"]);
    let url = events(&player_frames)[0].1["map"]["background_url"]
        .as_str()
        .unwrap();

    assert!(url.contains("/background?v="));
}

#[tokio::test]
async fn nothing_is_sent_when_a_change_is_refused() {
    let mut l = live().await;
    let response = call(
        &l.t.app,
        "POST",
        &format!("{}/pawns", l.base),
        Some(json!({ "name": "Hors carte", "x": 99, "y": 99 })),
        Some(&l.t.gm),
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let (gm_frames, player_frames) = l.frames().await;

    assert!(gm_frames.is_empty() && player_frames.is_empty());
}
