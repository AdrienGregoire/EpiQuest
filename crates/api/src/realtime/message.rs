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

/// Who receives an event. The server decides it, never the client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    /// The game master only.
    Gm,
    /// Every player, not the game master.
    Players,
    /// One user, on every tab they have open.
    User(Uuid),
}

impl Audience {
    pub fn includes(self, user_id: Uuid, role: Role) -> bool {
        match self {
            Self::Everyone => true,
            Self::Gm => role == Role::Gm,
            Self::Players => role == Role::Player,
            Self::User(target) => target == user_id,
        }
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audiences() {
        let (me, other) = (Uuid::new_v4(), Uuid::new_v4());

        assert!(Audience::Everyone.includes(me, Role::Player));
        assert!(Audience::Gm.includes(me, Role::Gm));
        assert!(!Audience::Gm.includes(me, Role::Player));
        assert!(Audience::Players.includes(me, Role::Player));
        assert!(!Audience::Players.includes(me, Role::Gm));
        assert!(Audience::User(me).includes(me, Role::Gm));
        assert!(!Audience::User(other).includes(me, Role::Player));
    }
}
