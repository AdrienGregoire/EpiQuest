/*
 ** EPITECH PROJECT, 2026
 ** live.rs
 ** File description:
 ** live state sync: what each kind of client is told when the game changes
 */

use std::collections::HashSet;

use serde::Serialize;
use serde_json::json;
use shared::{FogResponse, PawnResponse, PlayerMapView, RollVisibility};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::Role,
    error::AppError,
    models::{fog::FogLayer, layer::Layer, map::Map, pawn::Pawn, roll::Roll},
    projection,
    realtime::{Audience, Hub, ServerEvent},
    routes::rolls::to_response,
};

/// Every event of this module is a `ServerEvent::Event` with one of these `kind`s.
pub mod kind {
    /// Players: the whole player view of a map, after a change that touches
    /// what they may see (fog, walls, doors, layers). Game master: see `MAP_CHANGED`.
    pub const MAP_VIEW: &str = "map_view";
    /// Game master: `{ map_id }`, the map or one of its layers changed.
    pub const MAP_CHANGED: &str = "map_changed";
    /// Game master: the fog, as `FogResponse`.
    pub const FOG_CHANGED: &str = "fog_changed";
    /// `{ map_id, pawn }`: created or moved. Players receive a `PlayerPawn`,
    /// the game master a `PawnResponse`.
    pub const PAWN_UPSERTED: &str = "pawn_upserted";
    /// `{ map_id, pawn_id }`: deleted, or no longer visible to the player.
    pub const PAWN_REMOVED: &str = "pawn_removed";
    /// A `RollResponse`, as its recipient is allowed to read it.
    pub const ROLL: &str = "roll";
}

fn event(kind: &str, data: impl Serialize) -> ServerEvent {
    ServerEvent::Event {
        kind: kind.to_string(),
        // Our own types always serialize; `null` would only reach clients after a bug.
        data: serde_json::to_value(data).unwrap_or(serde_json::Value::Null),
    }
}

fn nobody_listens(hub: &Hub, campaign_id: Uuid) -> bool {
    hub.connection_count(campaign_id) == 0
}

async fn hidden_layers(pool: &PgPool, map: &Map) -> Result<HashSet<Uuid>, AppError> {
    Ok(Layer::list(pool, map.id)
        .await?
        .into_iter()
        .filter(|layer| !layer.visible)
        .map(|layer| layer.id)
        .collect())
}

/// What a player may see of a map right now. Shared by the HTTP route and the live events.
pub async fn player_view(pool: &PgPool, map: Map) -> Result<PlayerMapView, AppError> {
    let fog = FogLayer::load(pool, &map).await?;
    let hidden = hidden_layers(pool, &map).await?;
    let pawns = Pawn::list(pool, map.id).await?;
    let fog_response = FogResponse {
        map_id: map.id,
        width: fog.width(),
        height: fog.height(),
        revealed: fog.runs(),
    };

    Ok(PlayerMapView {
        pawns: projection::visible_pawns(pawns, &fog, &hidden),
        map: projection::project_map(shared::MapResponse::from(map), &fog),
        fog: fog_response,
    })
}

/// The map, a wall, a door or a layer changed.
pub async fn map_changed(pool: &PgPool, hub: &Hub, map: &Map) -> Result<(), AppError> {
    if nobody_listens(hub, map.campaign_id) {
        return Ok(());
    }
    let view = player_view(pool, map.clone()).await?;

    hub.publish(
        map.campaign_id,
        Audience::Gm,
        event(kind::MAP_CHANGED, json!({ "map_id": map.id })),
    );
    hub.publish(
        map.campaign_id,
        Audience::Players,
        event(kind::MAP_VIEW, view),
    );
    Ok(())
}

/// The fog changed: players get their new view (terrain and pawns included),
/// the game master the new fog.
pub async fn fog_changed(pool: &PgPool, hub: &Hub, map: &Map) -> Result<(), AppError> {
    if nobody_listens(hub, map.campaign_id) {
        return Ok(());
    }
    let view = player_view(pool, map.clone()).await?;

    hub.publish(
        map.campaign_id,
        Audience::Gm,
        event(kind::FOG_CHANGED, view.fog.clone()),
    );
    hub.publish(
        map.campaign_id,
        Audience::Players,
        event(kind::MAP_VIEW, view),
    );
    Ok(())
}

/// A pawn was created (`before` is `None`), moved or edited, or deleted (`after` is `None`).
pub async fn pawn_changed(
    pool: &PgPool,
    hub: &Hub,
    map: &Map,
    before: Option<&Pawn>,
    after: Option<&Pawn>,
) -> Result<(), AppError> {
    let campaign = map.campaign_id;

    if nobody_listens(hub, campaign) {
        return Ok(());
    }
    let fog = FogLayer::load(pool, map).await?;
    let hidden = hidden_layers(pool, map).await?;
    let seen = |pawn: Option<&Pawn>| {
        pawn.and_then(|p| {
            projection::visible_pawns(vec![p.clone()], &fog, &hidden)
                .into_iter()
                .next()
        })
    };
    let (was_seen, now_seen) = (seen(before), seen(after));
    let id = after.or(before).map(|p| p.id);

    let Some(id) = id else { return Ok(()) };

    match after {
        Some(pawn) => hub.publish(
            campaign,
            Audience::Gm,
            event(
                kind::PAWN_UPSERTED,
                json!({ "map_id": map.id, "pawn": PawnResponse::from(pawn.clone()) }),
            ),
        ),
        None => hub.publish(
            campaign,
            Audience::Gm,
            event(
                kind::PAWN_REMOVED,
                json!({ "map_id": map.id, "pawn_id": id }),
            ),
        ),
    };
    if let Some(pawn) = now_seen {
        hub.publish(
            campaign,
            Audience::Players,
            event(
                kind::PAWN_UPSERTED,
                json!({ "map_id": map.id, "pawn": pawn }),
            ),
        );
    } else if was_seen.is_some() {
        // It was on the players' screens: tell them it is gone, without saying why.
        hub.publish(
            campaign,
            Audience::Players,
            event(
                kind::PAWN_REMOVED,
                json!({ "map_id": map.id, "pawn_id": id }),
            ),
        );
    }
    Ok(())
}

/// How one recipient reads a roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollView {
    /// The game master: always the full roll.
    Gm,
    /// The player who rolled.
    Roller,
    /// Any other player.
    Others,
}

/// Who is told about a roll, and what they may read in it.
///
/// - public: everybody reads it;
/// - private: the roller and the game master read it, the others are not told;
/// - hidden: only the game master reads it, the roller only learns it was made.
pub fn roll_deliveries(
    visibility: RollVisibility,
    roller: Uuid,
    roller_is_gm: bool,
) -> Vec<(Audience, RollView)> {
    let mut deliveries = Vec::new();

    match visibility {
        RollVisibility::Public => deliveries.push((Audience::Everyone, RollView::Others)),
        RollVisibility::Private | RollVisibility::Hidden => {
            deliveries.push((Audience::Gm, RollView::Gm));
            if !roller_is_gm {
                deliveries.push((Audience::User(roller), RollView::Roller));
            }
        }
    }
    deliveries
}

pub fn roll_created(hub: &Hub, roll: &Roll, roller_role: Role) -> Result<(), AppError> {
    if nobody_listens(hub, roll.campaign_id) {
        return Ok(());
    }
    let visibility = roll
        .visibility
        .parse::<RollVisibility>()
        .map_err(AppError::Internal)?;

    for (audience, view) in roll_deliveries(visibility, roll.user_id, roller_role == Role::Gm) {
        let (as_role, as_user) = match view {
            RollView::Gm => (Role::Gm, Uuid::nil()),
            RollView::Roller => (Role::Player, roll.user_id),
            RollView::Others => (Role::Player, Uuid::nil()),
        };

        hub.publish(
            roll.campaign_id,
            audience,
            event(kind::ROLL, to_response(roll.clone(), as_role, as_user)?),
        );
    }
    Ok(())
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_public_roll_goes_to_everybody() {
        let roller = Uuid::new_v4();

        assert_eq!(
            roll_deliveries(RollVisibility::Public, roller, false),
            [(Audience::Everyone, RollView::Others)]
        );
    }

    #[test]
    fn test_a_private_roll_goes_to_the_roller_and_the_gm_only() {
        let roller = Uuid::new_v4();

        assert_eq!(
            roll_deliveries(RollVisibility::Private, roller, false),
            [
                (Audience::Gm, RollView::Gm),
                (Audience::User(roller), RollView::Roller)
            ]
        );
    }

    #[test]
    fn test_a_hidden_roll_is_only_read_by_the_gm() {
        let roller = Uuid::new_v4();
        let deliveries = roll_deliveries(RollVisibility::Hidden, roller, false);

        assert_eq!(deliveries[0], (Audience::Gm, RollView::Gm));
        // The roller is told the roll was made, with nothing to read in it.
        assert_eq!(deliveries[1], (Audience::User(roller), RollView::Roller));
    }

    #[test]
    fn test_a_gm_roll_is_not_sent_twice_to_the_gm() {
        let gm = Uuid::new_v4();

        for visibility in [RollVisibility::Private, RollVisibility::Hidden] {
            assert_eq!(
                roll_deliveries(visibility, gm, true),
                [(Audience::Gm, RollView::Gm)]
            );
        }
    }
}
