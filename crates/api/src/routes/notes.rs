/*
 ** EPITECH PROJECT, 2026
 ** notes.rs
 ** File description:
 ** private game master notes, NPCs, places and quests of a campaign
 */

use std::collections::HashSet;

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use shared::{
    CreateNoteRequest, NoteKind, NoteQuery, NoteResponse, NoteSummary, UpdateNoteRequest,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::permissions::CampaignContext,
    error::AppError,
    models::{
        monster::escape_like,
        note::{self, Note, NoteFields, NoteFilters},
    },
};

pub const MAX_TITLE_LEN: usize = 150;
pub const MAX_BODY_LEN: usize = 20_000;
pub const MAX_TAGS: usize = 20;
pub const MAX_TAG_LEN: usize = 30;
pub const MAX_LINKS: usize = 50;
const MAX_FIELD_LEN: usize = 200;
pub const QUEST_STATUSES: [&str; 4] = ["planned", "active", "completed", "failed"];
const ATTITUDES: [&str; 3] = ["friendly", "neutral", "hostile"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NpcData {
    role: Option<String>,
    attitude: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceData {
    region: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct QuestData {
    status: Option<String>,
    reward: Option<String>,
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::Validation(message.into())
}

pub fn validate_title(title: &str) -> Result<String, AppError> {
    let title = title.trim();

    if title.is_empty() || title.chars().count() > MAX_TITLE_LEN {
        return Err(invalid(format!(
            "title must be between 1 and {MAX_TITLE_LEN} characters"
        )));
    }
    Ok(title.to_string())
}

pub fn validate_body(body: &str) -> Result<String, AppError> {
    if body.chars().count() > MAX_BODY_LEN {
        return Err(invalid(format!(
            "body must be at most {MAX_BODY_LEN} characters"
        )));
    }
    Ok(body.to_string())
}

/// Tags are trimmed and lowercased; duplicates are dropped, first one kept.
pub fn validate_tags(tags: &[String]) -> Result<Vec<String>, AppError> {
    let mut seen = HashSet::new();
    let mut clean = Vec::new();

    for tag in tags {
        let tag = tag.trim().to_lowercase();

        if tag.is_empty() || tag.chars().count() > MAX_TAG_LEN {
            return Err(invalid(format!(
                "each tag must be between 1 and {MAX_TAG_LEN} characters"
            )));
        }
        if seen.insert(tag.clone()) {
            clean.push(tag);
        }
    }
    if clean.len() > MAX_TAGS {
        return Err(invalid(format!("a note has at most {MAX_TAGS} tags")));
    }
    Ok(clean)
}

fn text_field(value: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value.map(|v| v.trim().to_string()) else {
        return Ok(None);
    };

    if value.chars().count() > MAX_FIELD_LEN {
        return Err(invalid(format!(
            "{field} must be at most {MAX_FIELD_LEN} characters"
        )));
    }
    Ok((!value.is_empty()).then_some(value))
}

fn one_of(
    value: Option<String>,
    allowed: &[&str],
    field: &str,
) -> Result<Option<String>, AppError> {
    match value.map(|v| v.trim().to_lowercase()) {
        Some(v) if !allowed.contains(&v.as_str()) => Err(invalid(format!(
            "{field} must be one of {}",
            allowed.join(", ")
        ))),
        other => Ok(other),
    }
}

fn parse<T: for<'de> Deserialize<'de>>(data: Value, kind: NoteKind) -> Result<T, AppError> {
    serde_json::from_value(data)
        .map_err(|e| invalid(format!("invalid data for a {}: {e}", kind.as_str())))
}

/// Checks the fields of the kind and returns them without empty values.
/// A quest always has a status, `planned` unless told otherwise.
pub fn validate_data(kind: NoteKind, data: Option<Value>) -> Result<Value, AppError> {
    let data = data.unwrap_or_else(|| json!({}));

    if !data.is_object() {
        return Err(invalid("data must be an object"));
    }
    let mut fields = Map::new();
    let mut put = |key: &str, value: Option<String>| {
        if let Some(value) = value {
            fields.insert(key.to_string(), Value::String(value));
        }
    };

    match kind {
        NoteKind::Note => {
            if data.as_object().is_some_and(|o| !o.is_empty()) {
                return Err(invalid("a free note has no data fields"));
            }
        }
        NoteKind::Npc => {
            let npc: NpcData = parse(data, kind)?;

            put("role", text_field(npc.role, "role")?);
            put("attitude", one_of(npc.attitude, &ATTITUDES, "attitude")?);
        }
        NoteKind::Place => {
            let place: PlaceData = parse(data, kind)?;

            put("region", text_field(place.region, "region")?);
        }
        NoteKind::Quest => {
            let quest: QuestData = parse(data, kind)?;
            let status = one_of(quest.status, &QUEST_STATUSES, "status")?;

            put(
                "status",
                Some(status.unwrap_or_else(|| "planned".to_string())),
            );
            put("reward", text_field(quest.reward, "reward")?);
        }
    }
    Ok(Value::Object(fields))
}

/// Links must point to other notes of the same campaign; duplicates are dropped.
async fn validate_links(
    pool: &PgPool,
    campaign_id: Uuid,
    note_id: Option<Uuid>,
    links: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    let mut seen = HashSet::new();
    let links: Vec<Uuid> = links
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();

    if links.len() > MAX_LINKS {
        return Err(invalid(format!("a note has at most {MAX_LINKS} links")));
    }
    if note_id.is_some_and(|id| links.contains(&id)) {
        return Err(invalid("a note cannot link to itself"));
    }
    let found = note::count_in_campaign(pool, campaign_id, &links).await?;

    if usize::try_from(found).unwrap_or(0) != links.len() {
        return Err(invalid("links must point to notes of this campaign"));
    }
    Ok(links)
}

pub fn parse_filters(query: NoteQuery) -> Result<NoteFilters, AppError> {
    let text = text_field(query.q, "q")?.map(|q| escape_like(&q));
    let tag = query
        .tag
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty());
    let status = one_of(query.status, &QUEST_STATUSES, "status")?;

    Ok(NoteFilters {
        kind: query.kind,
        text,
        tag,
        status,
    })
}

async fn respond(pool: &PgPool, note: Note) -> Result<NoteResponse, AppError> {
    let (links, linked_from) = note::links_of(pool, note.id).await?;

    Ok(NoteResponse {
        id: note.id,
        kind: note.kind(),
        title: note.title,
        body: note.body,
        tags: note.tags,
        data: note.data.0,
        links,
        linked_from,
        created_at: note.created_at,
        updated_at: note.updated_at,
    })
}

fn not_found() -> AppError {
    AppError::NotFound("Note not found".to_string())
}

pub async fn list_notes(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Query(query): Query<NoteQuery>,
) -> Result<Json<Vec<NoteSummary>>, AppError> {
    let filters = parse_filters(query)?;

    Ok(Json(note::list(&pool, ctx.campaign.id, &filters).await?))
}

pub async fn create_note(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Json(payload): Json<CreateNoteRequest>,
) -> Result<(StatusCode, Json<NoteResponse>), AppError> {
    let fields = NoteFields {
        kind: payload.kind,
        title: validate_title(&payload.title)?,
        body: validate_body(&payload.body)?,
        tags: validate_tags(&payload.tags)?,
        data: validate_data(payload.kind, payload.data)?,
    };
    let links = validate_links(&pool, ctx.campaign.id, None, &payload.links).await?;
    let mut tx = pool.begin().await?;
    let created = Note::create(&mut *tx, ctx.campaign.id, &fields).await?;

    note::set_links(&mut tx, created.id, &links).await?;
    tx.commit().await?;

    Ok((StatusCode::CREATED, Json(respond(&pool, created).await?)))
}

pub async fn get_note(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, note_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<NoteResponse>, AppError> {
    let found = Note::find(&pool, ctx.campaign.id, note_id)
        .await?
        .ok_or_else(not_found)?;

    Ok(Json(respond(&pool, found).await?))
}

pub async fn update_note(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, note_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpdateNoteRequest>,
) -> Result<Json<NoteResponse>, AppError> {
    let UpdateNoteRequest {
        title,
        body,
        tags,
        data,
        links,
    } = payload;

    if title.is_none() && body.is_none() && tags.is_none() && data.is_none() && links.is_none() {
        return Err(invalid("Nothing to update"));
    }
    let current = Note::find(&pool, ctx.campaign.id, note_id)
        .await?
        .ok_or_else(not_found)?;
    let kind = current.kind();
    let fields = NoteFields {
        kind,
        title: match title {
            Some(title) => validate_title(&title)?,
            None => current.title,
        },
        body: match body {
            Some(body) => validate_body(&body)?,
            None => current.body,
        },
        tags: match tags {
            Some(tags) => validate_tags(&tags)?,
            None => current.tags,
        },
        data: match data {
            Some(data) => validate_data(kind, Some(data))?,
            None => current.data.0,
        },
    };
    let links = match links {
        Some(links) => Some(validate_links(&pool, ctx.campaign.id, Some(note_id), &links).await?),
        None => None,
    };
    let mut tx = pool.begin().await?;
    let updated = Note::update(&mut *tx, ctx.campaign.id, note_id, &fields)
        .await?
        .ok_or_else(not_found)?;

    if let Some(links) = links {
        note::set_links(&mut tx, note_id, &links).await?;
    }
    tx.commit().await?;

    Ok(Json(respond(&pool, updated).await?))
}

pub async fn delete_note(
    State(pool): State<PgPool>,
    Extension(ctx): Extension<CampaignContext>,
    Path((_, note_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AppError> {
    if Note::delete(&pool, ctx.campaign.id, note_id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(not_found())
    }
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn tags(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn test_title_is_trimmed_and_bounded() {
        assert_eq!(validate_title("  Mayor  ").unwrap(), "Mayor");
        assert!(validate_title(" ").is_err());
        assert!(validate_title(&"a".repeat(MAX_TITLE_LEN + 1)).is_err());
        assert!(validate_body(&"a".repeat(MAX_BODY_LEN + 1)).is_err());
    }

    #[test]
    fn test_tags_are_normalized() {
        assert_eq!(
            validate_tags(&tags(&[" Villain ", "villain", "Port"])).unwrap(),
            ["villain", "port"]
        );
        assert!(validate_tags(&tags(&[""])).is_err());
        assert!(validate_tags(&tags(&[&"a".repeat(MAX_TAG_LEN + 1)])).is_err());
        let many: Vec<String> = (0..=MAX_TAGS).map(|i| format!("t{i}")).collect();
        assert!(validate_tags(&many).is_err());
    }

    #[test]
    fn test_quest_gets_a_planned_status() {
        assert_eq!(
            validate_data(NoteKind::Quest, None).unwrap(),
            json!({ "status": "planned" })
        );
        assert_eq!(
            validate_data(
                NoteKind::Quest,
                Some(json!({ "status": "Active", "reward": " 50 gp " }))
            )
            .unwrap(),
            json!({ "status": "active", "reward": "50 gp" })
        );
    }

    #[test]
    fn test_kind_fields_are_checked() {
        assert_eq!(
            validate_data(
                NoteKind::Npc,
                Some(json!({ "role": "Innkeeper", "attitude": "friendly" }))
            )
            .unwrap(),
            json!({ "role": "Innkeeper", "attitude": "friendly" })
        );
        assert_eq!(
            validate_data(NoteKind::Place, Some(json!({ "region": "" }))).unwrap(),
            json!({})
        );
        let invalid = [
            (NoteKind::Note, json!({ "status": "active" })),
            (NoteKind::Npc, json!({ "attitude": "angry" })),
            (NoteKind::Npc, json!({ "hp": 10 })),
            (NoteKind::Place, json!({ "region": 3 })),
            (NoteKind::Quest, json!({ "status": "lost" })),
            (NoteKind::Quest, json!([])),
        ];

        for (kind, data) in invalid {
            assert!(validate_data(kind, Some(data.clone())).is_err(), "{data}");
        }
    }

    #[test]
    fn test_filters_are_parsed() {
        let filters = parse_filters(NoteQuery {
            kind: Some(NoteKind::Quest),
            q: Some(" 100% ".into()),
            tag: Some(" Port ".into()),
            status: Some("ACTIVE".into()),
        })
        .unwrap();

        assert_eq!(filters.text.as_deref(), Some("100\\%"));
        assert_eq!(filters.tag.as_deref(), Some("port"));
        assert_eq!(filters.status.as_deref(), Some("active"));
        assert!(
            parse_filters(NoteQuery {
                status: Some("lost".into()),
                ..NoteQuery::default()
            })
            .is_err()
        );
    }
}
