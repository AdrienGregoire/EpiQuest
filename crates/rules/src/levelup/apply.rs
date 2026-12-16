/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** apply.rs
 */


use super::choices::{
    AbilityImprovement, HitPointGain, LevelUpChoices, LevelUpOutcome, LevelUpRequirements,
    SpellRequirements,
};
use super::data::{ABILITY_SCORE_IMPROVEMENT, ClassProgression, FeatDef, LevelDef};
use super::error::LevelUpError;
use crate::ability::Ability;
use crate::creation::{AbilityScores, Character, MAX_ABILITY_SCORE, modifier};
use crate::stats::{average_hit_die, proficiency_bonus};
use std::collections::HashSet;

fn next_level<'a>(
    character: &Character,
    progression: &'a ClassProgression,
) -> Result<&'a LevelDef, LevelUpError> {
    if character.class_id != progression.class_id {
        return Err(LevelUpError::WrongClass {
            expected: character.class_id.clone(),
            got: progression.class_id.clone(),
        });
    }
    let max = progression.max_level();

    progression
        .level(character.level + 1)
        .filter(|_| character.level < max)
        .ok_or(LevelUpError::MaxLevel {
            level: character.level,
            max,
        })
}

fn subclass_features(
    progression: &ClassProgression,
    subclass: Option<&str>,
    level: u8,
) -> Vec<String> {
    subclass
        .and_then(|id| progression.subclass(id))
        .map(|s| {
            s.features
                .iter()
                .filter(|(l, _)| *l == level)
                .map(|(_, name)| name.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn has_feature(character: &Character, progression: &ClassProgression, feature: &str) -> bool {
    progression
        .features_up_to(character.level)
        .any(|f| f.eq_ignore_ascii_case(feature))
}

fn feat_check(
    character: &Character,
    progression: &ClassProgression,
    feat: &FeatDef,
    level: u8,
) -> Result<(), LevelUpError> {
    let qualifies_category = matches!(
        feat.category.as_str(),
        "General" | "Origin" | "Fighting Style"
    );
    let qualifies_score = feat.prerequisite_abilities.is_empty()
        || feat
            .prerequisite_abilities
            .iter()
            .any(|a| character.ability_scores.get(*a) >= feat.min_score);
    let qualifies_feature = feat
        .prerequisite_feature
        .as_deref()
        .is_none_or(|f| has_feature(character, progression, f));

    if !qualifies_category || feat.min_level > level || !qualifies_score || !qualifies_feature {
        return Err(LevelUpError::FeatNotAvailable(feat.id.clone()));
    }
    if !feat.repeatable && character.feats.contains(&feat.id) {
        return Err(LevelUpError::FeatAlreadyTaken(feat.id.clone()));
    }
    Ok(())
}

fn spell_lists(progression: &ClassProgression, max_level: u8) -> (Vec<String>, Vec<String>) {
    let cantrips = progression
        .spells
        .iter()
        .filter(|s| s.level == 0)
        .map(|s| s.id.clone())
        .collect();
    let spells = progression
        .spells
        .iter()
        .filter(|s| s.level >= 1 && s.level <= max_level)
        .map(|s| s.id.clone())
        .collect();

    (cantrips, spells)
}

pub fn requirements(
    character: &Character,
    progression: &ClassProgression,
    feats: &[FeatDef],
) -> Result<LevelUpRequirements, LevelUpError> {
    let def = next_level(character, progression)?;
    let choose_subclass =
        def.level == progression.subclass_level && character.subclass_id.is_none();
    let current = progression.level(character.level);
    let caster = def.cantrips > 0 || def.prepared_spells > 0;
    let mut features = def.features.clone();

    features.extend(subclass_features(
        progression,
        character.subclass_id.as_deref(),
        def.level,
    ));
    Ok(LevelUpRequirements {
        from_level: character.level,
        to_level: def.level,
        hit_die: progression.hit_die,
        average_hit_points: average_hit_die(progression.hit_die) as u8,
        features,
        subclass_options: if choose_subclass {
            progression
                .subclasses
                .iter()
                .map(|s| s.id.clone())
                .collect()
        } else {
            vec![]
        },
        ability_score_improvement: def.ability_score_improvement,
        feat_options: if def.ability_score_improvement {
            feats
                .iter()
                .filter(|f| f.id != ABILITY_SCORE_IMPROVEMENT)
                .filter(|f| feat_check(character, progression, f, def.level).is_ok())
                .map(|f| f.id.clone())
                .collect()
        } else {
            vec![]
        },
        spells: caster.then(|| {
            let (cantrip_options, spell_options) = spell_lists(progression, def.max_spell_level);
            SpellRequirements {
                cantrips: def.cantrips,
                prepared_spells: def.prepared_spells,
                max_spell_level: def.max_spell_level,
                lists_required: current.is_none_or(|c| {
                    c.cantrips != def.cantrips || c.prepared_spells != def.prepared_spells
                }),
                cantrip_options,
                spell_options,
            }
        }),
    })
}

fn raise(scores: &mut AbilityScores, ability: Ability, amount: u8, errors: &mut Vec<LevelUpError>) {
    let score = scores.get(ability) + amount;

    if score > MAX_ABILITY_SCORE {
        errors.push(LevelUpError::ScoreTooHigh { ability, score });
    } else {
        scores.raise(ability, amount);
    }
}

fn improve(
    character: &Character,
    progression: &ClassProgression,
    feats: &[FeatDef],
    level: u8,
    choice: &AbilityImprovement,
    scores: &mut AbilityScores,
    errors: &mut Vec<LevelUpError>,
) -> Option<String> {
    match choice {
        AbilityImprovement::PlusTwo { ability } => {
            raise(scores, *ability, 2, errors);
            Some(ABILITY_SCORE_IMPROVEMENT.to_string())
        }
        AbilityImprovement::PlusOneEach { first, second } => {
            if first == second {
                errors.push(LevelUpError::SameAbility);
            } else {
                raise(scores, *first, 1, errors);
                raise(scores, *second, 1, errors);
            }
            Some(ABILITY_SCORE_IMPROVEMENT.to_string())
        }
        AbilityImprovement::Feat { feat, ability } => {
            let Some(def) = feats.iter().find(|f| &f.id == feat) else {
                errors.push(LevelUpError::UnknownFeat(feat.clone()));
                return None;
            };
            if let Err(e) = feat_check(character, progression, def, level) {
                errors.push(e);
                return None;
            }
            match (ability, def.ability_options.is_empty()) {
                (None, false) => errors.push(LevelUpError::FeatAbilityRequired {
                    feat: feat.clone(),
                    options: def.ability_options.clone(),
                }),
                (Some(a), _) if !def.ability_options.contains(a) => {
                    errors.push(LevelUpError::FeatAbilityNotAllowed {
                        feat: feat.clone(),
                        ability: *a,
                    })
                }
                (Some(a), _) => raise(scores, *a, 1, errors),
                (None, true) => {}
            }
            Some(feat.clone())
        }
    }
}

fn check_list(
    kind: &'static str,
    chosen: &[String],
    expected: usize,
    errors: &mut Vec<LevelUpError>,
) {
    if chosen.len() != expected {
        errors.push(LevelUpError::WrongSpellCount {
            kind,
            expected,
            got: chosen.len(),
        });
    }
    let mut seen = HashSet::new();
    for name in chosen {
        if !seen.insert(name) {
            errors.push(LevelUpError::DuplicateSpell {
                kind,
                name: name.clone(),
            });
        }
    }
}

fn spells(
    character: &Character,
    progression: &ClassProgression,
    def: &LevelDef,
    choices: &LevelUpChoices,
    errors: &mut Vec<LevelUpError>,
) -> (Vec<String>, Vec<String>) {
    let caster = def.cantrips > 0 || def.prepared_spells > 0;

    if !caster {
        if choices.cantrips.as_ref().is_some_and(|c| !c.is_empty())
            || choices.spells.as_ref().is_some_and(|s| !s.is_empty())
        {
            errors.push(LevelUpError::NoSpellcasting);
        }
        return (character.cantrips.clone(), character.spells.clone());
    }
    let mut missing =
        |given: &Option<Vec<String>>, current: &[String], count: usize, kind| match given {
            Some(list) => (list.clone(), false),
            None if current.len() != count => {
                errors.push(LevelUpError::SpellsRequired(kind));
                (current.to_vec(), true)
            }
            None => (current.to_vec(), false),
        };
    let (cantrips, no_cantrips) = missing(
        &choices.cantrips,
        &character.cantrips,
        def.cantrips,
        "cantrips",
    );
    let (spells, no_spells) = missing(
        &choices.spells,
        &character.spells,
        def.prepared_spells,
        "spells",
    );

    if !no_cantrips {
        check_list("cantrips", &cantrips, def.cantrips, errors);
    }
    if !no_spells {
        check_list("spells", &spells, def.prepared_spells, errors);
    }
    for name in &cantrips {
        if progression.spell_level(name) != Some(0) {
            errors.push(LevelUpError::SpellNotAllowed {
                kind: "cantrips",
                name: name.clone(),
            });
        }
    }
    for name in &spells {
        match progression.spell_level(name) {
            Some(level @ 1..) if level > def.max_spell_level => {
                errors.push(LevelUpError::SpellLevelTooHigh {
                    name: name.clone(),
                    level,
                    max: def.max_spell_level,
                })
            }
            Some(1..) => {}
            _ => errors.push(LevelUpError::SpellNotAllowed {
                kind: "spells",
                name: name.clone(),
            }),
        }
    }
    // A cantrip can be replaced by another when gaining a level.
    let replaced = character
        .cantrips
        .iter()
        .filter(|c| !cantrips.contains(c))
        .count();
    if replaced > 1 {
        errors.push(LevelUpError::TooManyCantripsReplaced(replaced));
    }
    (cantrips, spells)
}

pub fn level_up(
    character: &Character,
    progression: &ClassProgression,
    feats: &[FeatDef],
    choices: &LevelUpChoices,
) -> Result<LevelUpOutcome, Vec<LevelUpError>> {
    let def = next_level(character, progression).map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    let mut next = character.clone();
    let die = progression.hit_die;

    let subclass_due = def.level == progression.subclass_level && character.subclass_id.is_none();
    match (&choices.subclass, subclass_due) {
        (None, true) => errors.push(LevelUpError::SubclassRequired(def.level)),
        (Some(_), false) => errors.push(LevelUpError::SubclassNotAllowed),
        (Some(id), true) if progression.subclass(id).is_none() => {
            errors.push(LevelUpError::UnknownSubclass(id.clone()))
        }
        (Some(id), true) => next.subclass_id = Some(id.clone()),
        (None, false) => {}
    }

    match (&choices.ability_improvement, def.ability_score_improvement) {
        (None, true) => errors.push(LevelUpError::AbilityImprovementRequired),
        (Some(_), false) => errors.push(LevelUpError::AbilityImprovementNotAllowed),
        (Some(choice), true) => {
            let mut scores = next.ability_scores;
            if let Some(feat) = improve(
                character,
                progression,
                feats,
                def.level,
                choice,
                &mut scores,
                &mut errors,
            ) {
                next.feats.push(feat);
            }
            next.ability_scores = scores;
        }
        (None, false) => {}
    }

    let roll = match choices.hit_points {
        HitPointGain::Average => average_hit_die(die) as u8,
        HitPointGain::Rolled { roll } => {
            if !(1..=die).contains(&roll) {
                errors.push(LevelUpError::RollOutOfRange { roll, die });
            }
            roll
        }
    };
    let old_con = i32::from(modifier(character.ability_scores.constitution));
    let new_con = i32::from(modifier(next.ability_scores.constitution));
    let hit_points_gained =
        (i32::from(roll) + new_con).max(1) + (new_con - old_con) * i32::from(character.level);

    let (cantrips, spells) = spells(character, progression, def, choices, &mut errors);

    if !errors.is_empty() {
        return Err(errors);
    }
    next.level = def.level;
    next.proficiency_bonus = proficiency_bonus(def.level) as u8;
    next.max_hp = character.max_hp + hit_points_gained;
    next.hit_point_gains.push(roll);
    next.cantrips = cantrips;
    next.spells = spells;
    let mut features = def.features.clone();
    features.extend(subclass_features(
        progression,
        next.subclass_id.as_deref(),
        def.level,
    ));

    Ok(LevelUpOutcome {
        character: next,
        hit_points_gained,
        features,
    })
}
