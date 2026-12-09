/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** text.rs
 */

use regex::Regex;
use rules::effect::{AreaShape, CONDITIONS, DamageType, Formula, TurnTiming};
use std::sync::LazyLock;

static CONE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-foot Cone").unwrap());
static LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)-foot-long, (\d+)-foot-wide Line").unwrap());
static CYLINDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d+)-foot-radius, (\d+)-foot-high Cylinder").unwrap());
static SPHERE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-foot-radius Sphere").unwrap());
static CUBE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-foot Cube").unwrap());
static EMANATION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\d+)-foot Emanation").unwrap());

fn number(c: &regex::Captures, i: usize) -> u32 {
    c[i].parse().unwrap_or(0)
}

pub fn area(text: &str) -> Option<AreaShape> {
    if let Some(c) = LINE.captures(text) {
        return Some(AreaShape::Line {
            length_ft: number(&c, 1),
            width_ft: number(&c, 2),
        });
    }
    if let Some(c) = CYLINDER.captures(text) {
        return Some(AreaShape::Cylinder {
            radius_ft: number(&c, 1),
            height_ft: number(&c, 2),
        });
    }
    if let Some(c) = CONE.captures(text) {
        return Some(AreaShape::Cone {
            length_ft: number(&c, 1),
        });
    }
    if let Some(c) = EMANATION.captures(text) {
        return Some(AreaShape::Emanation {
            distance_ft: number(&c, 1),
        });
    }
    if let Some(c) = SPHERE.captures(text) {
        return Some(AreaShape::Sphere {
            radius_ft: number(&c, 1),
        });
    }
    CUBE.captures(text).map(|c| AreaShape::Cube {
        size_ft: number(&c, 1),
    })
}

pub fn starts_from_self(area: &AreaShape) -> bool {
    matches!(
        area,
        AreaShape::Cone { .. } | AreaShape::Line { .. } | AreaShape::Emanation { .. }
    )
}

static DAMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b\d+ (?:\((\d+d\d+(?:\s*[+\-−]\s*\d+)?)\) )?([A-Z][a-z]+) damage").unwrap()
});

static APPLIED_CONDITION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(?:has|have|gains?) the ([A-Z][a-z]+) condition").unwrap());

static ANY_CONDITION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([A-Z][a-z]+) condition").unwrap());

static CONDITIONAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(?:if|unless|instead|while|whenever)\b").unwrap());

pub fn damage_type(word: &str) -> Option<DamageType> {
    serde_json::from_value(serde_json::Value::String(word.to_lowercase())).ok()
}

pub fn damages(text: &str) -> Vec<(Formula, DamageType)> {
    DAMAGE
        .captures_iter(text)
        .filter_map(|c| {
            let damage_type = damage_type(&c[2])?;
            let formula = match c.get(1) {
                Some(dice) => dice.as_str().replace('−', "-"),
                None => c[0].split(' ').next()?.to_string(),
            };
            Some((Formula::new(formula), damage_type))
        })
        .collect()
}

pub fn applied_conditions(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();

    for c in APPLIED_CONDITION.captures_iter(text) {
        let slug = c[1].to_lowercase();
        if CONDITIONS.contains(&slug.as_str()) && !found.contains(&slug) {
            found.push(slug);
        }
    }
    found
}

pub fn mentioned_conditions(text: &str) -> Vec<String> {
    ANY_CONDITION
        .captures_iter(text)
        .map(|c| c[1].to_lowercase())
        .filter(|c| CONDITIONS.contains(&c.as_str()))
        .collect()
}

pub fn repeat_save(text: &str) -> Option<TurnTiming> {
    let lower = text.to_lowercase();

    if !lower.contains("repeat") || !lower.contains("save") {
        return None;
    }
    if lower.contains("end of each of its turns") {
        Some(TurnTiming::EndOfTurn)
    } else if lower.contains("start of each of its turns") {
        Some(TurnTiming::StartOfTurn)
    } else {
        None
    }
}

pub fn half_damage_on_success(text: &str) -> bool {
    let lower = text.to_lowercase();

    lower.contains("half as much damage") || lower.trim().trim_end_matches('.') == "half damage"
}

pub fn heals(text: &str) -> bool {
    let lower = text.to_lowercase();

    lower.contains("regains")
        && lower.contains("hit points")
        && !lower.contains("temporary hit points")
}

pub fn temporary_hit_points(text: &str) -> bool {
    text.to_lowercase().contains("temporary hit points")
}

pub fn adds_spellcasting_modifier(text: &str) -> bool {
    text.to_lowercase()
        .contains("plus your spellcasting ability modifier")
}

pub fn is_conditional(sentence: &str) -> bool {
    CONDITIONAL.is_match(sentence)
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = text.chars().collect();

    for (i, c) in chars.iter().enumerate() {
        current.push(*c);
        let next_is_space = chars.get(i + 1).is_none_or(|n| n.is_whitespace());
        let abbreviation = current.ends_with("ft.");

        if *c == '.' && next_is_space && !abbreviation {
            let sentence = current.trim().to_string();
            if !sentence.is_empty() {
                out.push(sentence);
            }
            current.clear();
        }
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_string());
    }
    out
}

pub fn excerpt(text: &str) -> String {
    let text = text.trim();

    match text.char_indices().nth(90) {
        Some((i, _)) => format!("{}…", &text[..i]),
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damage_phrases() {
        let text =
            "Failure: 54 (12d8) Acid damage, plus 7 (2d6) Fire damage and 1 Piercing damage.";
        let found = damages(text);

        assert_eq!(found.len(), 3);
        assert_eq!(found[0], (Formula::new("12d8"), DamageType::Acid));
        assert_eq!(found[2], (Formula::new("1"), DamageType::Piercing));
    }

    #[test]
    fn conditions_applied_vs_mentioned() {
        let text = "The target must succeed on a Wisdom saving throw or have the Paralyzed condition. \
                    A creature that is Charmed can't attack, and the Prone condition ends.";

        assert_eq!(applied_conditions(text), ["paralyzed"]);
        assert_eq!(mentioned_conditions(text), ["paralyzed", "prone"]);
    }

    #[test]
    fn repeat_save_timing() {
        let text = "At the end of each of its turns, the target repeats the save.";

        assert_eq!(repeat_save(text), Some(TurnTiming::EndOfTurn));
        assert_eq!(repeat_save("The target is Paralyzed."), None);
    }

    #[test]
    fn sentences_keep_feet_abbreviation() {
        let text =
            "Melee Attack Roll: +4, reach 5 ft. 5 (1d6 + 2) Slashing damage. It falls Prone.";

        assert_eq!(
            sentences(text),
            [
                "Melee Attack Roll: +4, reach 5 ft. 5 (1d6 + 2) Slashing damage.",
                "It falls Prone."
            ]
        );
    }

    #[test]
    fn standard_areas() {
        let line = area("each creature in a 100-foot-long, 5-foot-wide Line");

        assert_eq!(
            line,
            Some(AreaShape::Line {
                length_ft: 100,
                width_ft: 5
            })
        );
        assert_eq!(
            area("a 20-foot-radius Sphere"),
            Some(AreaShape::Sphere { radius_ft: 20 })
        );
        assert_eq!(area("one creature within 30 feet"), None);
    }

    #[test]
    fn healing_vs_temporary() {
        assert!(heals(
            "A creature you touch regains a number of Hit Points equal to 2d8."
        ));
        assert!(!heals("You gain 2d4 + 4 Temporary Hit Points."));
        assert!(temporary_hit_points(
            "You gain 2d4 + 4 Temporary Hit Points."
        ));
    }
}
