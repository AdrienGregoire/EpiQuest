/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** lib.rs
 */

pub mod auth;
pub mod error;
pub mod fog;
pub mod grid;
pub mod measure;
pub mod models;
pub mod pdf;
pub mod routes;
pub mod template;
pub mod vision;

use axum::{
    Router,
    middleware::from_fn_with_state,
    routing::{delete, get, patch, post},
};
use sqlx::PgPool;

use crate::auth::permissions::{require_auth, require_gm, require_member};

pub fn create_app(pool: PgPool) -> Router {
    let public = Router::new()
        .route("/auth/register", post(routes::auth::register))
        .route("/auth/login", post(routes::auth::login));
    let authenticated = Router::new()
        .route("/auth/me", get(routes::auth::me))
        .route("/auth/logout", post(routes::auth::logout))
        .route("/auth/logout-all", post(routes::auth::logout_all))
        .route(
            "/campaigns",
            post(routes::campaigns::create_campaign).get(routes::campaigns::list_campaigns),
        )
        .route("/campaigns/join", post(routes::invites::join_campaign))
        .route(
            "/campaigns/joined",
            get(routes::campaigns::list_joined_campaigns),
        )
        .route(
            "/dice/probability",
            post(routes::probability::get_probability),
        )
        .route_layer(from_fn_with_state(pool.clone(), require_auth));
    let members = Router::new()
        .route("/campaigns/{id}", get(routes::campaigns::get_campaign))
        .route(
            "/campaigns/{id}/members",
            get(routes::campaigns::list_members),
        )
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
        )
        .route(
            "/campaigns/{id}/characters/{character_id}/pdf",
            get(routes::character_pdf::export_character_pdf),
        )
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
        .route("/campaigns/{id}/maps", post(routes::maps::create_map))
        .route(
            "/campaigns/{id}/maps/{map_id}",
            patch(routes::maps::update_map).delete(routes::maps::delete_map),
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
        .merge(public)
        .merge(authenticated)
        .merge(members)
        .merge(game_master)
        .with_state(pool)
}
