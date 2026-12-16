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
use super::data::{BackgroundDef, RulesData};
use super::draft::{Character, CreationDraft, EquipmentChoice};
use super::error::CreationError;
use crate::ability::Ability;
use std::collections::HashSet;

pub const MAX_NAME_LEN: usize = 100;
const PROFICIENCY_BONUS_LEVEL_1: u8 = 2;

pub fn validate_skills(
    chosen: &[String],
    allowed: &[String],
    expected: usize,
) -> Result<(), CreationError> {
    if chosen.len() != expected {
        return Err(CreationError::WrongSkillCount {
            expected,
            got: chosen.len(),
        });
    }
    let allowed: HashSet<&String> = allowed.iter().collect();
    let mut seen = HashSet::new();
    for skill in chosen {
        if !seen.insert(skill) {
            return Err(CreationError::DuplicateSkill(skill.clone()));
        }
        if !allowed.contains(skill) {
            return Err(CreationError::SkillNotAllowed(skill.clone()));
        }
    }
    Ok(())
}

fn validate_picks(
    kind: &'static str,
    chosen: &[String],
    allowed: &[String],
    expected: usize,
) -> Result<(), CreationError> {
    if chosen.len() != expected {
        return Err(CreationError::WrongSpellCount {
            kind,
            expected,
            got: chosen.len(),
        });
    }
    let allowed: HashSet<&String> = allowed.iter().collect();
    let mut seen = HashSet::new();
    for name in chosen {
        if !seen.insert(name) {
            return Err(CreationError::DuplicateSpell {
                kind,
                name: name.clone(),
            });
        }
        if !allowed.contains(name) {
            return Err(CreationError::SpellNotAllowed {
                kind,
                name: name.clone(),
            });
        }
    }
    Ok(())
}

fn apply_bonuses(
    base: AbilityScores,
    bonuses: &AbilityBonuses,
    background: &BackgroundDef,
) -> Result<AbilityScores, CreationError> {
    let allowed = |a: Ability| -> Result<(), CreationError> {
        if background.ability_options.contains(&a) {
            Ok(())
        } else {
            Err(CreationError::BonusNotAllowed(a))
        }
    };
    let mut scores = base;
    match bonuses {
        AbilityBonuses::TwoAndOne { plus_two, plus_one } => {
            allowed(*plus_two)?;
            allowed(*plus_one)?;
            if plus_two == plus_one {
                return Err(CreationError::BonusSameAbility);
            }
            scores.raise(*plus_two, 2);
            scores.raise(*plus_one, 1);
        }
        AbilityBonuses::ThreeOnes => {
            for a in &background.ability_options {
                scores.raise(*a, 1);
            }
        }
    }
    Ok(scores)
}

pub fn validate_creation(
    data: &RulesData,
    draft: &CreationDraft,
    rolled: Option<[u8; 6]>,
) -> Result<Character, CreationError> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LEN {
        return Err(CreationError::InvalidName);
    }

    let species = data
        .species(&draft.species_id)
        .ok_or_else(|| CreationError::UnknownSpecies(draft.species_id.clone()))?;
    let class = data
        .class(&draft.class_id)
        .ok_or_else(|| CreationError::UnknownClass(draft.class_id.clone()))?;
    let background = data
        .background(&draft.background_id)
        .ok_or_else(|| CreationError::UnknownBackground(draft.background_id.clone()))?;

    match draft.method {
        AbilityMethod::PointBuy => validate_point_buy(&draft.scores)?,
        AbilityMethod::StandardArray => validate_standard_array(&draft.scores)?,
        AbilityMethod::Rolled => {
            let rolled = rolled.ok_or(CreationError::RolledValuesMissing)?;
            validate_rolled(&draft.scores, rolled)?;
        }
    }
    let ability_scores = apply_bonuses(draft.scores, &draft.bonuses, background)?;

    validate_skills(&draft.skills, &class.skill_choices, class.skill_count)?;
    if let Some(dup) = draft.skills.iter().find(|s| background.skills.contains(s)) {
        return Err(CreationError::DuplicateSkill(dup.clone()));
    }
    let mut skills = background.skills.clone();
    skills.extend(draft.skills.iter().cloned());

    let (equipment, gold) = match &draft.equipment {
        EquipmentChoice::Package(id) => {
            let (_, items) = class
                .equipment_packages
                .iter()
                .find(|(pid, _)| pid == id)
                .ok_or_else(|| CreationError::UnknownEquipment(id.clone()))?;
            (items.clone(), 0)
        }
        EquipmentChoice::Gold => (Vec::new(), class.starting_gold),
    };

    match &class.spellcasting {
        Some(sc) => {
            validate_picks(
                "cantrips",
                &draft.cantrips,
                &sc.cantrip_list,
                sc.cantrips_known,
            )?;
            validate_picks("spells", &draft.spells, &sc.spell_list, sc.spells_prepared)?;
        }
        None => {
            validate_picks("cantrips", &draft.cantrips, &[], 0)?;
            validate_picks("spells", &draft.spells, &[], 0)?;
        }
    }

    let con_mod = modifier(ability_scores.constitution) as i32;
    Ok(Character {
        name: name.to_string(),
        species_id: species.id.clone(),
        class_id: class.id.clone(),
        background_id: background.id.clone(),
        level: 1,
        ability_scores,
        saving_throws: class.saving_throws.clone(),
        skills,
        max_hp: (class.hit_die as i32 + con_mod).max(1),
        speed: species.speed,
        proficiency_bonus: PROFICIENCY_BONUS_LEVEL_1,
        equipment,
        gold,
        cantrips: draft.cantrips.clone(),
        spells: draft.spells.clone(),
        subclass_id: None,
        feats: Vec::new(),
        hit_point_gains: Vec::new(),
    })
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
        assert!(validate_skills(&ok, &allowed, 2).is_ok());
        assert_eq!(
            validate_skills(&ok, &allowed, 3),
            Err(CreationError::WrongSkillCount {
                expected: 3,
                got: 2
            })
        );
        assert_eq!(
            validate_skills(&strs(&["arcana", "arcana"]), &allowed, 2),
            Err(CreationError::DuplicateSkill("arcana".into()))
        );
        assert_eq!(
            validate_skills(&strs(&["arcana", "magic"]), &allowed, 2),
            Err(CreationError::SkillNotAllowed("magic".into()))
        );
    }
}
