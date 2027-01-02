/*
 ** EPITECH PROJECT, 2026
 ** projection.rs
 ** File description:
 ** what the players are allowed to see of a map (server-side filtering)
 */

use std::collections::HashSet;

use shared::{MapCellEntry, MapEdgeEntry, MapEdgeOrientation, MapResponse, PlayerPawn};
use uuid::Uuid;

use crate::{background, fog::Fog, grid::Point, models::pawn::Pawn};

fn revealed(fog: &Fog, x: i32, y: i32) -> bool {
    fog.is_revealed(Point { x, y })
}

#[must_use]
pub fn visible_cells(cells: &[MapCellEntry], fog: &Fog) -> Vec<MapCellEntry> {
    cells
        .iter()
        .filter(|c| revealed(fog, c.x, c.y))
        .copied()
        .collect()
}

#[must_use]
pub fn visible_walls(walls: &[MapEdgeEntry], fog: &Fog) -> Vec<MapEdgeEntry> {
    walls
        .iter()
        .filter(|w| {
            let (ox, oy) = match w.orientation {
                MapEdgeOrientation::Horizontal => (w.x, w.y - 1),
                MapEdgeOrientation::Vertical => (w.x - 1, w.y),
            };

            revealed(fog, w.x, w.y) || revealed(fog, ox, oy)
        })
        .copied()
        .collect()
}

#[must_use]
pub fn project_map(mut map: MapResponse, fog: &Fog) -> MapResponse {
    map.background_url = background::player_url(
        map.background_url.as_deref(),
        Some(&background::fog_version(fog)),
    );
    map.cells = visible_cells(&map.cells, fog);
    map.walls = visible_walls(&map.walls, fog);
    map
}

fn is_under_fog(pawn: &Pawn, fog: &Fog) -> bool {
    let size = i32::from(pawn.size);

    !(0..size).any(|dy| (0..size).any(|dx| revealed(fog, pawn.x + dx, pawn.y + dy)))
}

#[must_use]
pub fn visible_pawns(
    pawns: Vec<Pawn>,
    fog: &Fog,
    hidden_layers: &HashSet<Uuid>,
) -> Vec<PlayerPawn> {
    pawns
        .into_iter()
        .filter(|p| p.visible_to_players)
        .filter(|p| p.layer_id.is_none_or(|id| !hidden_layers.contains(&id)))
        .filter(|p| !is_under_fog(p, fog))
        .map(|p| PlayerPawn {
            id: p.id,
            name: p.name,
            x: p.x,
            y: p.y,
            size: p.size,
        })
        .collect()
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;
    use shared::{DoorState, MapCell, MapEdge};

    fn pawn(name: &str, x: i32, y: i32, size: i16) -> Pawn {
        Pawn {
            id: Uuid::new_v4(),
            map_id: Uuid::nil(),
            layer_id: None,
            name: name.to_string(),
            x,
            y,
            size,
            visible_to_players: true,
        }
    }

    fn fog_with(cells: &[(i32, i32)]) -> Fog {
        let mut fog = Fog::new(10, 10).unwrap();

        for &(x, y) in cells {
            fog.reveal_cell(Point { x, y }).unwrap();
        }
        fog
    }

    fn names(pawns: &[PlayerPawn]) -> Vec<&str> {
        pawns.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn test_a_pawn_under_the_fog_is_never_sent() {
        let fog = fog_with(&[(1, 1)]);
        let pawns = vec![pawn("seen", 1, 1, 1), pawn("hidden", 5, 5, 1)];

        assert_eq!(
            names(&visible_pawns(pawns, &fog, &HashSet::new())),
            ["seen"]
        );
    }

    #[test]
    fn test_a_large_pawn_is_sent_if_one_cell_is_revealed() {
        let fog = fog_with(&[(3, 3)]);
        let pawns = vec![pawn("ogre", 2, 2, 2), pawn("far", 6, 6, 2)];

        assert_eq!(
            names(&visible_pawns(pawns, &fog, &HashSet::new())),
            ["ogre"]
        );
    }

    #[test]
    fn test_a_pawn_hidden_by_the_game_master_is_never_sent() {
        let fog = fog_with(&[(1, 1)]);
        let mut secret = pawn("ambusher", 1, 1, 1);

        secret.visible_to_players = false;
        assert!(visible_pawns(vec![secret], &fog, &HashSet::new()).is_empty());
    }

    #[test]
    fn test_a_pawn_on_a_hidden_layer_is_never_sent() {
        let fog = fog_with(&[(1, 1)]);
        let layer = Uuid::new_v4();
        let mut on_layer = pawn("trap", 1, 1, 1);

        on_layer.layer_id = Some(layer);
        let hidden = HashSet::from([layer]);

        assert!(visible_pawns(vec![on_layer.clone()], &fog, &hidden).is_empty());
        assert_eq!(
            visible_pawns(vec![on_layer], &fog, &HashSet::new()).len(),
            1
        );
    }

    #[test]
    fn test_cells_are_only_sent_when_revealed() {
        let fog = fog_with(&[(2, 2)]);
        let cell = MapCell {
            blocks_sight: true,
            ..MapCell::default()
        };
        let cells = [
            MapCellEntry { x: 2, y: 2, cell },
            MapCellEntry { x: 7, y: 7, cell },
        ];
        let kept = visible_cells(&cells, &fog);

        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0].x, kept[0].y), (2, 2));
    }

    #[test]
    fn test_an_edge_is_sent_if_either_side_is_revealed() {
        let fog = fog_with(&[(4, 4)]);
        let door = MapEdge::Door {
            state: DoorState::Closed,
        };
        let edge = |x, y, orientation| MapEdgeEntry {
            x,
            y,
            orientation,
            edge: door,
        };
        let walls = [
            edge(4, 4, MapEdgeOrientation::Horizontal),
            edge(4, 5, MapEdgeOrientation::Horizontal),
            edge(4, 4, MapEdgeOrientation::Vertical),
            edge(5, 4, MapEdgeOrientation::Vertical),
            edge(8, 8, MapEdgeOrientation::Horizontal),
        ];

        assert_eq!(visible_walls(&walls, &fog).len(), 4);
    }
}
