/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** report.rs
 */

use super::draft::Character;
use super::error::CreationError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Error,
    Warning,
}

/// One problem with the draft, at `path` (the draft field it concerns, e.g.
/// `"skills[1]"` or `"species_choices.lineage"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub path: String,
    pub code: CreationError,
    pub message: String,
    pub severity: Severity,
}

impl Issue {
    pub fn error(
        path: impl Into<String>,
        code: CreationError,
        message: impl Into<String>,
    ) -> Issue {
        Issue {
            path: path.into(),
            code,
            message: message.into(),
            severity: Severity::Error,
        }
    }

    pub fn warning(
        path: impl Into<String>,
        code: CreationError,
        message: impl Into<String>,
    ) -> Issue {
        Issue {
            path: path.into(),
            code,
            message: message.into(),
            severity: Severity::Warning,
        }
    }
}

/// A level 1 choice the draft has not made yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingChoice {
    pub path: String,
    pub kind: String,
    pub count: usize,
    pub options: Vec<String>,
}

/// The result of validating a creation draft: every problem found at once,
/// every level 1 choice still missing, and the character — only when there
/// is nothing left to fix (warnings aside).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreationReport {
    pub issues: Vec<Issue>,
    pub pending_choices: Vec<PendingChoice>,
    pub character: Option<Character>,
}

impl CreationReport {
    pub fn has_errors(&self) -> bool {
        self.issues.iter().any(|i| i.severity == Severity::Error)
    }
}
