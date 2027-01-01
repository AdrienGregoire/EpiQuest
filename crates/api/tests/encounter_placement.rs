/*
 ** EPITECH PROJECT, 2026
 ** encounter_placement.rs
 ** File description:
 ** integration tests for the one-click encounter placement
 */

mod common;

use std::collections::HashSet;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use uuid::Uuid;

struct Table {
    app: Router,
    gm: String,
    campaign_id: String,
    tag: String,
}

async fn setup() -> Table {
    let pool = setup_test_pool().await;
    let tag = format!("p{}", &Uuid::new_v4().simple().to_string()[..12]);

    for (name, size, xp) in [("Goblin", "Small", 50), ("Ogre", "Large", 450)] {
        sqlx::query(
            "INSERT INTO monsters (slug, name, challenge_rating, size, monster_type,
                                   hit_points, experience_points)
             VALUES ($1, $2, 1, $3, 'Humanoid', 10, $4)",
        )
        .bind(format!("{tag}-{}", name.to_lowercase()))
        .bind(name)
        .bind(size)
        .bind(xp)
        .execute(&pool)
        .await
        .unwrap();
    }
    let app = create_app(pool);
    let gm = register_and_login(&app).await;
    let response = call(
        &app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Placement" })),
        Some(&gm),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let campaign_id = json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    Table {
        app,
        gm,
        campaign_id,
        tag,
    }
}

impl Table {
    async fn send(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let uri = format!("/campaigns/{}{path}", self.campaign_id);
        let response = call(&self.app, method, &uri, body, Some(&self.gm)).await;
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

    async fn map(&self, width: i32, height: i32) -> String {
        let body = json!({ "name": "Cave", "width": width, "height": height });
        let (status, map) = self.send("POST", "/maps", Some(body)).await;

        assert_eq!(status, StatusCode::CREATED, "{map}");
        map["id"].as_str().unwrap().to_string()
    }

    async fn encounter(&self, monsters: &[(&str, u32)]) -> String {
        let monsters: Vec<Value> = monsters
            .iter()
            .map(|(name, count)| json!({ "slug": format!("{}-{name}", self.tag), "count": count }))
            .collect();
        let body = json!({ "name": "Ambush", "monsters": monsters });
        let (status, encounter) = self.send("POST", "/encounters", Some(body)).await;

        assert_eq!(status, StatusCode::CREATED, "{encounter}");
        encounter["id"].as_str().unwrap().to_string()
    }

    async fn place(&self, encounter: &str, body: Value) -> (StatusCode, Value) {
        self.send(
            "POST",
            &format!("/encounters/{encounter}/place"),
            Some(body),
        )
        .await
    }

    async fn pawns(&self, map: &str) -> Vec<Value> {
        let (status, pawns) = self.send("GET", &format!("/maps/{map}/pawns"), None).await;

        assert_eq!(status, StatusCode::OK);
        pawns.as_array().unwrap().clone()
    }
}

fn covered(pawns: &[Value]) -> Vec<(i64, i64)> {
    pawns
        .iter()
        .flat_map(|p| {
            let (x, y, size) = (
                p["x"].as_i64().unwrap(),
                p["y"].as_i64().unwrap(),
                p["size"].as_i64().unwrap(),
            );

            (0..size).flat_map(move |dy| (0..size).map(move |dx| (x + dx, y + dy)))
        })
        .collect()
}

#[tokio::test]
async fn test_place_drops_every_monster_around_the_click() {
    let t = setup().await;
    let map = t.map(10, 10).await;
    let encounter = t.encounter(&[("goblin", 3), ("ogre", 1)]).await;
    let (status, placed) = t
        .place(&encounter, json!({ "map_id": map, "x": 5, "y": 5 }))
        .await;

    assert_eq!(status, StatusCode::CREATED, "{placed}");
    let pawns = placed["pawns"].as_array().unwrap();
    let names: Vec<&str> = pawns.iter().map(|p| p["name"].as_str().unwrap()).collect();

    assert_eq!(names, ["Goblin 1", "Goblin 2", "Goblin 3", "Ogre"]);
    assert_eq!(pawns[3]["size"], 2);
    assert!(pawns.iter().all(|p| p["visible_to_players"] == false));
    let cells = covered(pawns);
    let unique: HashSet<_> = cells.iter().collect();

    assert_eq!(cells.len(), unique.len(), "pawns overlap: {cells:?}");
    assert!(
        cells
            .iter()
            .all(|&(x, y)| (x - 5).abs() <= 3 && (y - 5).abs() <= 3),
        "pawns are scattered: {cells:?}"
    );
    assert_eq!(t.pawns(&map).await.len(), 4);
    let (_, saved) = t
        .send("GET", &format!("/encounters/{encounter}"), None)
        .await;

    assert_eq!(saved["status"], "placed");
    assert_eq!(saved["map_id"], map.as_str());
}

#[tokio::test]
async fn test_place_avoids_pawns_already_on_the_map() {
    let t = setup().await;
    let map = t.map(6, 6).await;
    let hero = json!({ "name": "Hero", "x": 2, "y": 2 });
    let (status, _) = t
        .send("POST", &format!("/maps/{map}/pawns"), Some(hero))
        .await;

    assert_eq!(status, StatusCode::CREATED);
    let encounter = t.encounter(&[("goblin", 2)]).await;
    let body = json!({ "map_id": map, "x": 2, "y": 2, "visible_to_players": true });
    let (status, placed) = t.place(&encounter, body).await;

    assert_eq!(status, StatusCode::CREATED, "{placed}");
    let pawns = placed["pawns"].as_array().unwrap();

    assert!(pawns.iter().all(|p| p["visible_to_players"] == true));
    assert!(!covered(pawns).contains(&(2, 2)));
}

#[tokio::test]
async fn test_place_is_all_or_nothing_when_room_is_missing() {
    let t = setup().await;
    let map = t.map(4, 4).await;
    // A wall along x = 1 closes the first column.
    let walls: Vec<Value> = (0..4)
        .map(|y| json!({ "x": 1, "y": y, "orientation": "vertical", "kind": "wall" }))
        .collect();
    let (status, _) = t
        .send(
            "PATCH",
            &format!("/maps/{map}"),
            Some(json!({ "walls": walls })),
        )
        .await;

    assert_eq!(status, StatusCode::OK);
    let encounter = t.encounter(&[("goblin", 5)]).await;
    let (status, _) = t
        .place(&encounter, json!({ "map_id": map, "x": 0, "y": 0 }))
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(t.pawns(&map).await.is_empty());
    let (status, placed) = t
        .place(&encounter, json!({ "map_id": map, "x": 3, "y": 3 }))
        .await;

    assert_eq!(status, StatusCode::CREATED);
    assert!(
        covered(placed["pawns"].as_array().unwrap())
            .iter()
            .all(|&(x, _)| x >= 1)
    );
}

#[tokio::test]
async fn test_place_rejects_bad_requests() {
    let t = setup().await;
    let map = t.map(5, 5).await;
    let encounter = t.encounter(&[("goblin", 1)]).await;
    let (status, _) = t
        .place(&encounter, json!({ "map_id": map, "x": 5, "y": 0 }))
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let body = json!({ "map_id": map, "x": 0, "y": 0, "layer_id": Uuid::new_v4() });
    let (status, _) = t.place(&encounter, body).await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = t
        .place(
            &encounter,
            json!({ "map_id": Uuid::new_v4(), "x": 0, "y": 0 }),
        )
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = t
        .place(
            &Uuid::new_v4().to_string(),
            json!({ "map_id": map, "x": 0, "y": 0 }),
        )
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let empty = t.encounter(&[]).await;
    let (status, _) = t
        .place(&empty, json!({ "map_id": map, "x": 0, "y": 0 }))
        .await;

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(t.pawns(&map).await.is_empty());
}

#[tokio::test]
async fn test_place_refuses_a_map_of_another_campaign() {
    let t = setup().await;
    let other = setup().await;
    let foreign_map = other.map(5, 5).await;
    let encounter = t.encounter(&[("goblin", 1)]).await;
    let (status, _) = t
        .place(&encounter, json!({ "map_id": foreign_map, "x": 0, "y": 0 }))
        .await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(other.pawns(&foreign_map).await.is_empty());
}
