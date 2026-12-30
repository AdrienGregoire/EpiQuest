/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** security.rs
 */

use std::{
    collections::{HashMap, VecDeque},
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    Json,
    extract::{ConnectInfo, Request},
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Clone, Debug)]
pub struct SecurityConfig {
    pub allowed_origins: Vec<String>,
    pub hsts_enabled: bool,
    pub trust_proxy: bool,
}

impl SecurityConfig {
    pub fn from_env(hsts_enabled: bool) -> Self {
        let allowed_origins = std::env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:5173,http://127.0.0.1:5173".to_string())
            .split(',')
            .map(|origin| origin.trim().to_string())
            .filter(|origin| !origin.is_empty())
            .collect();
        let trust_proxy = std::env::var("TRUST_PROXY")
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        Self {
            allowed_origins,
            hsts_enabled,
            trust_proxy,
        }
    }
}

#[derive(Clone)]
pub struct RateLimiter {
    max_requests: usize,
    window: Duration,
    buckets: Arc<Mutex<HashMap<IpAddr, VecDeque<Instant>>>>,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            max_requests,
            window,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check(&self, ip: IpAddr) -> Result<(), u64> {
        let now = Instant::now();
        let mut guard = self
            .buckets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let queue = guard.entry(ip).or_default();

        while let Some(&front) = queue.front() {
            if now.duration_since(front) >= self.window {
                queue.pop_front();
            } else {
                break;
            }
        }

        if queue.len() >= self.max_requests {
            let retry_after = queue
                .front()
                .map(|&oldest| {
                    self.window
                        .saturating_sub(now.duration_since(oldest))
                        .as_secs()
                        .max(1)
                })
                .unwrap_or(1);
            return Err(retry_after);
        }

        queue.push_back(now);
        Ok(())
    }
}

fn has_session_cookie(headers: &axum::http::HeaderMap, cookie_name: &str) -> bool {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .any(|raw| {
            raw.split(';').any(|part| {
                let mut kv = part.trim().splitn(2, '=');
                kv.next() == Some(cookie_name) && kv.next().is_some_and(|v| !v.trim().is_empty())
            })
        })
}

fn origin_from_referer(referer: &str) -> Option<String> {
    let (scheme_part, rest) = referer.split_once("://")?;
    let authority = rest.split('/').next()?;
    if scheme_part.is_empty() || authority.is_empty() {
        return None;
    }
    Some(format!("{scheme_part}://{authority}"))
}

fn client_ip(request: &Request, trust_proxy: bool) -> IpAddr {
    if trust_proxy
        && let Some(forwarded) = request
            .headers()
            .get("x-forwarded-for")
            .and_then(|value| value.to_str().ok())
            .and_then(|raw| raw.split(',').next())
            .map(str::trim)
            .and_then(|ip| ip.parse::<IpAddr>().ok())
    {
        return forwarded;
    }

    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|connect_info| connect_info.0.ip())
        .unwrap_or(IpAddr::from([127, 0, 0, 1]))
}

pub async fn attach_security_config(mut request: Request, next: Next) -> Response {
    let hsts_enabled = crate::auth::session::cookie_secure();
    let cfg = SecurityConfig::from_env(hsts_enabled);
    request.extensions_mut().insert(cfg);
    next.run(request).await
}

pub async fn security_headers(request: Request, next: Next) -> Response {
    let hsts_enabled = request
        .extensions()
        .get::<SecurityConfig>()
        .map(|cfg| cfg.hsts_enabled)
        .unwrap_or_else(crate::auth::session::cookie_secure);

    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("geolocation=(), microphone=(), camera=()"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; font-src 'self'; connect-src 'self'",
        ),
    );
    if hsts_enabled {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }

    response
}

pub async fn csrf_origin_check(request: Request, next: Next) -> Response {
    let is_state_changing = matches!(
        *request.method(),
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    );
    if !is_state_changing {
        return next.run(request).await;
    }

    if !has_session_cookie(request.headers(), crate::auth::session::SESSION_COOKIE) {
        return next.run(request).await;
    }

    let allowed_origins = request
        .extensions()
        .get::<SecurityConfig>()
        .map(|cfg| cfg.allowed_origins.clone())
        .unwrap_or_else(|| SecurityConfig::from_env(false).allowed_origins);

    let candidate = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string)
        .or_else(|| {
            request
                .headers()
                .get(header::REFERER)
                .and_then(|value| value.to_str().ok())
                .and_then(origin_from_referer)
        });

    match candidate {
        Some(origin) if allowed_origins.iter().any(|allowed| allowed == &origin) => {
            next.run(request).await
        }
        _ => {
            tracing::warn!(
                path = %request.uri().path(),
                method = %request.method(),
                "CSRF origin check failed"
            );
            (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "Invalid request origin" })),
            )
                .into_response()
        }
    }
}

pub async fn rate_limit_auth(request: Request, next: Next) -> Response {
    let limiter = RateLimiter::new(10, Duration::from_secs(60));
    apply_rate_limit(limiter, request, next).await
}

pub async fn rate_limit_join(request: Request, next: Next) -> Response {
    let limiter = RateLimiter::new(20, Duration::from_secs(60));
    apply_rate_limit(limiter, request, next).await
}

pub async fn rate_limit_heavy(request: Request, next: Next) -> Response {
    let limiter = RateLimiter::new(30, Duration::from_secs(60));
    apply_rate_limit(limiter, request, next).await
}

async fn apply_rate_limit(limiter: RateLimiter, request: Request, next: Next) -> Response {
    let trust_proxy = request
        .extensions()
        .get::<SecurityConfig>()
        .map(|cfg| cfg.trust_proxy)
        .unwrap_or(false);
    let ip = client_ip(&request, trust_proxy);

    if let Err(retry_after) = limiter.check(ip) {
        tracing::warn!(%ip, path = %request.uri().path(), "Rate limit exceeded");
        let mut response = (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({ "error": "Too many requests" })),
        )
            .into_response();
        response.headers_mut().insert(
            header::RETRY_AFTER,
            HeaderValue::from_str(&retry_after.to_string())
                .unwrap_or_else(|_| HeaderValue::from_static("1")),
        );
        return response;
    }

    next.run(request).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_origin_from_referer() {
        assert_eq!(
            origin_from_referer("https://app.epiquest.local/campaigns/1"),
            Some("https://app.epiquest.local".to_string())
        );
        assert_eq!(origin_from_referer("invalid"), None);
    }

    #[test]
    fn test_rate_limiter_enforces_quota() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));
        let ip = IpAddr::from([192, 0, 2, 10]);

        assert!(limiter.check(ip).is_ok());
        assert!(limiter.check(ip).is_ok());
        assert!(limiter.check(ip).is_err());
    }
}
