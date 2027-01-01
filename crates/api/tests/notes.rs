/*
 ** EPITECH PROJECT, 2026
 ** notes.rs
 ** File description:
 ** integration tests for the GM notes, NPCs, places and quests
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use uuid::Uuid;

struct Campaign {
    app: Router,
    gm: String,
    id: String,
}

async fn campaign(app: &Router) -> Campaign {
    let gm = register_and_login(app).await;
    let response = call(
        app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Notes" })),
        Some(&gm),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let id = json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    Campaign {
        app: app.clone(),
        gm,
        id,
    }
}

async fn setup() -> Campaign {
    campaign(&create_app(setup_test_pool().await)).await
}

impl Campaign {
    async fn send_as(
        &self,
        token: &str,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let uri = format!("/campaigns/{}/notes{path}", self.id);
        let response = call(&self.app, method, &uri, body, Some(token)).await;
        let status = response.status();
        let bytes = http_body_util::BodyExt::collect(response.into_body())
            .await
            .unwrap()
            .to_bytes();

        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn send(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        self.send_as(&self.gm, method, path, body).await
    }

    async fn create(&self, body: Value) -> Value {
        let (status, note) = self.send("POST", "", Some(body)).await;

        assert_eq!(status, StatusCode::CREATED, "{note}");
        note
    }

    async fn titles(&self, query: &str) -> Vec<String> {
        let (status, notes) = self.send("GET", query, None).await;

        assert_eq!(status, StatusCode::OK, "{notes}");
        let mut titles: Vec<String> = notes
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["title"].as_str().unwrap().to_string())
            .collect();
        titles.sort();
        titles
    }
}

fn id(note: &Value) -> String {
    note["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn test_create_every_kind() {
    let c = setup().await;
    let npc = c
        .create(json!({
            "kind": "npc", "title": "  Mayor Alia  ", "body": "Owes money to the guild.",
            "tags": ["Town", "town", "Politics"],
            "data": { "role": "Mayor", "attitude": "neutral" },
        }))
        .await;

    assert_eq!(npc["kind"], "npc");
    assert_eq!(npc["title"], "Mayor Alia");
    assert_eq!(npc["tags"], json!(["town", "politics"]));
    assert_eq!(
        npc["data"],
        json!({ "role": "Mayor", "attitude": "neutral" })
    );
    let quest = c
        .create(json!({ "kind": "quest", "title": "Lost caravan" }))
        .await;

    assert_eq!(quest["data"], json!({ "status": "planned" }));
    let place = c
        .create(json!({ "kind": "place", "title": "Harbor", "data": { "region": "Coast" } }))
        .await;

    assert_eq!(place["data"]["region"], "Coast");
    let note = c
        .create(json!({ "kind": "note", "title": "Session 1 recap" }))
        .await;

    assert_eq!(note["body"], "");
    assert_eq!(note["links"], json!([]));
}

#[tokio::test]
async fn test_invalid_notes_are_rejected() {
    let c = setup().await;
    let invalid = [
        json!({ "kind": "npc", "title": " " }),
        json!({ "kind": "npc", "title": "A", "data": { "attitude": "angry" } }),
        json!({ "kind": "quest", "title": "A", "data": { "status": "lost" } }),
        json!({ "kind": "note", "title": "A", "data": { "status": "active" } }),
        json!({ "kind": "place", "title": "A", "tags": [""] }),
        json!({ "kind": "place", "title": "A", "links": [Uuid::new_v4()] }),
        json!({ "kind": "monster", "title": "A" }),
    ];

    for body in invalid {
        let (status, _) = c.send("POST", "", Some(body.clone())).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    assert!(c.titles("").await.is_empty());
}

#[tokio::test]
async fn test_list_filters() {
    let c = setup().await;

    c.create(json!({ "kind": "npc", "title": "Brother Oswin", "tags": ["temple"] }))
        .await;
    c.create(json!({ "kind": "place", "title": "Temple of Dawn", "tags": ["temple"] }))
        .await;
    c.create(json!({
        "kind": "quest", "title": "Stolen relic", "body": "Taken from the TEMPLE vault.",
        "data": { "status": "active" },
    }))
    .await;
    c.create(json!({ "kind": "quest", "title": "Old debt", "data": { "status": "completed" } }))
        .await;

    assert_eq!(c.titles("").await.len(), 4);
    assert_eq!(c.titles("?kind=quest").await, ["Old debt", "Stolen relic"]);
    assert_eq!(
        c.titles("?tag=Temple").await,
        ["Brother Oswin", "Temple of Dawn"]
    );
    assert_eq!(
        c.titles("?q=temple").await,
        ["Stolen relic", "Temple of Dawn"]
    );
    assert_eq!(c.titles("?status=active").await, ["Stolen relic"]);
    assert_eq!(c.titles("?kind=npc&tag=temple").await, ["Brother Oswin"]);
    let (status, _) = c.send("GET", "?status=lost", None).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = c.send("GET", "?kind=monster", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_links_and_backlinks() {
    let c = setup().await;
    let harbor = c
        .create(json!({ "kind": "place", "title": "Harbor" }))
        .await;
    let captain = c
        .create(json!({ "kind": "npc", "title": "Captain Rook", "links": [id(&harbor)] }))
        .await;

    assert_eq!(captain["links"][0]["title"], "Harbor");
    assert_eq!(captain["links"][0]["kind"], "place");
    let quest = c
        .create(json!({
            "kind": "quest", "title": "Smugglers",
            "links": [id(&harbor), id(&captain), id(&harbor)],
        }))
        .await;

    assert_eq!(quest["links"].as_array().unwrap().len(), 2);
    let (_, harbor_now) = c.send("GET", &format!("/{}", id(&harbor)), None).await;
    let from: Vec<&str> = harbor_now["linked_from"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["title"].as_str().unwrap())
        .collect();

    assert_eq!(from, ["Captain Rook", "Smugglers"]);
    let (status, _) = c.send("DELETE", &format!("/{}", id(&captain)), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, quest_now) = c.send("GET", &format!("/{}", id(&quest)), None).await;

    assert_eq!(quest_now["links"].as_array().unwrap().len(), 1);
    let self_link = json!({ "links": [id(&quest)] });
    let (status, _) = c
        .send("PATCH", &format!("/{}", id(&quest)), Some(self_link))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn test_update_keeps_what_is_not_sent() {
    let c = setup().await;
    let quest = c
        .create(json!({
            "kind": "quest", "title": "Dragon", "body": "Slay it.", "tags": ["main"],
            "data": { "status": "active", "reward": "1000 gp" },
        }))
        .await;
    let path = format!("/{}", id(&quest));
    let (status, updated) = c
        .send(
            "PATCH",
            &path,
            Some(json!({ "data": { "status": "completed" } })),
        )
        .await;

    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["title"], "Dragon");
    assert_eq!(updated["body"], "Slay it.");
    assert_eq!(updated["tags"], json!(["main"]));
    assert_eq!(updated["data"], json!({ "status": "completed" }));
    assert_eq!(updated["kind"], "quest");
    let (status, _) = c.send("PATCH", &path, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = c
        .send(
            "PATCH",
            &path,
            Some(json!({ "data": { "status": "lost" } })),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let missing = format!("/{}", Uuid::new_v4());
    let (status, _) = c
        .send("PATCH", &missing, Some(json!({ "title": "B" })))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = c.send("DELETE", &missing, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_notes_stay_inside_their_campaign() {
    let c = setup().await;
    let other = campaign(&c.app).await;
    let secret = other
        .create(json!({ "kind": "npc", "title": "Hidden villain" }))
        .await;
    let (status, _) = c.send("GET", &format!("/{}", id(&secret)), None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let body = json!({ "kind": "quest", "title": "Spy", "links": [id(&secret)] });
    let (status, _) = c.send("POST", "", Some(body)).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(c.titles("").await.is_empty());
}

#[tokio::test]
async fn test_players_never_read_gm_notes() {
    let c = setup().await;
    let secret = c
        .create(json!({ "kind": "npc", "title": "Traitor", "body": "Works for the cult." }))
        .await;
    let player = register_and_login(&c.app).await;
    let invite_uri = format!("/campaigns/{}/invites", c.id);
    let invite = call(&c.app, "POST", &invite_uri, None, Some(&c.gm)).await;
    let code = json_body(invite).await["code"]
        .as_str()
        .unwrap()
        .to_string();
    let joined = call(
        &c.app,
        "POST",
        "/campaigns/join",
        Some(json!({ "code": code })),
        Some(&player),
    )
    .await;
    assert_eq!(joined.status(), StatusCode::CREATED);

    for path in [String::new(), format!("/{}", id(&secret))] {
        let (status, body) = c.send_as(&player, "GET", &path, None).await;

        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(!body.to_string().contains("cult"), "leak in {body}");
    }
}
