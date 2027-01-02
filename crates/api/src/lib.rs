/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** lib.rs
 */

pub mod auth;
pub mod background;
pub mod error;
pub mod fog;
pub mod grid;
pub mod live;
pub mod measure;
pub mod models;
pub mod pdf;
pub mod placement;
pub mod projection;
pub mod realtime;
pub mod routes;
pub mod security;
pub mod template;
pub mod vision;

use axum::{
    Extension, Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, Method, header},
    middleware::{from_fn, from_fn_with_state},
    routing::{delete, get, patch, post, put},
};
use sqlx::PgPool;
use tower_http::cors::CorsLayer;

use crate::{
    auth::permissions::{require_auth, require_gm, require_member},
    realtime::Hub,
    security::{
        attach_security_config, csrf_origin_check, rate_limit_auth, rate_limit_heavy,
        rate_limit_join, security_headers,
    },
};

fn build_cors_layer() -> CorsLayer {
    let origins: Vec<HeaderValue> = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
        .split(',')
        .filter_map(|origin| origin.trim().parse::<HeaderValue>().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true)
}

pub fn create_app(pool: PgPool) -> Router {
    create_app_with_hub(pool, Hub::new())
}

pub fn create_app_with_hub(pool: PgPool, hub: Hub) -> Router {
    let auth_rate_limited = Router::new()
        .route("/auth/register", post(routes::auth::register))
        .route("/auth/login", post(routes::auth::login))
        .route_layer(from_fn(rate_limit_auth));

    let authenticated_base = Router::new()
        .route("/auth/me", get(routes::auth::me))
        .route("/auth/logout", post(routes::auth::logout))
        .route("/auth/logout-all", post(routes::auth::logout_all))
        .route(
            "/campaigns",
            post(routes::campaigns::create_campaign).get(routes::campaigns::list_campaigns),
        )
        .route(
            "/campaigns/joined",
            get(routes::campaigns::list_joined_campaigns),
        );

    let authenticated_join = Router::new()
        .route("/campaigns/join", post(routes::invites::join_campaign))
        .route_layer(from_fn(rate_limit_join));

    let authenticated_probability = Router::new()
        .route(
            "/dice/probability",
            post(routes::probability::get_probability),
        )
        .route_layer(from_fn(rate_limit_heavy));

    let authenticated = authenticated_base
        .merge(authenticated_join)
        .merge(authenticated_probability)
        .route_layer(from_fn_with_state(pool.clone(), require_auth));

    let members_base = Router::new()
        .route("/campaigns/{id}", get(routes::campaigns::get_campaign))
        .route(
            "/campaigns/{id}/members",
            get(routes::campaigns::list_members),
        )
        .route("/campaigns/{id}/ws", get(routes::ws::connect))
        .route(
            "/campaigns/{id}/rolls",
            post(routes::rolls::roll_dice).get(routes::rolls::get_rolls),
        )
        .route("/campaigns/{id}/maps", get(routes::maps::list_maps))
        .route("/campaigns/{id}/maps/{map_id}", get(routes::maps::get_map))
        .route(
            "/campaigns/{id}/maps/{map_id}/fog",
            get(routes::fog::get_fog),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/player-view",
            get(routes::player_view::get_player_view),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/measure",
            post(routes::measure::measure),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/template",
            post(routes::measure::template),
        )
        .route(
            "/campaigns/{id}/character-options",
            get(routes::characters::options),
        )
        .route(
            "/campaigns/{id}/characters",
            get(routes::characters::list_mine).post(routes::characters::create),
        );

    let members_pdf = Router::new()
        .route(
            "/campaigns/{id}/characters/{character_id}/pdf",
            get(routes::character_pdf::export_character_pdf),
        )
        .route_layer(from_fn(rate_limit_heavy));

    let members_background = Router::new()
        .route(
            "/campaigns/{id}/maps/{map_id}/background",
            get(routes::background::get_background),
        )
        .route_layer(from_fn(rate_limit_heavy));

    let members = members_base
        .merge(members_pdf)
        .merge(members_background)
        .route_layer(from_fn_with_state(pool.clone(), require_member));

    let game_master = Router::new()
        .route(
            "/campaigns/{id}",
            patch(routes::campaigns::update_campaign).delete(routes::campaigns::delete_campaign),
        )
        .route(
            "/campaigns/{id}/invites",
            post(routes::invites::create_invite).get(routes::invites::list_invites),
        )
        .route(
            "/campaigns/{id}/invites/{invite_id}",
            delete(routes::invites::revoke_invite),
        )
        .route(
            "/campaigns/{id}/encounters",
            get(routes::encounters::list_encounters).post(routes::encounters::create_encounter),
        )
        .route(
            "/campaigns/{id}/encounters/evaluate",
            post(routes::encounters::evaluate),
        )
        .route(
            "/campaigns/{id}/encounters/{encounter_id}",
            get(routes::encounters::get_encounter)
                .patch(routes::encounters::update_encounter)
                .delete(routes::encounters::delete_encounter),
        )
        .route(
            "/campaigns/{id}/encounters/{encounter_id}/place",
            post(routes::encounters::place_encounter),
        )
        .route(
            "/campaigns/{id}/notes",
            get(routes::notes::list_notes).post(routes::notes::create_note),
        )
        .route(
            "/campaigns/{id}/notes/{note_id}",
            get(routes::notes::get_note)
                .patch(routes::notes::update_note)
                .delete(routes::notes::delete_note),
        )
        .route("/campaigns/{id}/monsters", get(routes::monsters::search))
        .route(
            "/campaigns/{id}/monsters/filters",
            get(routes::monsters::filters),
        )
        .route(
            "/campaigns/{id}/monsters/{slug}",
            get(routes::monsters::get_monster),
        )
        .route("/campaigns/{id}/maps", post(routes::maps::create_map))
        .route(
            "/campaigns/{id}/maps/{map_id}",
            patch(routes::maps::update_map).delete(routes::maps::delete_map),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/background",
            put(routes::background::put_background)
                .delete(routes::background::delete_background)
                .layer(DefaultBodyLimit::max(background::MAX_BYTES + 1024)),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/fog/reveal",
            post(routes::fog::reveal),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/fog/hide",
            post(routes::fog::hide),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/fog/reveal-from-sight",
            post(routes::fog::reveal_from_sight),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/layers",
            get(routes::layers::list_layers).post(routes::layers::create_layer),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/layers/{layer_id}",
            patch(routes::layers::update_layer).delete(routes::layers::delete_layer),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/pawns",
            get(routes::pawns::list_pawns).post(routes::pawns::create_pawn),
        )
        .route(
            "/campaigns/{id}/maps/{map_id}/pawns/{pawn_id}",
            patch(routes::pawns::update_pawn).delete(routes::pawns::delete_pawn),
        )
        .route_layer(from_fn_with_state(pool.clone(), require_gm));

    Router::new()
        .merge(auth_rate_limited)
        .merge(authenticated)
        .merge(members)
        .merge(game_master)
        .layer(from_fn(security_headers))
        .layer(from_fn(csrf_origin_check))
        .layer(build_cors_layer())
        .layer(from_fn(attach_security_config))
        .layer(DefaultBodyLimit::max(1024 * 1024))
        .layer(Extension(hub))
        .with_state(pool)
}
