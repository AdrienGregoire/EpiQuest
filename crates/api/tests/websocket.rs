/*
 ** EPITECH PROJECT, 2026
 ** websocket.rs
 ** File description:
 ** integration tests for the campaign WebSocket
 */

mod common;

use std::{net::SocketAddr, time::Duration};

use api::{
    auth::session::SESSION_COOKIE,
    create_app_with_hub,
    realtime::{Hub, ServerEvent},
};
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error, Message, client::IntoClientRequest},
};
use uuid::Uuid;

type Client = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

const ORIGIN: &str = "http://localhost:5173";
const WAIT: Duration = Duration::from_secs(3);

struct Table {
    app: Router,
    hub: Hub,
    addr: SocketAddr,
    gm: String,
    player: String,
    stranger: String,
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

async fn table_with(hub: Hub) -> Table {
    let app = create_app_with_hub(setup_test_pool().await, hub.clone());
    let gm = register_and_login(&app).await;
    let player = register_and_login(&app).await;
    let stranger = register_and_login(&app).await;
    let campaign_id = create_campaign(&app, &gm).await;

    join(&app, &gm, &player, &campaign_id).await;
    let addr = serve(app.clone()).await;
    Table {
        app,
        hub,
        addr,
        gm,
        player,
        stranger,
        campaign_id,
    }
}

async fn table() -> Table {
    table_with(Hub::new()).await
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

fn refused_with(result: Result<Client, Error>) -> StatusCode {
    match result {
        Err(Error::Http(response)) => response.status(),
        Err(other) => panic!("unexpected error: {other}"),
        Ok(_) => panic!("the connection should have been refused"),
    }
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

async fn nothing_arrives(client: &mut Client) -> bool {
    timeout(Duration::from_millis(300), next_json(client))
        .await
        .is_err()
}

async fn is_closed_by_server(client: &mut Client) -> bool {
    let waiting = async {
        loop {
            match client.next().await {
                None | Some(Err(_)) | Some(Ok(Message::Close(_))) => return,
                Some(Ok(_)) => {}
            }
        }
    };

    timeout(WAIT, waiting).await.is_ok()
}

#[tokio::test]
async fn the_game_master_gets_a_welcome_frame() {
    let t = table().await;
    let mut gm = open(&t, &t.gm).await;
    let welcome = next_json(&mut gm).await;

    assert_eq!(welcome["type"], "welcome");
    assert_eq!(welcome["campaign_id"], t.campaign_id.as_str());
    assert_eq!(welcome["role"], "gm");
    assert_eq!(welcome["users"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn joining_and_leaving_is_announced_to_the_others() {
    let t = table().await;
    let mut gm = open(&t, &t.gm).await;
    next_json(&mut gm).await;
    let mut player = open(&t, &t.player).await;
    let welcome = next_json(&mut player).await;

    assert_eq!(welcome["role"], "player");
    assert_eq!(welcome["users"].as_array().unwrap().len(), 2);
    let presence = next_json(&mut gm).await;
    assert_eq!(presence["type"], "presence");
    assert_eq!(presence["users"].as_array().unwrap().len(), 2);

    player.close(None).await.unwrap();
    let presence = next_json(&mut gm).await;
    assert_eq!(presence["type"], "presence");
    assert_eq!(presence["users"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn an_event_reaches_every_client_of_the_campaign() {
    let t = table().await;
    let mut gm = open(&t, &t.gm).await;
    let mut player = open(&t, &t.player).await;
    next_json(&mut gm).await;
    next_json(&mut gm).await;
    next_json(&mut player).await;
    let campaign = Uuid::parse_str(&t.campaign_id).unwrap();
    let event = ServerEvent::Event {
        kind: "pawn_moved".to_string(),
        data: json!({ "x": 3 }),
    };

    assert_eq!(t.hub.broadcast(campaign, event), 2);
    for client in [&mut gm, &mut player] {
        let frame = next_json(client).await;

        assert_eq!(frame["type"], "event");
        assert_eq!(frame["kind"], "pawn_moved");
        assert_eq!(frame["data"]["x"], 3);
    }
}

#[tokio::test]
async fn campaigns_are_isolated_from_each_other() {
    let t = table().await;
    let other_id = create_campaign(&t.app, &t.stranger).await;
    let mut gm = open(&t, &t.gm).await;
    let mut other = connect(&t, &other_id, Some(&t.stranger), Some(ORIGIN))
        .await
        .unwrap();
    next_json(&mut gm).await;
    next_json(&mut other).await;
    let event = ServerEvent::Event {
        kind: "secret".to_string(),
        data: json!({}),
    };

    t.hub.broadcast(Uuid::parse_str(&other_id).unwrap(), event);
    assert_eq!(next_json(&mut other).await["kind"], "secret");
    assert!(nothing_arrives(&mut gm).await);
}

#[tokio::test]
async fn a_connection_needs_a_session() {
    let t = table().await;
    let result = connect(&t, &t.campaign_id, None, Some(ORIGIN)).await;

    assert_eq!(refused_with(result), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn somebody_outside_the_campaign_is_refused() {
    let t = table().await;
    let result = connect(&t, &t.campaign_id, Some(&t.stranger), Some(ORIGIN)).await;

    assert_eq!(refused_with(result), StatusCode::FORBIDDEN);
    assert_eq!(t.hub.room_count(), 0);
}

#[tokio::test]
async fn a_foreign_origin_is_refused() {
    let t = table().await;
    let result = connect(
        &t,
        &t.campaign_id,
        Some(&t.gm),
        Some("https://evil.example"),
    )
    .await;

    assert_eq!(refused_with(result), StatusCode::FORBIDDEN);
    assert_eq!(t.hub.room_count(), 0);
}

#[tokio::test]
async fn a_client_without_origin_is_accepted() {
    let t = table().await;
    let mut gm = connect(&t, &t.campaign_id, Some(&t.gm), None)
        .await
        .unwrap();

    assert_eq!(next_json(&mut gm).await["type"], "welcome");
}

#[tokio::test]
async fn the_room_is_cleaned_up_when_everybody_left() {
    let t = table().await;
    let campaign = Uuid::parse_str(&t.campaign_id).unwrap();
    let mut gm = open(&t, &t.gm).await;

    next_json(&mut gm).await;
    assert_eq!(t.hub.connection_count(campaign), 1);
    drop(gm);
    timeout(WAIT, async {
        while t.hub.room_count() != 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the room should have been removed");
}

#[tokio::test]
async fn logging_out_closes_the_socket() {
    let t = table_with(Hub::with_heartbeat(Duration::from_millis(100))).await;
    let mut player = open(&t, &t.player).await;

    next_json(&mut player).await;
    let response = call(&t.app, "POST", "/auth/logout", None, Some(&t.player)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert!(is_closed_by_server(&mut player).await);
}
