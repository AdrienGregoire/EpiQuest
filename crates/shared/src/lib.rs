/*
 ** EPITECH PROJECT, 2026
 ** lib.rs
 ** File description:
 ** lib file
 */

use std::str::FromStr;

use chrono::DateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default = "default_remember")]
    pub remember: bool,
}

fn default_remember() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub created_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCampaignRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCampaignRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignResponse {
    pub id: Uuid,
    pub gm_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<chrono::Utc>,
    pub updated_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinCampaignRequest {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviteResponse {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub code: String,
    pub created_at: DateTime<chrono::Utc>,
    pub expires_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberResponse {
    pub user_id: Uuid,
    pub username: String,
    pub role: String,
    pub joined_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RollVisibility {
    #[default]
    Public,
    Private,
    Hidden,
}

impl RollVisibility {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            RollVisibility::Public => "public",
            RollVisibility::Private => "private",
            RollVisibility::Hidden => "hidden",
        }
    }
}

impl FromStr for RollVisibility {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "public" => Ok(RollVisibility::Public),
            "private" => Ok(RollVisibility::Private),
            "hidden" => Ok(RollVisibility::Hidden),
            other => Err(format!("Unknown roll visibility: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollRequest {
    pub notation: String,
    #[serde(default)]
    pub visibility: RollVisibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollResponse {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub visibility: RollVisibility,
    pub notation: Option<String>,
    pub result: Option<serde_json::Value>,
    pub total: Option<i64>,
    pub created_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RollHistoryQuery {
    pub limit: Option<i64>,
    pub before: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MapCell {
    #[serde(default)]
    pub terrain: u16,
    #[serde(default)]
    pub blocks_movement: bool,
    #[serde(default)]
    pub blocks_sight: bool,
}

impl MapCell {
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == MapCell::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapCellEntry {
    pub x: i32,
    pub y: i32,
    #[serde(flatten)]
    pub cell: MapCell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapEdgeOrientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoorState {
    Open,
    #[default]
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum MapEdge {
    Wall,
    Door {
        #[serde(default)]
        state: DoorState,
    },
}

impl MapEdge {
    #[must_use]
    pub fn blocks_movement(self) -> bool {
        !matches!(
            self,
            MapEdge::Door {
                state: DoorState::Open
            }
        )
    }

    #[must_use]
    pub fn blocks_sight(self) -> bool {
        self.blocks_movement()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapEdgeEntry {
    pub x: i32,
    pub y: i32,
    pub orientation: MapEdgeOrientation,
    #[serde(flatten)]
    pub edge: MapEdge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMapRequest {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub grid_size: Option<i32>,
    pub background_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateMapRequest {
    pub name: Option<String>,
    pub background_url: Option<String>,
    pub cells: Option<Vec<MapCellEntry>>,
    pub walls: Option<Vec<MapEdgeEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapSummary {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub grid_size: i32,
    pub background_url: Option<String>,
    pub created_at: DateTime<chrono::Utc>,
    pub updated_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapResponse {
    pub id: Uuid,
    pub campaign_id: Uuid,
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub grid_size: i32,
    pub background_url: Option<String>,
    pub cells: Vec<MapCellEntry>,
    pub walls: Vec<MapEdgeEntry>,
    pub created_at: DateTime<chrono::Utc>,
    pub updated_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FogRun {
    pub y: i32,
    pub x1: i32,
    pub x2: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FogResponse {
    pub map_id: Uuid,
    pub width: i32,
    pub height: i32,
    pub revealed: Vec<FogRun>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FogCell {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FogRect {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FogChangeRequest {
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub cells: Vec<FogCell>,
    #[serde(default)]
    pub rects: Vec<FogRect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FogViewpoint {
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub max_distance: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RevealFromSightRequest {
    pub viewpoints: Vec<FogViewpoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagonalRule {
    #[default]
    Simple,
    Alternate,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MeasureRequest {
    pub from: GridPoint,
    pub to: GridPoint,
    #[serde(default)]
    pub diagonals: DiagonalRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MeasureResponse {
    pub squares: u32,
    pub feet: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "lowercase")]
pub enum TemplateShape {
    Sphere { radius_ft: u32 },
    Cone { length_ft: u32 },
    Line { length_ft: u32, width_ft: u32 },
    Cube { size_ft: u32 },
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TemplateRequest {
    #[serde(flatten)]
    pub shape: TemplateShape,
    pub origin: GridPoint,
    #[serde(default)]
    pub target: Option<GridPoint>,
    #[serde(default = "default_true")]
    pub respect_walls: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateResponse {
    pub count: usize,
    pub runs: Vec<FogRun>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityRequest {
    pub notation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityPoint {
    pub value: i64,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbabilityResponse {
    pub notation: String,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub mean: f64,
    pub distribution: Vec<ProbabilityPoint>,
}

// Map editor: layers and pawns
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerResponse {
    pub id: Uuid,
    pub map_id: Uuid,
    pub name: String,
    pub z_index: i32,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateLayerRequest {
    pub name: String,
    pub z_index: Option<i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateLayerRequest {
    pub name: Option<String>,
    pub z_index: Option<i32>,
    pub visible: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PawnResponse {
    pub id: Uuid,
    pub map_id: Uuid,
    pub layer_id: Option<Uuid>,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub size: i16,
    pub visible_to_players: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePawnRequest {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub size: Option<i16>,
    pub layer_id: Option<Uuid>,
    pub visible_to_players: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdatePawnRequest {
    pub name: Option<String>,
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub size: Option<i16>,
    pub layer_id: Option<Uuid>,
    pub visible_to_players: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterSummary {
    pub id: Uuid,
    pub name: String,
    pub class_name: String,
    pub species_name: String,
    pub level: i16,
    pub max_hp: i32,
    pub armor_class: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerPawn {
    pub id: Uuid,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub size: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerMapView {
    pub map: MapResponse,
    pub fog: FogResponse,
    pub pawns: Vec<PlayerPawn>,
}

/// Filters of the bestiary search; every field is optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MonsterQuery {
    /// Part of the monster name, case ignored.
    pub q: Option<String>,
    pub monster_type: Option<String>,
    pub size: Option<String>,
    pub cr_min: Option<f64>,
    pub cr_max: Option<f64>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterSummary {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub challenge_rating: f64,
    pub size: String,
    pub monster_type: String,
    pub armor_class: i32,
    pub hit_points: i32,
    pub experience_points: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterPage {
    pub monsters: Vec<MonsterSummary>,
    pub total: i64,
}

/// Full stat block of a monster: the summary plus the imported SRD data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterDetail {
    #[serde(flatten)]
    pub summary: MonsterSummary,
    pub hit_dice: String,
    pub source_document: Option<String>,
    pub data: serde_json::Value,
}

/// Values the bestiary filters can take, for the search form.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonsterFilters {
    pub monster_types: Vec<String>,
    pub sizes: Vec<String>,
    pub challenge_ratings: Vec<f64>,
}

/// What a private game master record describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteKind {
    Note,
    Npc,
    Place,
    Quest,
}

impl NoteKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            NoteKind::Note => "note",
            NoteKind::Npc => "npc",
            NoteKind::Place => "place",
            NoteKind::Quest => "quest",
        }
    }
}

impl FromStr for NoteKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "note" => Ok(NoteKind::Note),
            "npc" => Ok(NoteKind::Npc),
            "place" => Ok(NoteKind::Place),
            "quest" => Ok(NoteKind::Quest),
            other => Err(format!("unknown note kind {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNoteRequest {
    pub kind: NoteKind,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Fields of the kind, such as a quest's `status`.
    #[serde(default)]
    pub data: Option<serde_json::Value>,
    /// Records of the campaign this one points to.
    #[serde(default)]
    pub links: Vec<Uuid>,
}

/// Every field is optional; `tags`, `data` and `links` replace the previous values.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UpdateNoteRequest {
    pub title: Option<String>,
    pub body: Option<String>,
    pub tags: Option<Vec<String>>,
    pub data: Option<serde_json::Value>,
    pub links: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NoteQuery {
    pub kind: Option<NoteKind>,
    /// Part of the title or the body, case ignored.
    pub q: Option<String>,
    pub tag: Option<String>,
    /// Quest status; only quests match it.
    pub status: Option<String>,
}

/// A record as it appears in lists and links.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteRef {
    pub id: Uuid,
    pub kind: NoteKind,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteSummary {
    pub id: Uuid,
    pub kind: NoteKind,
    pub title: String,
    pub tags: Vec<String>,
    pub data: serde_json::Value,
    pub updated_at: DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteResponse {
    pub id: Uuid,
    pub kind: NoteKind,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    pub data: serde_json::Value,
    pub links: Vec<NoteRef>,
    /// Records pointing to this one.
    pub linked_from: Vec<NoteRef>,
    pub created_at: DateTime<chrono::Utc>,
    pub updated_at: DateTime<chrono::Utc>,
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_note_kind_round_trips() {
        for kind in [
            NoteKind::Note,
            NoteKind::Npc,
            NoteKind::Place,
            NoteKind::Quest,
        ] {
            assert_eq!(kind.as_str().parse::<NoteKind>(), Ok(kind));
            assert_eq!(
                serde_json::to_string(&kind).unwrap(),
                format!("\"{}\"", kind.as_str())
            );
        }
        assert!("monster".parse::<NoteKind>().is_err());
    }

    #[test]
    fn test_visibility_defaults_to_public() {
        assert_eq!(RollVisibility::default(), RollVisibility::Public);
    }

    #[test]
    fn test_visibility_is_written_in_lowercase() {
        let json = serde_json::to_string(&RollVisibility::Hidden).unwrap();

        assert_eq!(json, "\"hidden\"");
        let parsed: RollVisibility = serde_json::from_str("\"private\"").unwrap();
        assert_eq!(parsed, RollVisibility::Private);
    }

    #[test]
    fn test_visibility_rejects_unknown_values() {
        assert!(serde_json::from_str::<RollVisibility>("\"secret\"").is_err());
        assert!("secret".parse::<RollVisibility>().is_err());
    }

    #[test]
    fn test_visibility_round_trips_through_the_database_value() {
        for visibility in [
            RollVisibility::Public,
            RollVisibility::Private,
            RollVisibility::Hidden,
        ] {
            assert_eq!(
                visibility.as_str().parse::<RollVisibility>(),
                Ok(visibility)
            );
        }
    }

    #[test]
    fn test_request_without_visibility_is_public() {
        let request: RollRequest = serde_json::from_str(r#"{"notation":"1d20"}"#).unwrap();

        assert_eq!(request.visibility, RollVisibility::Public);
    }

    #[test]
    fn test_map_cell_defaults_to_empty_floor() {
        assert!(MapCell::default().is_default());
        assert!(
            !MapCell {
                blocks_sight: true,
                ..MapCell::default()
            }
            .is_default()
        );
    }

    #[test]
    fn test_map_cell_entry_is_flat_in_json() {
        let json = r#"{"x":2,"y":3,"terrain":4,"blocks_movement":true}"#;
        let entry: MapCellEntry = serde_json::from_str(json).unwrap();

        assert_eq!((entry.x, entry.y, entry.cell.terrain), (2, 3, 4));
        assert!(entry.cell.blocks_movement);
        assert!(!entry.cell.blocks_sight);
    }

    #[test]
    fn test_map_edge_entries_use_flat_wall_and_door_shapes() {
        let wall: MapEdgeEntry =
            serde_json::from_str(r#"{"x":2,"y":3,"orientation":"vertical","kind":"wall"}"#)
                .unwrap();
        let closed_door: MapEdgeEntry =
            serde_json::from_str(r#"{"x":2,"y":3,"orientation":"vertical","kind":"door"}"#)
                .unwrap();
        let open_door: MapEdgeEntry = serde_json::from_str(
            r#"{"x":2,"y":3,"orientation":"vertical","kind":"door","state":"open"}"#,
        )
        .unwrap();

        assert_eq!(wall.edge, MapEdge::Wall);
        assert_eq!(
            closed_door.edge,
            MapEdge::Door {
                state: DoorState::Closed
            }
        );
        assert_eq!(
            open_door.edge,
            MapEdge::Door {
                state: DoorState::Open
            }
        );
        assert!(
            serde_json::from_str::<MapEdgeEntry>(
                r#"{"x":2,"y":3,"orientation":"vertical","kind":"window"}"#
            )
            .is_err()
        );
    }

    #[test]
    fn test_open_doors_do_not_block_but_walls_and_closed_doors_do() {
        let open_door = MapEdge::Door {
            state: DoorState::Open,
        };
        let closed_door = MapEdge::Door {
            state: DoorState::Closed,
        };

        assert!(!open_door.blocks_movement());
        assert!(!open_door.blocks_sight());
        assert!(MapEdge::Wall.blocks_movement());
        assert!(MapEdge::Wall.blocks_sight());
        assert!(closed_door.blocks_movement());
        assert!(closed_door.blocks_sight());
    }
}
