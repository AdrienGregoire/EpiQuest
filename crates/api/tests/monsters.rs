/*
 ** EPITECH PROJECT, 2026
 ** monsters.rs
 ** File description:
 ** integration tests for the bestiary search
 */

mod common;

use api::create_app;
use axum::{Router, http::StatusCode};
use common::{call, json_body, register_and_login, setup_test_pool};
use serde_json::{Value, json};
use sqlx::PgPool;

struct Bestiary {
    app: Router,
    gm: String,
    campaign_id: String,
    tag: String,
}

// (name, challenge rating, size, type, hit points)
const MONSTERS: &[(&str, f64, &str, &str, i32)] = &[
    ("Goblin", 0.25, "Small", "Humanoid", 7),
    ("Goblin Boss", 1.0, "Small", "Humanoid", 21),
    ("Owlbear", 3.0, "Large", "Monstrosity", 59),
    ("Young Red Dragon", 10.0, "Large", "Dragon", 178),
    ("Rat", 0.0, "Tiny", "Beast", 1),
];

/// Inserts the test monsters, named after a unique tag so the searches only see them.
async fn seed(pool: &PgPool, tag: &str) {
    for &(name, cr, size, monster_type, hit_points) in MONSTERS {
        let name = format!("{tag} {name}");
        let slug = name.to_lowercase().replace(' ', "-");

        sqlx::query(
            "INSERT INTO monsters (slug, name, challenge_rating, size, monster_type,
                                   armor_class, hit_points, hit_dice, experience_points, data)
             VALUES ($1, $2, $3::float8::numeric, $4, $5, 12, $6, '2d6', 50, $7)",
        )
        .bind(&slug)
        .bind(&name)
        .bind(cr)
        .bind(size)
        .bind(monster_type)
        .bind(hit_points)
        .bind(json!({ "actions": [{ "name": "Bite" }] }))
        .execute(pool)
        .await
        .unwrap();
    }
}

async fn setup() -> Bestiary {
    let pool = setup_test_pool().await;
    let tag = format!("t{}", &uuid::Uuid::new_v4().simple().to_string()[..12]);

    seed(&pool, &tag).await;
    let app = create_app(pool);
    let gm = register_and_login(&app).await;
    let response = call(
        &app,
        "POST",
        "/campaigns",
        Some(json!({ "name": "Bestiary" })),
        Some(&gm),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let campaign_id = json_body(response).await["id"]
        .as_str()
        .unwrap()
        .to_string();

    Bestiary {
        app,
        gm,
        campaign_id,
        tag,
    }
}

impl Bestiary {
    async fn get(&self, path: &str) -> (StatusCode, Value) {
        let uri = format!("/campaigns/{}/monsters{path}", self.campaign_id);
        let response = call(&self.app, "GET", &uri, None, Some(&self.gm)).await;
        let status = response.status();

        (status, json_body(response).await)
    }

    /// Searches among the test monsters only, returning their names without the tag.
    async fn names(&self, filters: &str) -> Vec<String> {
        let (status, body) = self.get(&format!("?q={}{filters}", self.tag)).await;

        assert_eq!(status, StatusCode::OK, "{body}");
        body["monsters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| {
                m["name"]
                    .as_str()
                    .unwrap()
                    .trim_start_matches(&format!("{} ", self.tag))
                    .to_string()
            })
            .collect()
    }
}

#[tokio::test]
async fn test_search_by_name_orders_by_challenge_rating() {
    let b = setup().await;

    assert_eq!(
        b.names("").await,
        [
            "Rat",
            "Goblin",
            "Goblin Boss",
            "Owlbear",
            "Young Red Dragon"
        ]
    );
    assert_eq!(b.names("%20gOBLin").await, ["Goblin", "Goblin Boss"]);
}

#[tokio::test]
async fn test_search_filters_by_type_and_size() {
    let b = setup().await;

    assert_eq!(
        b.names("&monster_type=humanoid").await,
        ["Goblin", "Goblin Boss"]
    );
    assert_eq!(
        b.names("&size=Large").await,
        ["Owlbear", "Young Red Dragon"]
    );
    assert_eq!(
        b.names("&size=large&monster_type=Dragon").await,
        ["Young Red Dragon"]
    );
    assert!(b.names("&monster_type=Undead").await.is_empty());
}

#[tokio::test]
async fn test_search_filters_by_challenge_rating_range() {
    let b = setup().await;

    assert_eq!(b.names("&cr_max=0.25").await, ["Rat", "Goblin"]);
    assert_eq!(
        b.names("&cr_min=1&cr_max=3").await,
        ["Goblin Boss", "Owlbear"]
    );
    assert_eq!(b.names("&cr_min=10").await, ["Young Red Dragon"]);
}

#[tokio::test]
async fn test_search_paginates_with_the_full_total() {
    let b = setup().await;
    let (status, body) = b.get(&format!("?q={}&limit=2&offset=1", b.tag)).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 5);
    assert_eq!(body["monsters"].as_array().unwrap().len(), 2);
    assert_eq!(b.names("&limit=2&offset=4").await.len(), 1);
    assert!(b.names("&offset=10").await.is_empty());
}

#[tokio::test]
async fn test_search_treats_wildcards_literally() {
    let b = setup().await;
    let (status, body) = b.get("?q=%25").await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 0);
}

#[tokio::test]
async fn test_search_rejects_invalid_filters() {
    let b = setup().await;

    for query in [
        "?size=Colossal",
        "?cr_min=-1",
        "?cr_max=40",
        "?cr_min=5&cr_max=1",
        "?limit=0",
        "?limit=101",
        "?offset=-1",
        "?cr_min=abc",
    ] {
        // A malformed number is rejected by the extractor, with a plain text body.
        let uri = format!("/campaigns/{}/monsters{query}", b.campaign_id);
        let status = call(&b.app, "GET", &uri, None, Some(&b.gm)).await.status();

        assert!(status.is_client_error(), "{query} gave {status}");
    }
}

#[tokio::test]
async fn test_monster_stat_block() {
    let b = setup().await;
    let slug = format!("{}-owlbear", b.tag);
    let (status, body) = b.get(&format!("/{slug}")).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["slug"], slug.as_str());
    assert_eq!(body["challenge_rating"], 3.0);
    assert_eq!(body["size"], "Large");
    assert_eq!(body["hit_points"], 59);
    assert_eq!(body["hit_dice"], "2d6");
    assert_eq!(body["data"]["actions"][0]["name"], "Bite");
}

#[tokio::test]
async fn test_unknown_monster_is_not_found() {
    let b = setup().await;
    let (status, _) = b.get(&format!("/{}-tarrasque", b.tag)).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_filters_list_the_available_values() {
    let b = setup().await;
    let (status, body) = b.get("/filters").await;

    assert_eq!(status, StatusCode::OK);
    let types: Vec<&str> = body["monster_types"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    for expected in ["Beast", "Dragon", "Humanoid", "Monstrosity"] {
        assert!(types.contains(&expected), "missing {expected}");
    }
    let sizes: Vec<&str> = body["sizes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let tiny = sizes.iter().position(|s| *s == "Tiny").unwrap();
    let large = sizes.iter().position(|s| *s == "Large").unwrap();
    assert!(tiny < large, "sizes must go from smallest to largest");
    let ratings = body["challenge_ratings"].as_array().unwrap();
    assert!(ratings.contains(&json!(0.25)));
}
