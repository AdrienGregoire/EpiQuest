/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** validate.rs
 */

use super::abilities::{
    AbilityBonuses, AbilityMethod, AbilityScores, modifier, validate_point_buy, validate_rolled,
    validate_standard_array,
};
use super::data::{BackgroundDef, ClassDef, RulesData, SpeciesDef};
use super::draft::{Character, CreationDraft, EquipmentChoice};
use super::error::CreationError;
use super::report::{CreationReport, Issue, Severity};
use crate::ability::Ability;
use std::collections::HashSet;

pub const MAX_NAME_LEN: usize = 100;
const PROFICIENCY_BONUS_LEVEL_1: u8 = 2;

/// Every problem with a set of skill picks: wrong count, each duplicate,
/// each one not on the allowed list — not just the first one found.
pub fn validate_skills(
    chosen: &[String],
    allowed: &[String],
    expected: usize,
) -> Vec<CreationError> {
    let mut errors = Vec::new();

    if chosen.len() != expected {
        errors.push(CreationError::WrongSkillCount {
            expected,
            got: chosen.len(),
        });
    }
    let allowed_set: HashSet<&String> = allowed.iter().collect();
    let mut seen = HashSet::new();

    for skill in chosen {
        if !seen.insert(skill) {
            errors.push(CreationError::DuplicateSkill(skill.clone()));
        } else if !allowed_set.contains(skill) {
            errors.push(CreationError::SkillNotAllowed(skill.clone()));
        }
    }
    errors
}

fn validate_picks(
    kind: &'static str,
    chosen: &[String],
    allowed: &[String],
    expected: usize,
) -> Vec<CreationError> {
    let mut errors = Vec::new();

    if chosen.len() != expected {
        errors.push(CreationError::WrongSpellCount {
            kind,
            expected,
            got: chosen.len(),
        });
    }
    let allowed_set: HashSet<&String> = allowed.iter().collect();
    let mut seen = HashSet::new();

    for name in chosen {
        if !seen.insert(name) {
            errors.push(CreationError::DuplicateSpell {
                kind,
                name: name.clone(),
            });
        } else if !allowed_set.contains(name) {
            errors.push(CreationError::SpellNotAllowed {
                kind,
                name: name.clone(),
            });
        }
    }
    errors
}

/// Only whether the bonus choice itself is legal for this background —
/// independent of whether the base scores are.
fn validate_bonus_choice(
    bonuses: &AbilityBonuses,
    background: &BackgroundDef,
) -> Vec<CreationError> {
    let mut errors = Vec::new();
    let mut check = |a: Ability| {
        if !background.ability_options.contains(&a) {
            errors.push(CreationError::BonusNotAllowed(a));
        }
    };

    if let AbilityBonuses::TwoAndOne { plus_two, plus_one } = bonuses {
        check(*plus_two);
        check(*plus_one);
        if plus_two == plus_one {
            errors.push(CreationError::BonusSameAbility);
        }
    }
    errors
}

fn apply_bonus_values(
    base: AbilityScores,
    bonuses: &AbilityBonuses,
    background: &BackgroundDef,
) -> AbilityScores {
    let mut scores = base;

    match bonuses {
        AbilityBonuses::TwoAndOne { plus_two, plus_one } => {
            scores.raise(*plus_two, 2);
            scores.raise(*plus_one, 1);
        }
        AbilityBonuses::ThreeOnes => {
            for a in &background.ability_options {
                scores.raise(*a, 1);
            }
        }
    }
    scores
}

fn validate_method(draft: &CreationDraft, rolled: Option<[u8; 6]>) -> Vec<CreationError> {
    match draft.method {
        AbilityMethod::PointBuy => validate_point_buy(&draft.scores)
            .err()
            .into_iter()
            .collect(),
        AbilityMethod::StandardArray => validate_standard_array(&draft.scores)
            .err()
            .into_iter()
            .collect(),
        AbilityMethod::Rolled => match rolled {
            None => vec![CreationError::RolledValuesMissing],
            Some(rolled) => validate_rolled(&draft.scores, rolled)
                .err()
                .into_iter()
                .collect(),
        },
    }
}

fn resolve_equipment(
    choice: &EquipmentChoice,
    packages: &[(String, Vec<String>)],
    starting_gold: u32,
) -> Result<(Vec<String>, u32), CreationError> {
    match choice {
        EquipmentChoice::Package(id) => packages
            .iter()
            .find(|(pid, _)| pid == id)
            .map(|(_, items)| (items.clone(), 0))
            .ok_or_else(|| CreationError::UnknownEquipment(id.clone())),
        EquipmentChoice::Gold => Ok((Vec::new(), starting_gold)),
    }
}

/// Validates a creation draft against the SRD rules, reporting every
/// problem at once rather than stopping at the first.
pub fn validate_creation_report(
    data: &RulesData,
    draft: &CreationDraft,
    rolled: Option<[u8; 6]>,
) -> CreationReport {
    let mut issues = Vec::new();

    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        issues.push(Issue::error(
            "name",
            CreationError::InvalidName,
            format!("name must be between 1 and {MAX_NAME_LEN} characters"),
        ));
    }

    let species: Option<&SpeciesDef> = data.species(&draft.species_id);
    if species.is_none() {
        issues.push(Issue::error(
            "species_id",
            CreationError::UnknownSpecies(draft.species_id.clone()),
            format!("unknown species: {}", draft.species_id),
        ));
    }
    let class: Option<&ClassDef> = data.class(&draft.class_id);
    if class.is_none() {
        issues.push(Issue::error(
            "class_id",
            CreationError::UnknownClass(draft.class_id.clone()),
            format!("unknown class: {}", draft.class_id),
        ));
    }
    let background: Option<&BackgroundDef> = data.background(&draft.background_id);
    if background.is_none() {
        issues.push(Issue::error(
            "background_id",
            CreationError::UnknownBackground(draft.background_id.clone()),
            format!("unknown background: {}", draft.background_id),
        ));
    }

    for error in validate_method(draft, rolled) {
        issues.push(Issue::error("scores", error.clone(), error.to_string()));
    }
    if let Some(background) = background {
        for error in validate_bonus_choice(&draft.bonuses, background) {
            issues.push(Issue::error("bonuses", error.clone(), error.to_string()));
        }
    }
    let ability_scores = background.map(|bg| apply_bonus_values(draft.scores, &draft.bonuses, bg));

    let mut skills = Vec::new();
    if let (Some(class), Some(background)) = (class, background) {
        for (i, error) in validate_skills(&draft.skills, &class.skill_choices, class.skill_count)
            .into_iter()
            .enumerate()
        {
            issues.push(Issue::error(
                format!("skills[{i}]"),
                error.clone(),
                error.to_string(),
            ));
        }
        for skill in draft
            .skills
            .iter()
            .filter(|s| background.skills.contains(s))
        {
            let error = CreationError::DuplicateSkill(skill.clone());
            issues.push(Issue::error("skills", error.clone(), error.to_string()));
        }
        skills = background.skills.clone();
        skills.extend(draft.skills.iter().cloned());
    }

    let equipment = class.map(|class| {
        resolve_equipment(
            &draft.equipment,
            &class.equipment_packages,
            class.starting_gold,
        )
    });
    let (equipment_items, gold) = match equipment {
        Some(Ok(resolved)) => resolved,
        Some(Err(error)) => {
            issues.push(Issue::error("equipment", error.clone(), error.to_string()));
            (Vec::new(), 0)
        }
        None => (Vec::new(), 0),
    };

    let spellcasting = class.and_then(|c| c.spellcasting.as_ref());
    let (cantrip_list, spell_list, cantrips_known, spells_prepared) = match spellcasting {
        Some(sc) => (
            sc.cantrip_list.as_slice(),
            sc.spell_list.as_slice(),
            sc.cantrips_known,
            sc.spells_prepared,
        ),
        None => (&[] as &[String], &[] as &[String], 0, 0),
    };
    for error in validate_picks("cantrips", &draft.cantrips, cantrip_list, cantrips_known) {
        issues.push(Issue::error("cantrips", error.clone(), error.to_string()));
    }
    for error in validate_picks("spells", &draft.spells, spell_list, spells_prepared) {
        issues.push(Issue::error("spells", error.clone(), error.to_string()));
    }

    let character = (!issues.iter().any(|i| i.severity == Severity::Error))
        .then(|| {
            let species = species?;
            let class = class?;
            let background = background?;
            let ability_scores = ability_scores?;
            let con_mod = modifier(ability_scores.constitution) as i32;

            Some(Character {
                name: name.to_string(),
                species_id: species.id.clone(),
                class_id: class.id.clone(),
                background_id: background.id.clone(),
                level: 1,
                ability_scores,
                saving_throws: class.saving_throws.clone(),
                skills: skills.clone(),
                max_hp: (class.hit_die as i32 + con_mod).max(1),
                speed: species.speed,
                proficiency_bonus: PROFICIENCY_BONUS_LEVEL_1,
                equipment: equipment_items.clone(),
                gold,
                cantrips: draft.cantrips.clone(),
                spells: draft.spells.clone(),
            })
        })
        .flatten();

    CreationReport {
        issues,
        pending_choices: Vec::new(),
        character,
    }
}

/// Compatibility wrapper over [`validate_creation_report`]: the first error
/// found, or [`CreationError::ChoicesPending`] when a choice is still
/// missing, or the built character.
pub fn validate_creation(
    data: &RulesData,
    draft: &CreationDraft,
    rolled: Option<[u8; 6]>,
) -> Result<Character, CreationError> {
    let report = validate_creation_report(data, draft, rolled);

    if let Some(issue) = report
        .issues
        .into_iter()
        .find(|i| i.severity == Severity::Error)
    {
        return Err(issue.code);
    }
    match report.character {
        Some(character) => Ok(character),
        None => Err(CreationError::ChoicesPending),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn skills_validation() {
        let allowed = strs(&["athletics", "stealth", "arcana"]);
        let ok = strs(&["athletics", "arcana"]);
        assert_eq!(validate_skills(&ok, &allowed, 2), Vec::new());
        assert_eq!(
            validate_skills(&ok, &allowed, 3),
            vec![CreationError::WrongSkillCount {
                expected: 3,
                got: 2
            }]
        );
        assert_eq!(
            validate_skills(&strs(&["arcana", "arcana"]), &allowed, 2),
            vec![CreationError::DuplicateSkill("arcana".into())]
        );
        assert_eq!(
            validate_skills(&strs(&["arcana", "magic"]), &allowed, 2),
            vec![CreationError::SkillNotAllowed("magic".into())]
        );
    }

    #[test]
    fn skills_validation_reports_every_problem_at_once() {
        let allowed = strs(&["athletics", "stealth"]);
        let chosen = strs(&["magic", "magic", "lore"]);
        assert_eq!(
            validate_skills(&chosen, &allowed, 2),
            vec![
                CreationError::WrongSkillCount {
                    expected: 2,
                    got: 3
                },
                CreationError::SkillNotAllowed("magic".into()),
                CreationError::DuplicateSkill("magic".into()),
                CreationError::SkillNotAllowed("lore".into()),
            ]
        );
    }
}
