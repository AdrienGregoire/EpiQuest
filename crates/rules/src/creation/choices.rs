/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** choices.rs
 */

//! One generic rule for every level 1 "pick N of these options" choice
//! (species traits, background feats, class features): missing entirely is
//! a [`PendingChoice`], present but wrong is one [`Issue`] per problem.

use super::error::CreationError;
use super::report::{Issue, PendingChoice};
use std::collections::HashSet;

/// `path`: the draft field this choice is read from (e.g.
/// `"species_choices.lineage"`). `kind`: the choice's identity, reused in
/// error messages and in the `kind` of a [`PendingChoice`].
pub fn validate_choice(
    path: &str,
    kind: &str,
    chosen: &[String],
    options: &[String],
    count: usize,
) -> (Vec<Issue>, Option<PendingChoice>) {
    if chosen.is_empty() && count > 0 {
        return (
            Vec::new(),
            Some(PendingChoice {
                path: path.to_string(),
                kind: kind.to_string(),
                count,
                options: options.to_vec(),
            }),
        );
    }

    let mut issues = Vec::new();
    if chosen.len() != count {
        let error = CreationError::WrongChoiceCount {
            choice: kind.to_string(),
            expected: count,
            got: chosen.len(),
        };
        issues.push(Issue::error(
            path,
            error.clone(),
            format!(
                "expected {count} for {kind}, got {}. Choose {count} from: {}",
                chosen.len(),
                options.join(", ")
            ),
        ));
    }

    let mut seen = HashSet::new();
    for value in chosen {
        if !seen.insert(value) {
            let error = CreationError::DuplicateChoice {
                choice: kind.to_string(),
                value: value.clone(),
            };
            issues.push(Issue::error(
                path,
                error.clone(),
                format!("duplicate choice for {kind}: {value}"),
            ));
        } else if !options.contains(value) {
            let error = CreationError::ChoiceNotAllowed {
                choice: kind.to_string(),
                value: value.clone(),
            };
            issues.push(Issue::error(
                path,
                error.clone(),
                format!(
                    "{value} is not a valid option for {kind}. Choose {count} from: {}",
                    options.join(", ")
                ),
            ));
        }
    }
    (issues, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn missing_choice_is_pending_not_an_issue() {
        let (issues, pending) =
            validate_choice("x", "lineage", &[], &strs(&["drow", "high-elf"]), 1);
        assert!(issues.is_empty());
        assert_eq!(
            pending,
            Some(PendingChoice {
                path: "x".into(),
                kind: "lineage".into(),
                count: 1,
                options: strs(&["drow", "high-elf"]),
            })
        );
    }

    #[test]
    fn wrong_count_and_bad_value_are_both_reported() {
        let (issues, pending) = validate_choice(
            "x",
            "lineage",
            &strs(&["drow", "ghoul"]),
            &strs(&["drow", "high-elf"]),
            1,
        );
        assert!(pending.is_none());
        assert_eq!(
            issues.iter().map(|i| i.code.clone()).collect::<Vec<_>>(),
            vec![
                CreationError::WrongChoiceCount {
                    choice: "lineage".into(),
                    expected: 1,
                    got: 2
                },
                CreationError::ChoiceNotAllowed {
                    choice: "lineage".into(),
                    value: "ghoul".into()
                },
            ]
        );
    }

    #[test]
    fn duplicate_value_is_reported_once() {
        let (issues, _) = validate_choice(
            "x",
            "mastery",
            &strs(&["dagger", "dagger"]),
            &strs(&["dagger", "spear"]),
            2,
        );
        assert_eq!(
            issues.iter().map(|i| i.code.clone()).collect::<Vec<_>>(),
            vec![CreationError::DuplicateChoice {
                choice: "mastery".into(),
                value: "dagger".into()
            }]
        );
    }
}
