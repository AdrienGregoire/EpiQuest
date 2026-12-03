/*
 ** EPITECH PROJECT, 2026
 ** probability.rs
 ** File description:
 ** Probability display route - min, max, mean and distribution of a dice expression
 */

use axum::Json;
use shared::{ProbabilityPoint, ProbabilityRequest, ProbabilityResponse};

use crate::error::AppError;

const MAX_NOTATION_LEN: usize = 100;

pub async fn get_probability(
    Json(payload): Json<ProbabilityRequest>,
) -> Result<Json<ProbabilityResponse>, AppError> {
    let notation = payload.notation.trim().to_string();

    if notation.is_empty() {
        return Err(AppError::Validation("Notation cannot be empty".to_string()));
    }
    if notation.len() > MAX_NOTATION_LEN {
        return Err(AppError::Validation(format!(
            "Notation too long (max {MAX_NOTATION_LEN} characters)"
        )));
    }
    let expression = notation.clone();
    let distribution = tokio::task::spawn_blocking(move || dice::analyze(&expression))
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .map_err(|e| AppError::Validation(e.to_string()))?;

    Ok(Json(ProbabilityResponse {
        notation,
        min: distribution.min,
        max: distribution.max,
        mean: distribution.mean,
        distribution: distribution
            .outcomes
            .into_iter()
            .map(|o| ProbabilityPoint {
                value: o.value,
                probability: o.probability,
            })
            .collect(),
    }))
}
