/*
 ** EPITECH PROJECT, 2026
 ** message.rs
 ** File description:
 ** messages sent from the server to the connected clients
 */

use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::auth::permissions::Role;

pub fn role_name(role: Role) -> &'static str {
    match role {
        Role::Gm => "gm",
        Role::Player => "player",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PresenceUser {
    pub user_id: Uuid,
    pub username: String,
    pub role: String,
}

/// Every frame sent by the server is one of these, as JSON with a `type` field.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    /// First frame of a connection, sent to the new client only.
    Welcome {
        campaign_id: Uuid,
        role: String,
        users: Vec<PresenceUser>,
    },
    /// Somebody joined or left the campaign room.
    Presence { users: Vec<PresenceUser> },
    /// Generic carrier for the game updates added by the next tickets.
    Event { kind: String, data: Value },
    /// The client was too slow and missed events: it must reload its state over HTTP.
    Resync,
}
