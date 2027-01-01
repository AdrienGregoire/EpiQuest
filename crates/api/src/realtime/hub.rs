/*
 ** EPITECH PROJECT, 2026
 ** hub.rs
 ** File description:
 ** in-memory rooms: who is connected to which campaign, and broadcast
 */

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use tokio::sync::broadcast::{self, error::RecvError};
use uuid::Uuid;

use crate::{
    auth::permissions::Role,
    realtime::message::{Audience, PresenceUser, ServerEvent, role_name},
};

/// Events buffered per room before a slow client starts missing some.
const ROOM_BUFFER: usize = 64;
pub const MAX_CONNECTIONS_PER_ROOM: usize = 100;
pub const DEFAULT_HEARTBEAT: Duration = Duration::from_secs(30);

#[derive(Debug, PartialEq, Eq)]
pub enum HubError {
    RoomFull,
}

struct Connection {
    user: PresenceUser,
}

/// What travels in a room: the event and who may receive it. Each connection
/// drops what is not meant for it before anything reaches its socket.
#[derive(Clone)]
struct Routed {
    audience: Audience,
    event: ServerEvent,
}

struct Room {
    sender: broadcast::Sender<Routed>,
    connections: HashMap<Uuid, Connection>,
}

impl Room {
    /// Connected users, one entry per user even with several tabs open.
    fn users(&self) -> Vec<PresenceUser> {
        let mut users: Vec<PresenceUser> = Vec::new();

        for connection in self.connections.values() {
            if !users.iter().any(|u| u.user_id == connection.user.user_id) {
                users.push(connection.user.clone());
            }
        }
        users.sort_by(|a, b| a.username.cmp(&b.username).then(a.user_id.cmp(&b.user_id)));
        users
    }

    fn has_user(&self, user_id: Uuid) -> bool {
        self.connections.values().any(|c| c.user.user_id == user_id)
    }
}

#[derive(Clone)]
pub struct Hub {
    rooms: Arc<Mutex<HashMap<Uuid, Room>>>,
    heartbeat: Duration,
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}

impl Hub {
    pub fn new() -> Self {
        Self::with_heartbeat(DEFAULT_HEARTBEAT)
    }

    pub fn with_heartbeat(heartbeat: Duration) -> Self {
        Self {
            rooms: Arc::new(Mutex::new(HashMap::new())),
            heartbeat,
        }
    }

    pub fn heartbeat(&self) -> Duration {
        self.heartbeat
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<Uuid, Room>> {
        self.rooms.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Registers a connection in the campaign room. Dropping the returned
    /// `Subscription` removes it again.
    pub fn join(
        &self,
        campaign_id: Uuid,
        user_id: Uuid,
        username: &str,
        role: Role,
    ) -> Result<Subscription, HubError> {
        let mut rooms = self.lock();
        let room = rooms.entry(campaign_id).or_insert_with(|| Room {
            sender: broadcast::channel(ROOM_BUFFER).0,
            connections: HashMap::new(),
        });

        if room.connections.len() >= MAX_CONNECTIONS_PER_ROOM {
            return Err(HubError::RoomFull);
        }
        let is_new_user = !room.has_user(user_id);
        let connection_id = Uuid::new_v4();
        let user = PresenceUser {
            user_id,
            username: username.to_string(),
            role: role_name(role).to_string(),
        };

        room.connections
            .insert(connection_id, Connection { user: user.clone() });
        // Everything below happens under the lock, so the snapshot sent to the
        // new client and the events it will receive never overlap or leave a gap.
        let users = room.users();

        if is_new_user {
            // Sent before `subscribe`: the new client gets the list in its welcome frame.
            let _ = room.sender.send(Routed {
                audience: Audience::Everyone,
                event: ServerEvent::Presence {
                    users: users.clone(),
                },
            });
        }
        let receiver = room.sender.subscribe();
        let welcome = ServerEvent::Welcome {
            campaign_id,
            role: role_name(role).to_string(),
            users,
        };

        Ok(Subscription {
            hub: self.clone(),
            campaign_id,
            connection_id,
            receiver,
            user_id,
            role,
            welcome: Some(welcome),
        })
    }

    fn leave(&self, campaign_id: Uuid, connection_id: Uuid) {
        let mut rooms = self.lock();
        let Some(room) = rooms.get_mut(&campaign_id) else {
            return;
        };
        let Some(connection) = room.connections.remove(&connection_id) else {
            return;
        };

        if room.connections.is_empty() {
            rooms.remove(&campaign_id);
            return;
        }
        if !room.has_user(connection.user.user_id) {
            let _ = room.sender.send(Routed {
                audience: Audience::Everyone,
                event: ServerEvent::Presence {
                    users: room.users(),
                },
            });
        }
    }

    /// Sends an event to everybody in the campaign room. Returns how many
    /// connections are in the room when it is sent (0 when nobody is connected).
    pub fn broadcast(&self, campaign_id: Uuid, event: ServerEvent) -> usize {
        self.publish(campaign_id, Audience::Everyone, event)
    }

    /// Sends an event to the part of the room it is meant for. The filter runs
    /// on the server side of each connection: a client never sees what is not
    /// addressed to it, not even to ignore it.
    pub fn publish(&self, campaign_id: Uuid, audience: Audience, event: ServerEvent) -> usize {
        let rooms = self.lock();

        rooms
            .get(&campaign_id)
            .map(|room| room.sender.send(Routed { audience, event }).unwrap_or(0))
            .unwrap_or(0)
    }

    pub fn connection_count(&self, campaign_id: Uuid) -> usize {
        self.lock()
            .get(&campaign_id)
            .map(|room| room.connections.len())
            .unwrap_or(0)
    }

    pub fn room_count(&self) -> usize {
        self.lock().len()
    }
}

pub struct Subscription {
    hub: Hub,
    campaign_id: Uuid,
    connection_id: Uuid,
    receiver: broadcast::Receiver<Routed>,
    user_id: Uuid,
    role: Role,
    welcome: Option<ServerEvent>,
}

impl Subscription {
    /// The first frame to send to this client. Returns `None` after the first call.
    pub fn take_welcome(&mut self) -> Option<ServerEvent> {
        self.welcome.take()
    }

    /// The next event addressed to this connection.
    pub async fn recv(&mut self) -> Result<ServerEvent, RecvError> {
        loop {
            let routed = self.receiver.recv().await?;

            if routed.audience.includes(self.user_id, self.role) {
                return Ok(routed.event);
            }
        }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.hub.leave(self.campaign_id, self.connection_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(kind: &str) -> ServerEvent {
        ServerEvent::Event {
            kind: kind.to_string(),
            data: json!({}),
        }
    }

    fn join(hub: &Hub, campaign: Uuid, name: &str) -> (Uuid, Subscription) {
        let user_id = Uuid::new_v4();
        let sub = hub.join(campaign, user_id, name, Role::Player).unwrap();

        (user_id, sub)
    }

    #[tokio::test]
    async fn welcome_lists_the_connected_users() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, _alice) = join(&hub, campaign, "alice");
        let (_, mut bob) = join(&hub, campaign, "bob");

        let Some(ServerEvent::Welcome { users, role, .. }) = bob.take_welcome() else {
            panic!("expected a welcome frame");
        };
        let names: Vec<_> = users.iter().map(|u| u.username.as_str()).collect();

        assert_eq!(names, ["alice", "bob"]);
        assert_eq!(role, "player");
        assert!(bob.take_welcome().is_none());
    }

    #[tokio::test]
    async fn broadcast_reaches_everybody_in_the_room_only() {
        let hub = Hub::new();
        let (room_a, room_b) = (Uuid::new_v4(), Uuid::new_v4());
        let (_, mut a1) = join(&hub, room_a, "a1");
        let (_, mut a2) = join(&hub, room_a, "a2");
        let (_, mut b1) = join(&hub, room_b, "b1");

        assert_eq!(hub.broadcast(room_a, event("move")), 2);
        // a1 first receives the presence caused by a2, then the event.
        assert!(matches!(a1.recv().await, Ok(ServerEvent::Presence { .. })));
        assert_eq!(a1.recv().await.unwrap(), event("move"));
        assert_eq!(a2.recv().await.unwrap(), event("move"));
        assert!(b1.receiver.try_recv().is_err());
    }

    #[tokio::test]
    async fn presence_is_sent_when_a_user_arrives_and_leaves() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, mut alice) = join(&hub, campaign, "alice");
        let (_, bob) = join(&hub, campaign, "bob");

        let Ok(ServerEvent::Presence { users }) = alice.recv().await else {
            panic!("expected presence");
        };
        assert_eq!(users.len(), 2);
        drop(bob);
        let Ok(ServerEvent::Presence { users }) = alice.recv().await else {
            panic!("expected presence");
        };
        assert_eq!(users.len(), 1);
    }

    #[tokio::test]
    async fn second_tab_of_the_same_user_is_not_a_new_presence() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, mut alice) = join(&hub, campaign, "alice");
        let user_id = Uuid::new_v4();
        let tab1 = hub.join(campaign, user_id, "bob", Role::Player).unwrap();
        let tab2 = hub.join(campaign, user_id, "bob", Role::Player).unwrap();

        assert!(matches!(
            alice.recv().await,
            Ok(ServerEvent::Presence { .. })
        ));
        assert!(alice.receiver.try_recv().is_err());
        assert_eq!(hub.connection_count(campaign), 3);
        drop(tab1);
        assert!(alice.receiver.try_recv().is_err());
        drop(tab2);
        assert!(matches!(
            alice.recv().await,
            Ok(ServerEvent::Presence { .. })
        ));
    }

    #[test]
    fn empty_rooms_are_removed() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, sub) = join(&hub, campaign, "alice");

        assert_eq!(hub.room_count(), 1);
        drop(sub);
        assert_eq!(hub.room_count(), 0);
        assert_eq!(hub.broadcast(campaign, event("x")), 0);
    }

    #[test]
    fn a_room_refuses_too_many_connections() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let _kept: Vec<_> = (0..MAX_CONNECTIONS_PER_ROOM)
            .map(|i| join(&hub, campaign, &format!("u{i}")).1)
            .collect();

        let refused = hub.join(campaign, Uuid::new_v4(), "late", Role::Player);

        assert_eq!(refused.err(), Some(HubError::RoomFull));
    }

    #[tokio::test]
    async fn a_slow_client_is_told_it_lagged() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, mut slow) = join(&hub, campaign, "slow");

        for i in 0..(ROOM_BUFFER + 10) {
            hub.broadcast(campaign, event(&i.to_string()));
        }

        assert!(matches!(slow.recv().await, Err(RecvError::Lagged(_))));
    }

    fn join_as(hub: &Hub, campaign: Uuid, name: &str, role: Role) -> (Uuid, Subscription) {
        let user_id = Uuid::new_v4();
        let sub = hub.join(campaign, user_id, name, role).unwrap();

        (user_id, sub)
    }

    #[tokio::test]
    async fn an_event_only_reaches_its_audience() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, mut gm) = join_as(&hub, campaign, "gm", Role::Gm);
        let (alice_id, mut alice) = join_as(&hub, campaign, "alice", Role::Player);
        let (_, mut bob) = join_as(&hub, campaign, "bob", Role::Player);

        hub.publish(campaign, Audience::Gm, event("for-gm"));
        hub.publish(campaign, Audience::Players, event("for-players"));
        hub.publish(campaign, Audience::User(alice_id), event("for-alice"));
        hub.broadcast(campaign, event("for-all"));

        let seen = |sub: &mut Subscription| {
            let mut kinds = Vec::new();

            while let Ok(routed) = sub.receiver.try_recv() {
                if routed.audience.includes(sub.user_id, sub.role)
                    && let ServerEvent::Event { kind, .. } = routed.event
                {
                    kinds.push(kind);
                }
            }
            kinds
        };

        assert_eq!(seen(&mut gm), ["for-gm", "for-all"]);
        assert_eq!(seen(&mut alice), ["for-players", "for-alice", "for-all"]);
        assert_eq!(seen(&mut bob), ["for-players", "for-all"]);
    }

    #[tokio::test]
    async fn recv_skips_what_is_not_addressed_to_the_connection() {
        let hub = Hub::new();
        let campaign = Uuid::new_v4();
        let (_, mut player) = join_as(&hub, campaign, "p", Role::Player);

        hub.publish(campaign, Audience::Gm, event("secret"));
        hub.broadcast(campaign, event("public"));

        assert_eq!(player.recv().await.unwrap(), event("public"));
    }
}
