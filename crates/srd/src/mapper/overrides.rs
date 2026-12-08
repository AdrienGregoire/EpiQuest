/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** overrides.rs
 */

use crate::error::{Result, SrdError};
use crate::model::{Coverage, MappedAction};
use rules::Action;
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Override {
    pub slug: String,
    #[serde(default)]
    pub note: Option<String>,
    pub action: Action,
}

pub fn load(dir: &Path) -> Result<Vec<Override>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<_> = fs::read_dir(dir)
        .map_err(|source| SrdError::Io {
            path: dir.to_path_buf(),
            source,
        })?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    let mut out = Vec::new();

    paths.sort();
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|source| SrdError::Io {
            path: path.clone(),
            source,
        })?;
        let entry: Override = serde_json::from_str(&text).map_err(|source| SrdError::Json {
            path: path.clone(),
            source,
        })?;
        if let Err(errors) = entry.action.validate() {
            let errors = errors
                .iter()
                .map(|e| format!("{}: {e}", path.display()))
                .collect();
            return Err(SrdError::Validation(errors));
        }
        out.push(entry);
    }
    Ok(out)
}

pub fn apply(actions: &mut [MappedAction], overrides: &[Override]) -> Result<()> {
    let mut unknown = Vec::new();

    for o in overrides {
        match actions.iter_mut().find(|a| a.slug == o.slug) {
            Some(target) => {
                target.coverage = Coverage::Curated;
                target.notes = vec![o.note.clone().unwrap_or_else(|| "curated by hand".into())];
                target.action = Some(o.action.clone());
            }
            None => unknown.push(format!("override for unknown action '{}'", o.slug)),
        }
    }
    if unknown.is_empty() {
        Ok(())
    } else {
        Err(SrdError::Validation(unknown))
    }
}
