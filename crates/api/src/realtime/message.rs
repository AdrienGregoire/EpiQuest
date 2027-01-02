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

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    Welcome {
        campaign_id: Uuid,
        role: String,
        users: Vec<PresenceUser>,
    },
    Presence {
        users: Vec<PresenceUser>,
    },
    Event {
        kind: String,
        data: Value,
    },
    Resync,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Audience {
    Everyone,
    Gm,
    Players,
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
