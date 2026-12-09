/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

pub mod monsters;
pub mod overrides;
pub mod scaling;
pub mod spells;
pub mod text;
pub mod weapons;

use crate::error::Result;
use crate::model::{Coverage, MappedAction, Snapshot};
use rules::Action;
use rules::effect::SourceKind;
use std::collections::BTreeMap;

pub use overrides::Override;

#[derive(Debug, Default)]
pub(crate) struct Draft {
    notes: Vec<String>,
    partial: bool,
}

impl Draft {
    pub(crate) fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    pub(crate) fn partial(&mut self, note: impl Into<String>) {
        self.partial = true;
        self.notes.push(note.into());
    }

    pub(crate) fn finish(
        mut self,
        slug: String,
        kind: SourceKind,
        source_slug: &str,
        name: &str,
        action: Option<Action>,
    ) -> MappedAction {
        let action = action.and_then(|a| match a.validate() {
            Ok(()) => Some(a),
            Err(errors) => {
                for e in errors {
                    self.notes.push(format!("invalid mapping dropped: {e}"));
                }
                None
            }
        });
        let coverage = match (&action, self.partial) {
            (None, _) => Coverage::Manual,
            (Some(_), true) => Coverage::Partial,
            (Some(_), false) => Coverage::Full,
        };

        MappedAction {
            slug,
            source_kind: kind,
            source_slug: source_slug.to_string(),
            name: name.to_string(),
            coverage,
            notes: self.notes,
            action,
        }
    }
}

pub fn map_snapshot(snapshot: &Snapshot, overrides: &[Override]) -> Result<Vec<MappedAction>> {
    let mut actions: Vec<MappedAction> = snapshot.spells.iter().map(spells::map_spell).collect();

    actions.extend(
        snapshot
            .items
            .iter()
            .filter(|i| !i.is_magic)
            .flat_map(weapons::map_weapon),
    );
    actions.extend(snapshot.monsters.iter().flat_map(monsters::map_monster));
    overrides::apply(&mut actions, overrides)?;
    actions.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(actions)
}

pub fn coverage_report(actions: &[MappedAction]) -> BTreeMap<String, BTreeMap<Coverage, usize>> {
    let mut report: BTreeMap<String, BTreeMap<Coverage, usize>> = BTreeMap::new();

    for a in actions {
        let kind = serde_json::to_value(a.source_kind)
            .ok()
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        *report
            .entry(kind)
            .or_default()
            .entry(a.coverage)
            .or_default() += 1;
    }
    report
}
