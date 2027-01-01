/*
 ** EPITECH PROJECT, 2026
 ** monsters.rs
 ** File description:
 ** bestiary search and monster stat blocks for the GM
 */

use axum::{
    Json,
    extract::{Path, Query, State},
};
use shared::{MonsterDetail, MonsterFilters, MonsterPage, MonsterQuery};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::monster::{self, MonsterSearch, escape_like},
};

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;
const MAX_TEXT_LEN: usize = 100;
const MAX_CHALLENGE_RATING: f64 = 30.0;
pub const SIZES: [&str; 6] = ["Tiny", "Small", "Medium", "Large", "Huge", "Gargantuan"];

fn text_filter(value: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();

    if value.chars().count() > MAX_TEXT_LEN {
        return Err(AppError::Validation(format!(
            "{field} must be at most {MAX_TEXT_LEN} characters"
        )));
    }
    Ok((!value.is_empty()).then(|| value.to_string()))
}

fn challenge_rating(value: Option<f64>, field: &str) -> Result<Option<f64>, AppError> {
    match value {
        Some(cr) if !(0.0..=MAX_CHALLENGE_RATING).contains(&cr) => Err(AppError::Validation(
            format!("{field} must be between 0 and {MAX_CHALLENGE_RATING}"),
        )),
        _ => Ok(value),
    }
}

/// Checks the query string of a bestiary search and turns it into SQL filters.
pub fn parse_query(query: MonsterQuery) -> Result<MonsterSearch, AppError> {
    let name = text_filter(query.q, "q")?.map(|q| escape_like(&q));
    let monster_type = text_filter(query.monster_type, "monster_type")?;
    let size = text_filter(query.size, "size")?;
    let cr_min = challenge_rating(query.cr_min, "cr_min")?;
    let cr_max = challenge_rating(query.cr_max, "cr_max")?;
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT);
    let offset = query.offset.unwrap_or(0);

    if let Some(size) = &size
        && !SIZES.iter().any(|known| known.eq_ignore_ascii_case(size))
    {
        return Err(AppError::Validation(format!(
            "size must be one of {}",
            SIZES.join(", ")
        )));
    }
    if let (Some(min), Some(max)) = (cr_min, cr_max)
        && min > max
    {
        return Err(AppError::Validation(
            "cr_min must not be greater than cr_max".to_string(),
        ));
    }
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(AppError::Validation(format!(
            "limit must be between 1 and {MAX_LIMIT}"
        )));
    }
    if offset < 0 {
        return Err(AppError::Validation(
            "offset must not be negative".to_string(),
        ));
    }
    Ok(MonsterSearch {
        name,
        monster_type,
        size,
        cr_min,
        cr_max,
        limit,
        offset,
    })
}

/// Searches the bestiary, weakest monsters first.
pub async fn search(
    State(pool): State<PgPool>,
    Query(query): Query<MonsterQuery>,
) -> Result<Json<MonsterPage>, AppError> {
    let filters = parse_query(query)?;
    let (monsters, total) = monster::search(&pool, &filters).await?;

    Ok(Json(MonsterPage { monsters, total }))
}

/// Returns the values each bestiary filter can take.
pub async fn filters(State(pool): State<PgPool>) -> Result<Json<MonsterFilters>, AppError> {
    Ok(Json(monster::filters(&pool).await?))
}

/// Returns the full stat block of a monster.
pub async fn get_monster(
    State(pool): State<PgPool>,
    Path((_campaign_id, slug)): Path<(Uuid, String)>,
) -> Result<Json<MonsterDetail>, AppError> {
    monster::find_by_slug(&pool, &slug)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound("Monster not found".to_string()))
}

// Unit Tests
#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> MonsterQuery {
        MonsterQuery::default()
    }

    #[test]
    fn test_empty_query_uses_defaults() {
        let search = parse_query(query()).unwrap();

        assert_eq!(
            search,
            MonsterSearch {
                limit: DEFAULT_LIMIT,
                ..MonsterSearch::default()
            }
        );
    }

    #[test]
    fn test_blank_text_filters_are_ignored() {
        let search = parse_query(MonsterQuery {
            q: Some("   ".into()),
            monster_type: Some(" ".into()),
            ..query()
        })
        .unwrap();

        assert_eq!(search.name, None);
        assert_eq!(search.monster_type, None);
    }

    #[test]
    fn test_name_is_trimmed_and_escaped() {
        let search = parse_query(MonsterQuery {
            q: Some("  100%  ".into()),
            ..query()
        })
        .unwrap();

        assert_eq!(search.name.as_deref(), Some("100\\%"));
    }

    #[test]
    fn test_size_is_case_insensitive() {
        let search = parse_query(MonsterQuery {
            size: Some("large".into()),
            ..query()
        })
        .unwrap();

        assert_eq!(search.size.as_deref(), Some("large"));
    }

    #[test]
    fn test_invalid_queries_are_rejected() {
        let invalid = [
            MonsterQuery {
                size: Some("Colossal".into()),
                ..query()
            },
            MonsterQuery {
                cr_min: Some(-1.0),
                ..query()
            },
            MonsterQuery {
                cr_max: Some(31.0),
                ..query()
            },
            MonsterQuery {
                cr_min: Some(5.0),
                cr_max: Some(2.0),
                ..query()
            },
            MonsterQuery {
                limit: Some(0),
                ..query()
            },
            MonsterQuery {
                limit: Some(MAX_LIMIT + 1),
                ..query()
            },
            MonsterQuery {
                offset: Some(-1),
                ..query()
            },
            MonsterQuery {
                q: Some("a".repeat(MAX_TEXT_LEN + 1)),
                ..query()
            },
        ];

        for monster_query in invalid {
            assert!(
                matches!(parse_query(monster_query), Err(AppError::Validation(_))),
                "query should be rejected"
            );
        }
    }
}
