/*
 ** EPITECH PROJECT, 2026
 ** ws.rs
 ** File description:
 ** WebSocket route: one live connection per client and campaign
 */

use axum::{
    Extension,
    extract::{
        State, WebSocketUpgrade,
        ws::{CloseFrame, Message, WebSocket, close_code},
    },
    http::{HeaderMap, header},
    response::Response,
};
use sqlx::PgPool;
use tokio::{sync::broadcast::error::RecvError, time::MissedTickBehavior};
use uuid::Uuid;

use crate::{
    auth::{extractor::AuthUser, permissions::CampaignContext},
    error::AppError,
    models::{campaign::Campaign, member::Member, session::Session},
    realtime::{Hub, HubError, ServerEvent, Subscription},
    security::SecurityConfig,
};

/// Clients do not send anything yet: anything bigger than this closes the socket.
const MAX_INCOMING_BYTES: usize = 4 * 1024;

/// Browsers always send `Origin` on a WebSocket handshake, and the CSRF middleware
/// only looks at POST/PUT/PATCH/DELETE, so this check lives here. Clients that
/// are not browsers (the mobile app) send no `Origin` and are accepted: they
/// still need the session cookie.
fn origin_allowed(headers: &HeaderMap, security: &SecurityConfig) -> bool {
    match headers.get(header::ORIGIN) {
        None => true,
        Some(value) => value
            .to_str()
            .map(|origin| security.allowed_origins.iter().any(|a| a == origin))
            .unwrap_or(false),
    }
}

pub async fn connect(
    ws: WebSocketUpgrade,
    State(pool): State<PgPool>,
    auth: AuthUser,
    Extension(ctx): Extension<CampaignContext>,
    Extension(hub): Extension<Hub>,
    Extension(security): Extension<SecurityConfig>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    if !origin_allowed(&headers, &security) {
        return Err(AppError::Forbidden("Origin not allowed".to_string()));
    }
    let subscription = hub
        .join(ctx.campaign.id, auth.user.id, &auth.user.username, ctx.role)
        .map_err(|HubError::RoomFull| {
            AppError::Conflict("Too many connections for this campaign".to_string())
        })?;
    let session = LiveSession {
        pool,
        token_hash: auth.token_hash,
        user_id: auth.user.id,
        campaign_id: ctx.campaign.id,
    };

    Ok(ws
        .max_message_size(MAX_INCOMING_BYTES)
        .on_upgrade(move |socket| run_socket(socket, hub, subscription, session)))
}

struct LiveSession {
    pool: PgPool,
    token_hash: String,
    user_id: Uuid,
    campaign_id: Uuid,
}

impl LiveSession {
    /// A socket outlives the HTTP request that opened it: logout, an expired
    /// session or a removed member must also end the connection.
    async fn still_allowed(&self) -> bool {
        let user = match Session::find_user_by_token_hash(&self.pool, &self.token_hash).await {
            Ok(user) => user,
            Err(err) => {
                tracing::warn!("websocket session check failed: {err}");
                return true;
            }
        };
        if user.is_none_or(|u| u.id != self.user_id) {
            return false;
        }
        match Campaign::find_by_id(&self.pool, self.campaign_id).await {
            Ok(Some(campaign)) => {
                campaign.gm_id == self.user_id
                    || Member::is_member(&self.pool, self.campaign_id, self.user_id)
                        .await
                        .unwrap_or(true)
            }
            Ok(None) => false,
            Err(err) => {
                tracing::warn!("websocket campaign check failed: {err}");
                true
            }
        }
    }
}

async fn send_event(socket: &mut WebSocket, event: &ServerEvent) -> Result<(), axum::Error> {
    let json = serde_json::to_string(event).map_err(axum::Error::new)?;

    socket.send(Message::Text(json.into())).await
}

async fn run_socket(
    mut socket: WebSocket,
    hub: Hub,
    mut subscription: Subscription,
    session: LiveSession,
) {
    if let Some(welcome) = subscription.take_welcome()
        && send_event(&mut socket, &welcome).await.is_err()
    {
        return;
    }
    let mut ticker = tokio::time::interval(hub.heartbeat());
    let mut awaiting_pong = false;

    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    ticker.tick().await;
    loop {
        tokio::select! {
            incoming = socket.recv() => match incoming {
                Some(Ok(Message::Pong(_))) => awaiting_pong = false,
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                // Pings are answered by axum; other client frames are ignored for now.
                Some(Ok(_)) => {}
            },
            event = subscription.recv() => match event {
                Ok(event) => {
                    if send_event(&mut socket, &event).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Lagged(skipped)) => {
                    tracing::warn!(skipped, "websocket client lagged, asking for a resync");
                    if send_event(&mut socket, &ServerEvent::Resync).await.is_err() {
                        break;
                    }
                }
                Err(RecvError::Closed) => break,
            },
            _ = ticker.tick() => {
                if awaiting_pong {
                    break;
                }
                if !session.still_allowed().await {
                    let frame = CloseFrame {
                        code: close_code::POLICY,
                        reason: "Session ended".into(),
                    };
                    let _ = socket.send(Message::Close(Some(frame))).await;
                    break;
                }
                if socket.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
                awaiting_pong = true;
            }
        }
    }
}
