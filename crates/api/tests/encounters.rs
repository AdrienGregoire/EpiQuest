/*
 ** EPITECH PROJECT, 2026
 ** encounters.rs
 ** File description:
 ** integration tests for the encounter builder
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Builder {
    app: Router,
    pool: PgPool,
    gm: String,
    campaign_id: String,
    tag: String,
}

// (name, challenge rating, experience points)
const MONSTERS: &[(&str, f64, i32)] = &[
    ("goblin", 0.25, 50),
    ("bugbear", 1.0, 200),
    ("ogre", 2.0, 450),
];

async fn setup() -> Builder {
    let pool = setup_test_pool().await;
    let tag = format!("e{}", &Uuid::new_v4().simple().to_string()[..12]);

    for &(name, cr, xp) in MONSTERS {
        sqlx::query(
            "INSERT INTO monsters (slug, name, challenge_rating, size, monster_type,
                                   hit_points, experience_points)
             VALUES ($1, $2, $3::float8::numeric, 'Medium', 'Humanoid', 10, $4)",
        )
        .bind(format!("{tag}-{name}"))
        .bind(format!("{tag} {name}"))
        .bind(cr)
        .bind(xp)
        .execute(&pool)
        .await
        .unwrap();
    }
    let app = create_app(pool.clone());
    let gm = register_and_login(&app).await;
    let response = call(
        &app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Encounters" })),
        Some(&gm),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let campaign_id = json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    Builder {
        app,
        pool,
        gm,
        campaign_id,
        tag,
    }
}

impl Builder {
    fn slug(&self, name: &str) -> String {
        format!("{}-{name}", self.tag)
    }

    fn monsters(&self, entries: &[(&str, u32)]) -> Value {
        entries
            .iter()
            .map(|(name, count)| json!({ "slug": self.slug(name), "count": count }))
            .collect()
    }

    async fn send(&self, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let uri = format!("/campaigns/{}/encounters{path}", self.campaign_id);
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

    /// Adds a character of `level` to the campaign.
    async fn add_character(&self, level: i16) {
        let suffix = Uuid::new_v4();
        let class_id: Uuid = sqlx::query_scalar(
            "INSERT INTO classes (slug, name, hit_die) VALUES ($1, 'Fighter', 10) RETURNING id",
        )
        .bind(format!("fighter-{suffix}"))
        .fetch_one(&self.pool)
        .await
        .unwrap();
        let species_id: Uuid = sqlx::query_scalar(
            "INSERT INTO species (slug, name, speed, size)
             VALUES ($1, 'Human', 30, 'Medium') RETURNING id",
        )
        .bind(format!("human-{suffix}"))
        .fetch_one(&self.pool)
        .await
        .unwrap();
        let owner_id: Uuid = sqlx::query_scalar("SELECT gm_id FROM campaigns WHERE id = $1::uuid")
            .bind(&self.campaign_id)
            .fetch_one(&self.pool)
            .await
            .unwrap();

        sqlx::query(
            "INSERT INTO characters (campaign_id, owner_id, name, class_id, species_id, level,
                                     hp_current, hp_max, armor_class)
             VALUES ($1::uuid, $2, 'Hero', $3, $4, $5, 10, 10, 15)",
        )
        .bind(&self.campaign_id)
        .bind(owner_id)
        .bind(class_id)
        .bind(species_id)
        .bind(level)
        .execute(&self.pool)
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn test_evaluate_rates_monsters_against_given_levels() {
    let b = setup().await;
    let body = json!({ "monsters": b.monsters(&[("goblin", 4)]), "party_levels": [1, 1, 1, 1] });
    let (status, evaluation) = b.send("POST", "/evaluate", Some(body)).await;

    assert_eq!(status, StatusCode::OK, "{evaluation}");
    assert_eq!(evaluation["rating"]["total_xp"], 200);
    assert_eq!(evaluation["rating"]["difficulty"], "easy");
    assert_eq!(
        evaluation["rating"]["budget"],
        json!({ "easy": 200, "medium": 300, "hard": 400 })
    );
    assert_eq!(evaluation["party_from_campaign"], false);
    assert_eq!(evaluation["monsters"][0]["count"], 4);
    assert_eq!(evaluation["monsters"][0]["experience_points"], 50);
}

#[tokio::test]
async fn test_difficulty_follows_the_monsters_picked() {
    let b = setup().await;
    let cases: [(&[(&str, u32)], &str); 4] = [
        (&[("goblin", 4)], "easy"),
        (&[("goblin", 2), ("bugbear", 1)], "medium"),
        (&[("goblin", 4), ("bugbear", 1)], "hard"),
        (&[("ogre", 1)], "deadly"),
    ];

    for (monsters, expected) in cases {
        let body = json!({ "monsters": b.monsters(monsters), "party_levels": [1, 1, 1, 1] });
        let (status, evaluation) = b.send("POST", "/evaluate", Some(body)).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(evaluation["rating"]["difficulty"], expected, "{monsters:?}");
    }
}

#[tokio::test]
async fn test_party_defaults_to_the_campaign_characters() {
    let b = setup().await;
    let body = json!({ "monsters": b.monsters(&[("ogre", 1)]) });
    let (_, evaluation) = b.send("POST", "/evaluate", Some(body.clone())).await;

    assert_eq!(evaluation["party_levels"], json!([]));
    assert_eq!(evaluation["rating"], Value::Null);
    b.add_character(3).await;
    b.add_character(3).await;
    let (_, evaluation) = b.send("POST", "/evaluate", Some(body)).await;

    assert_eq!(evaluation["party_from_campaign"], true);
    assert_eq!(evaluation["party_levels"], json!([3, 3]));
    assert_eq!(evaluation["rating"]["difficulty"], "medium");
}

#[tokio::test]
async fn test_encounter_crud() {
    let b = setup().await;
    let body = json!({
        "name": "  Goblin ambush  ",
        "monsters": b.monsters(&[("goblin", 3)]),
        "party_levels": [2, 2],
    });
    let (status, created) = b.send("POST", "", Some(body)).await;

    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["name"], "Goblin ambush");
    assert_eq!(created["status"], "draft");
    assert_eq!(created["rating"]["total_xp"], 150);
    let id = created["id"].as_str().unwrap();
    let (status, list) = b.send("GET", "", None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.as_array().unwrap().len(), 1);
    let patch = json!({ "monsters": b.monsters(&[("goblin", 3), ("bugbear", 1)]) });
    let (status, updated) = b.send("PATCH", &format!("/{id}"), Some(patch)).await;

    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["name"], "Goblin ambush");
    assert_eq!(updated["party_levels"], json!([2, 2]));
    assert_eq!(updated["rating"]["total_xp"], 350);
    assert_eq!(updated["rating"]["difficulty"], "hard");
    let (status, fetched) = b.send("GET", &format!("/{id}"), None).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["monsters"].as_array().unwrap().len(), 2);
    let (status, _) = b.send("DELETE", &format!("/{id}"), None).await;

    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = b.send("GET", &format!("/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_invalid_encounters_are_rejected() {
    let b = setup().await;
    let invalid = [
        json!({ "name": " " }),
        json!({ "name": "A", "monsters": [{ "slug": "no-such-monster", "count": 1 }] }),
        json!({ "name": "A", "monsters": b.monsters(&[("goblin", 0)]) }),
        json!({ "name": "A", "monsters": b.monsters(&[("goblin", 1), ("goblin", 1)]) }),
        json!({ "name": "A", "party_levels": [21] }),
    ];

    for body in invalid {
        let (status, _) = b.send("POST", "", Some(body.clone())).await;

        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    let (_, list) = b.send("GET", "", None).await;
    assert_eq!(list, json!([]));
}

#[tokio::test]
async fn test_patch_validation() {
    let b = setup().await;
    let (_, created) = b.send("POST", "", Some(json!({ "name": "Empty" }))).await;
    let id = created["id"].as_str().unwrap();

    let (status, _) = b.send("PATCH", &format!("/{id}"), Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let body = json!({ "monsters": [{ "slug": "no-such-monster", "count": 1 }] });
    let (status, _) = b.send("PATCH", &format!("/{id}"), Some(body)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let missing = format!("/{}", Uuid::new_v4());
    let (status, _) = b
        .send("PATCH", &missing, Some(json!({ "name": "B" })))
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = b.send("DELETE", &missing, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_encounters_of_another_campaign_are_hidden() {
    let b = setup().await;
    let (_, created) = b.send("POST", "", Some(json!({ "name": "Secret" }))).await;
    let id = created["id"].as_str().unwrap();
    let other = setup().await;
    let (status, _) = other.send("GET", &format!("/{id}"), None).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}
