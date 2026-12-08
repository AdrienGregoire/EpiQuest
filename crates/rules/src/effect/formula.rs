/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** formula.rs
 */

use serde::{Deserialize, Serialize};
use std::fmt;

pub const VARIABLES: [(&str, &str); 12] = [
    ("str", "Strength modifier"),
    ("dex", "Dexterity modifier"),
    ("con", "Constitution modifier"),
    ("int", "Intelligence modifier"),
    ("wis", "Wisdom modifier"),
    ("cha", "Charisma modifier"),
    ("prof", "Proficiency bonus"),
    (
        "level",
        "Level (class level for a class feature, character level otherwise)",
    ),
    ("spell_mod", "Spellcasting ability modifier"),
    ("spell_attack", "Spell attack bonus (prof + spell_mod)"),
    ("spell_dc", "Spell save DC (8 + prof + spell_mod)"),
    (
        "finesse",
        "Higher of the Strength and Dexterity modifiers (Finesse weapons)",
    ),
];

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Formula(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaInfo {
    pub has_dice: bool,
    pub variables: Vec<String>,
}

impl Formula {
    pub fn new(text: impl Into<String>) -> Self {
        Formula(text.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn substitute(&self, mut with: impl FnMut(&str) -> String) -> String {
        let mut out = String::with_capacity(self.0.len());
        let mut chars = self.0.chars().peekable();

        while let Some(c) = chars.next() {
            if c != '@' {
                out.push(c);
                continue;
            }
            let mut name = String::new();
            while let Some(&n) = chars.peek() {
                if !(n.is_ascii_lowercase() || n == '_') {
                    break;
                }
                name.push(n);
                chars.next();
            }
            out.push_str(&with(&name));
        }
        out
    }

    pub fn check(&self) -> Result<FormulaInfo, String> {
        let mut variables = Vec::new();
        let mut unknown = Vec::new();
        let probe = self.substitute(|name| {
            if VARIABLES.iter().any(|(v, _)| *v == name) {
                variables.push(name.to_string());
            } else {
                unknown.push(format!("@{name}"));
            }
            "0".to_string()
        });

        if let Some(name) = unknown.first() {
            let known: Vec<String> = VARIABLES.iter().map(|(v, _)| format!("@{v}")).collect();
            return Err(format!(
                "unknown variable {name} in '{}' (known: {})",
                self.0,
                known.join(", ")
            ));
        }
        let expr = dice::parse(&probe).map_err(|e| format!("'{}': {e}", self.0))?;
        let has_dice = expr
            .terms
            .iter()
            .any(|(_, term)| matches!(term, dice::ExprTerm::Dice { .. }));

        Ok(FormulaInfo {
            has_dice,
            variables,
        })
    }
}

impl fmt::Display for Formula {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dice_and_variables() {
        let info = Formula::new("1d8 + @spell_mod").check().unwrap();

        assert!(info.has_dice);
        assert_eq!(info.variables, ["spell_mod"]);
    }

    #[test]
    fn flat_formula_has_no_dice() {
        assert!(!Formula::new("@spell_dc").check().unwrap().has_dice);
        assert!(!Formula::new("8 + @prof + @con").check().unwrap().has_dice);
        assert!(!Formula::new("4").check().unwrap().has_dice);
    }

    #[test]
    fn unknown_variable_is_explained() {
        let err = Formula::new("1d6 + @strength").check().unwrap_err();

        assert!(err.contains("@strength"));
        assert!(err.contains("@str"));
    }

    #[test]
    fn invalid_dice_is_rejected() {
        assert!(Formula::new("8d").check().is_err());
        assert!(Formula::new("").check().is_err());
    }

    #[test]
    fn substitute_values() {
        let formula = Formula::new("1d10 + @level");

        assert_eq!(formula.substitute(|_| "3".into()), "1d10 + 3");
    }
}
