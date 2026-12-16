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
use super::choices::validate_choice;
use super::data::{BackgroundDef, ClassDef, RulesData, SpeciesDef};
use super::draft::{Character, CreationDraft, EquipmentChoice, SpeciesChoices};
use super::error::CreationError;
use super::report::{CreationReport, Issue, PendingChoice, Severity};
use crate::ability::Ability;
use crate::stats::ArmorCategory;
use std::collections::HashSet;

/// Runs one "pick N of these options" choice and files its issues/pending
/// choice under `path`.
fn push_choice(
    issues: &mut Vec<Issue>,
    pending: &mut Vec<PendingChoice>,
    path: &str,
    kind: &str,
    chosen: &[String],
    options: &[String],
    count: usize,
) {
    let (new_issues, new_pending) = validate_choice(path, kind, chosen, options, count);
    issues.extend(new_issues);
    pending.extend(new_pending);
}

fn ability_names(abilities: &[Ability]) -> Vec<String> {
    abilities.iter().map(|a| a.name().to_string()).collect()
}

/// Species traits that offer a level 1 choice: a pick for every trait the
/// species actually has (see [`super::data::SpeciesTraitChoices`]).
fn validate_species_choices(
    species: &SpeciesDef,
    data: &RulesData,
    choices: &SpeciesChoices,
) -> (Vec<Issue>, Vec<PendingChoice>) {
    let mut issues = Vec::new();
    let mut pending = Vec::new();
    let ability_options = ability_names(&[Ability::Int, Ability::Wis, Ability::Cha]);

    if let Some(options) = &species.traits.draconic_ancestry {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.draconic_ancestry",
            "draconic-ancestry",
            &choices.draconic_ancestry,
            options,
            1,
        );
    }
    if let Some(options) = &species.traits.lineage {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.lineage",
            "lineage",
            &choices.lineage,
            options,
            1,
        );
        if species.traits.lineage_has_ability {
            push_choice(
                &mut issues,
                &mut pending,
                "species_choices.lineage_ability",
                "lineage-ability",
                &choices.lineage_ability,
                &ability_options,
                1,
            );
        }
    }
    if let Some(options) = &species.traits.giant_ancestry {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.giant_ancestry",
            "giant-ancestry",
            &choices.giant_ancestry,
            options,
            1,
        );
    }
    if let Some(options) = &species.traits.fiendish_legacy {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.fiendish_legacy",
            "fiendish-legacy",
            &choices.fiendish_legacy,
            options,
            1,
        );
        if species.traits.lineage_has_ability {
            push_choice(
                &mut issues,
                &mut pending,
                "species_choices.fiendish_legacy_ability",
                "fiendish-legacy-ability",
                &choices.fiendish_legacy_ability,
                &ability_options,
                1,
            );
        }
    }
    if let Some(options) = &species.traits.keen_senses {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.keen_senses",
            "keen-senses",
            &choices.keen_senses,
            options,
            1,
        );
    }
    if species.traits.skillful {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.skillful",
            "skillful",
            &choices.skillful,
            &data.skills,
            1,
        );
    }
    if species.traits.versatile {
        let origin_feats: Vec<String> = data
            .feats
            .iter()
            .filter(|f| f.is_origin)
            .map(|f| f.id.clone())
            .collect();
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.versatile",
            "versatile",
            &choices.versatile,
            &origin_feats,
            1,
        );
    }
    if species.sizes.len() > 1 {
        push_choice(
            &mut issues,
            &mut pending,
            "species_choices.size",
            "size",
            &choices.size,
            &species.sizes,
            1,
        );
    }
    (issues, pending)
}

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
    let mut pending_choices = Vec::new();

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
    if let Some(species) = species {
        let (species_issues, species_pending) =
            validate_species_choices(species, data, &draft.species_choices);
        issues.extend(species_issues);
        pending_choices.extend(species_pending);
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

        if let Some(count) = class.expertise_count {
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.expertise",
                "expertise",
                &draft.class_choices.expertise,
                &skills,
                count as usize,
            );
        }
    }

    let equipment = class.map(|class| {
        resolve_equipment(
            &draft.equipment,
            &class.equipment_packages,
            class.starting_gold,
        )
    });
    let (mut equipment_items, mut gold) = match equipment {
        Some(Ok(resolved)) => resolved,
        Some(Err(error)) => {
            issues.push(Issue::error("equipment", error.clone(), error.to_string()));
            (Vec::new(), 0)
        }
        None => (Vec::new(), 0),
    };

    if let Some(background) = background {
        match &draft.background_equipment {
            None => pending_choices.push(PendingChoice {
                path: "background_equipment".to_string(),
                kind: "background-equipment".to_string(),
                count: 1,
                options: background
                    .equipment_packages
                    .iter()
                    .map(|(id, _)| id.clone())
                    .chain(std::iter::once("gold".to_string()))
                    .collect(),
            }),
            Some(choice) => match resolve_equipment(
                choice,
                &background.equipment_packages,
                background.starting_gold,
            ) {
                Ok((items, bg_gold)) => {
                    equipment_items.extend(items);
                    gold += bg_gold;
                }
                Err(error) => issues.push(Issue::error(
                    "background_equipment",
                    error.clone(),
                    error.to_string(),
                )),
            },
        }
    }

    if let Some(class) = class {
        if let Some(mastery) = class.weapon_mastery {
            let options: Vec<String> = data
                .items
                .iter()
                .filter(|i| {
                    i.weapon_melee
                        .is_some_and(|melee| !mastery.melee_only || melee)
                })
                .map(|i| i.id.clone())
                .collect();
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.weapon_mastery",
                "weapon-mastery",
                &draft.class_choices.weapon_mastery,
                &options,
                mastery.count as usize,
            );
        }
        if class.fighting_style {
            let options: Vec<String> = data
                .feats
                .iter()
                .filter(|f| f.is_fighting_style)
                .map(|f| f.id.clone())
                .collect();
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.fighting_style",
                "fighting-style",
                &draft.class_choices.fighting_style,
                &options,
                1,
            );
        }
        if let Some(options) = &class.divine_order {
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.divine_order",
                "divine-order",
                &draft.class_choices.divine_order,
                options,
                1,
            );
        }
        if let Some(options) = &class.primal_order {
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.primal_order",
                "primal-order",
                &draft.class_choices.primal_order,
                options,
                1,
            );
        }
        if let Some(options) = &class.eldritch_invocations {
            push_choice(
                &mut issues,
                &mut pending_choices,
                "class_choices.eldritch_invocation",
                "eldritch-invocation",
                &draft.class_choices.eldritch_invocation,
                options,
                1,
            );
        }
    }

    let mut cantrips = draft.cantrips.clone();
    let mut spells = draft.spells.clone();
    let magic_initiate_spellcasting = background
        .and_then(|bg| bg.magic_initiate_class.as_ref())
        .and_then(|class_id| data.class(class_id))
        .and_then(|class| class.spellcasting.as_ref());
    if let Some(sc) = magic_initiate_spellcasting {
        push_choice(
            &mut issues,
            &mut pending_choices,
            "magic_initiate.cantrips",
            "magic-initiate-cantrips",
            &draft.magic_initiate.cantrips,
            &sc.cantrip_list,
            2,
        );
        push_choice(
            &mut issues,
            &mut pending_choices,
            "magic_initiate.spell",
            "magic-initiate-spell",
            &draft.magic_initiate.spell,
            &sc.spell_list,
            1,
        );
        cantrips.extend(draft.magic_initiate.cantrips.iter().cloned());
        spells.extend(draft.magic_initiate.spell.iter().cloned());
    }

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

    if let Some(grimoire_size) = spellcasting.and_then(|sc| sc.grimoire_size) {
        push_choice(
            &mut issues,
            &mut pending_choices,
            "class_choices.grimoire",
            "grimoire",
            &draft.class_choices.grimoire,
            spell_list,
            grimoire_size,
        );
        for spell in draft
            .spells
            .iter()
            .filter(|s| !draft.class_choices.grimoire.contains(s))
        {
            let error = CreationError::PreparedSpellNotInGrimoire(spell.clone());
            issues.push(Issue::error("spells", error.clone(), error.to_string()));
        }
    }

    if let (Some(class), Some(ability_scores)) = (class, ability_scores) {
        for item_id in &equipment_items {
            let Some(armor) = data.item(item_id).and_then(|item| item.armor.as_ref()) else {
                continue;
            };
            if !class.armor_training.contains(&armor.category) {
                let error = CreationError::ArmorNotTrained(item_id.clone());
                issues.push(Issue::warning(
                    "equipment",
                    error.clone(),
                    error.to_string(),
                ));
            }
            if armor.category == ArmorCategory::Heavy
                && let Some(required) = armor.strength_required
            {
                let strength = ability_scores.get(Ability::Str);
                if strength < required {
                    let error = CreationError::HeavyArmorStrengthRequirement {
                        item: item_id.clone(),
                        required,
                        score: strength,
                    };
                    issues.push(Issue::warning(
                        "equipment",
                        error.clone(),
                        error.to_string(),
                    ));
                }
            }
        }
    }

    let character = (!issues.iter().any(|i| i.severity == Severity::Error)
        && pending_choices.is_empty())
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
            cantrips: cantrips.clone(),
            spells: spells.clone(),
            species_choices: draft.species_choices.clone(),
            class_choices: draft.class_choices.clone(),
        })
    })
    .flatten();

    CreationReport {
        issues,
        pending_choices,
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
