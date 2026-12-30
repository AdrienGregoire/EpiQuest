/*
 ** EPITECH PROJECT, 2026
 ** auth.rs
 ** File description:
 ** auth routes and handlers
 */

use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use shared::{LoginRequest, RegisterRequest, UserResponse};
use sqlx::PgPool;
use std::sync::LazyLock;

use crate::{
    auth::{
        extractor::AuthUser,
        password::verify_password,
        session::{SESSION_COOKIE, SESSION_TTL_SECS, cookie_secure, generate_token, hash_token},
    },
    error::AppError,
    models::{session::Session, user::User},
};

const MAX_PASSWORD_LEN: usize = 128;

static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    crate::auth::password::hash_password("dummy-password").expect("failed to hash dummy password")
});

fn session_cookie(token: String, remember: bool) -> Cookie<'static> {
    let cookie = Cookie::build((SESSION_COOKIE, token))
        .http_only(true)
        .secure(cookie_secure())
        .same_site(SameSite::Lax)
        .path("/");

    if remember {
        cookie
            .max_age(time::Duration::seconds(SESSION_TTL_SECS))
            .build()
    } else {
        cookie.build()
    }
}

fn removal_cookie() -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, ""))
        .http_only(true)
        .secure(cookie_secure())
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::ZERO)
        .build()
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let username = payload.username.trim();

    if username.is_empty() {
        return Err(AppError::Validation("Username cannot be empty".to_string()));
    }
    if username.chars().count() > 50 || username.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "Username must be at most 50 characters without control characters".to_string(),
        ));
    }
    let email = payload.email.trim().to_lowercase();
    if email.is_empty()
        || email.len() > 254
        || email.chars().any(char::is_control)
        || !email.contains('@')
        || !email.contains('.')
    {
        return Err(AppError::Validation("Invalid email address".to_string()));
    }
    if payload.password.len() < 8 {
        return Err(AppError::Validation(
            "Password must be at least 8 characters".to_string(),
        ));
    }
    if payload.password.len() > MAX_PASSWORD_LEN {
        return Err(AppError::Validation(format!(
            "Password cannot exceed {MAX_PASSWORD_LEN} characters"
        )));
    }
    let password = payload.password;
    let password_hash =
        tokio::task::spawn_blocking(move || crate::auth::password::hash_password(&password))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .map_err(|e| AppError::Internal(e.to_string()))?;
    let user = User::create(&pool, username, &email, &password_hash).await?;
    let response = UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    };
    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn login(
    State(pool): State<PgPool>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Result<(CookieJar, Json<UserResponse>), AppError> {
    let remember = payload.remember;
    let email = payload.email.trim().to_lowercase();
    if email.is_empty() || email.len() > 254 || email.chars().any(char::is_control) {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }
    if payload.password.len() > MAX_PASSWORD_LEN {
        return Err(AppError::Unauthorized(
            "Invalid email or password".to_string(),
        ));
    }
    let user = User::find_by_email(&pool, &email).await?;
    let hash = user
        .as_ref()
        .map_or_else(|| DUMMY_HASH.to_string(), |u| u.password_hash.clone());
    let password = payload.password;
    let is_valid = tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let user = match user {
        Some(user) if is_valid => user,
        _ => {
            return Err(AppError::Unauthorized(
                "Invalid email or password".to_string(),
            ));
        }
    };
    let token = generate_token();
    Session::create(&pool, user.id, &hash_token(&token), SESSION_TTL_SECS).await?;
    Ok((jar.add(session_cookie(token, remember)), Json(user.into())))
}

pub async fn logout(
    State(pool): State<PgPool>,
    auth: AuthUser,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    Session::revoke(&pool, &auth.token_hash).await?;
    Ok((jar.remove(removal_cookie()), StatusCode::NO_CONTENT))
}

pub async fn logout_all(
    State(pool): State<PgPool>,
    auth: AuthUser,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), AppError> {
    Session::revoke_all_for_user(&pool, auth.user.id).await?;
    Ok((jar.remove(removal_cookie()), StatusCode::NO_CONTENT))
}

pub async fn me(auth: AuthUser) -> Json<UserResponse> {
    Json(auth.user.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_removal_cookie_is_hardened() {
        let cookie = removal_cookie();
        assert_eq!(cookie.http_only(), Some(true));
        assert_eq!(cookie.same_site(), Some(SameSite::Lax));
        assert_eq!(cookie.path(), Some("/"));
        assert_eq!(cookie.max_age(), Some(time::Duration::ZERO));
    }
}
