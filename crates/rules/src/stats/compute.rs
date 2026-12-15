/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** compute.rs
 */

//! Derived stats of a character, following the SRD 5.2 rules.

use super::input::{
    ArmorCategory, CharacterInput, Equipment, HitPointRule, SourcedModifier, StatModifier,
};
use super::output::{
    AbilityStats, Breakdown, Carrying, DerivedStats, SpellcastingStats, StatsError,
};
use crate::ability::Ability;

/// Score 10-11 gives +0; every 2 points above or below change it by 1.
pub fn ability_modifier(score: u8) -> i32 {
    (i32::from(score) - 10).div_euclid(2)
}

/// +2 at level 1, +1 every 4 levels (+3 at 5, +4 at 9, +5 at 13, +6 at 17).
pub fn proficiency_bonus(level: u8) -> i32 {
    2 + (i32::from(level.max(1)) - 1) / 4
}

/// Hit points gained at each level after the first with the fixed value.
pub fn average_hit_die(hit_die: u8) -> i32 {
    i32::from(hit_die) / 2 + 1
}

fn check(input: &CharacterInput) -> Vec<StatsError> {
    let mut errors = Vec::new();
    let mut error = |field: &str, message: String| {
        errors.push(StatsError {
            field: field.to_string(),
            message,
        })
    };

    if !(1..=20).contains(&input.level) {
        error(
            "level",
            format!("level {} is not between 1 and 20", input.level),
        );
    }
    for ability in Ability::ALL {
        let score = input.abilities.score(ability);
        if !(1..=30).contains(&score) {
            error(
                &format!("abilities.{}", format!("{ability:?}").to_lowercase()),
                format!("score {score} is not between 1 and 30"),
            );
        }
    }
    if ![6, 8, 10, 12].contains(&input.class.hit_die) {
        error(
            "class.hit_die",
            format!("d{} is not a hit die", input.class.hit_die),
        );
    }
    if let HitPointRule::Rolled { rolls } = &input.hit_points {
        let expected = usize::from(input.level.saturating_sub(1));
        if rolls.len() != expected {
            error(
                "hit_points.rolls",
                format!(
                    "{} rolls given, level {} needs {expected}",
                    rolls.len(),
                    input.level
                ),
            );
        }
        if let Some(roll) = rolls
            .iter()
            .find(|r| !(1..=input.class.hit_die).contains(r))
        {
            error(
                "hit_points.rolls",
                format!("{roll} is not a d{} result", input.class.hit_die),
            );
        }
    }
    if let Some(sc) = &input.class.spellcasting
        && sc.slots.len() != 9
    {
        error(
            "class.spellcasting.slots",
            "9 values expected (spell levels 1 to 9)".into(),
        );
    }
    let worn = |shield: bool| {
        input
            .equipment
            .iter()
            .filter(|e| e.equipped)
            .filter(|e| {
                e.armor
                    .as_ref()
                    .is_some_and(|a| (a.category == ArmorCategory::Shield) == shield)
            })
            .count()
    };
    if worn(false) > 1 {
        error("equipment", "only one armor can be worn at a time".into());
    }
    if worn(true) > 1 {
        error(
            "equipment",
            "only one shield can be wielded at a time".into(),
        );
    }
    for (i, item) in input.equipment.iter().enumerate() {
        if !item.weight_lb.is_finite() || item.weight_lb < 0.0 {
            error(
                &format!("equipment[{i}].weight_lb"),
                "weight must be >= 0".into(),
            );
        }
    }
    errors
}

fn worn(input: &CharacterInput, shield: bool) -> Option<&Equipment> {
    input.equipment.iter().find(|e| {
        e.equipped
            && e.armor
                .as_ref()
                .is_some_and(|a| (a.category == ArmorCategory::Shield) == shield)
    })
}

fn modifiers(input: &CharacterInput) -> impl Iterator<Item = (&str, &StatModifier)> {
    input
        .modifiers
        .iter()
        .map(|SourcedModifier { source, modifier }| (source.as_str(), modifier))
}

/// The best base AC available (armor, unarmored, Unarmored Defense...), then
/// the shield and the flat bonuses.
fn armor_class(input: &CharacterInput, warnings: &mut Vec<String>) -> Breakdown {
    let m = |a: Ability| ability_modifier(input.abilities.score(a));
    let armor = worn(input, false);
    let shield = worn(input, true);
    let mut candidates: Vec<Breakdown> = Vec::new();

    if let Some(item) = armor {
        let stats = item.armor.as_ref().expect("worn() only returns armor");
        let mut ac = Breakdown::default();

        ac.add(item.name.clone(), stats.base_ac);
        if stats.adds_dex {
            let dex = stats
                .dex_cap
                .map_or(m(Ability::Dex), |cap| m(Ability::Dex).min(cap));
            ac.add("Dexterity", dex);
        }
        candidates.push(ac);
    } else {
        let mut unarmored = Breakdown::default();

        unarmored.add("Unarmored", 10);
        unarmored.add("Dexterity", m(Ability::Dex));
        candidates.push(unarmored);
        for (source, modifier) in modifiers(input) {
            if let StatModifier::ArmorClassFormula {
                base,
                abilities,
                shield_allowed,
            } = modifier
                && (shield.is_none() || *shield_allowed)
            {
                let mut ac = Breakdown::default();
                ac.add(source, *base);
                for ability in abilities {
                    ac.add(ability.name(), m(*ability));
                }
                candidates.push(ac);
            }
        }
    }
    // Several formulas never stack: the best one is used.
    let mut ac = candidates
        .into_iter()
        .reduce(|best, c| if c.total > best.total { c } else { best })
        .unwrap_or_default();

    if let Some(item) = shield {
        ac.add(
            item.name.clone(),
            item.armor.as_ref().map_or(2, |a| a.base_ac),
        );
    }
    for (source, modifier) in modifiers(input) {
        if let StatModifier::ArmorClassBonus {
            value,
            requires_armor,
        } = modifier
            && (!requires_armor || armor.is_some())
        {
            ac.add(source, *value);
        }
    }
    for item in armor.iter().chain(shield.iter()) {
        let category = item.armor.as_ref().map(|a| a.category);
        if category.is_some_and(|c| !input.class.armor_training.contains(&c)) {
            warnings.push(format!(
                "{}: no training with this armor (Disadvantage on Strength and Dexterity d20 tests, no spellcasting)",
                item.name
            ));
        }
    }
    ac
}

fn hit_point_maximum(input: &CharacterInput) -> Breakdown {
    let con = ability_modifier(input.abilities.score(Ability::Con));
    let die = input.class.hit_die;
    let mut hp = Breakdown::default();

    // At least 1 hit point is gained at each level, whatever the Constitution.
    hp.add(
        format!("Level 1: d{die} maximum {die} + CON {con}"),
        (i32::from(die) + con).max(1),
    );
    for level in 2..=input.level {
        let (value, how) = match &input.hit_points {
            HitPointRule::Average => (average_hit_die(die), "average"),
            HitPointRule::Rolled { rolls } => (
                rolls
                    .get(usize::from(level) - 2)
                    .map_or(average_hit_die(die), |r| i32::from(*r)),
                "rolled",
            ),
        };
        hp.add(
            format!("Level {level}: {value} ({how}) + CON {con}"),
            (value + con).max(1),
        );
    }
    for (source, modifier) in modifiers(input) {
        if let StatModifier::HitPointsPerLevel { value } = modifier {
            hp.add(
                format!("{source} ({value} × level {})", input.level),
                value * i32::from(input.level),
            );
        }
    }
    hp.total = hp.total.max(1);
    hp
}

fn abilities(input: &CharacterInput, proficiency: i32) -> Vec<AbilityStats> {
    Ability::ALL
        .into_iter()
        .map(|ability| {
            let score = input.abilities.score(ability);
            let modifier = ability_modifier(score);
            let proficient = input.class.saving_throws.contains(&ability)
                || modifiers(input).any(|(_, m)| {
                    matches!(m, StatModifier::SavingThrowProficiency { ability: a } if *a == ability)
                });
            let mut save = Breakdown::default();

            save.add(format!("{} modifier", ability.name()), modifier);
            if proficient {
                save.add("Proficiency", proficiency);
            }
            for (source, m) in modifiers(input) {
                if let StatModifier::SavingThrowBonus { ability: only, value } = m
                    && only.is_none_or(|a| a == ability)
                {
                    save.add(source, *value);
                }
            }
            AbilityStats {
                ability,
                score,
                modifier,
                saving_throw: save,
                saving_throw_proficient: proficient,
            }
        })
        .collect()
}

fn initiative(input: &CharacterInput, proficiency: i32) -> Breakdown {
    let mut init = Breakdown::default();

    init.add(
        "Dexterity",
        ability_modifier(input.abilities.score(Ability::Dex)),
    );
    for (source, modifier) in modifiers(input) {
        match modifier {
            StatModifier::InitiativeBonus { value } => init.add(source, *value),
            StatModifier::InitiativeProficiency => init.add(source, proficiency),
            _ => {}
        }
    }
    init
}

fn round_lb(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn carrying(input: &CharacterInput, warnings: &mut Vec<String>) -> Carrying {
    let items: f64 = input
        .equipment
        .iter()
        .map(|e| e.weight_lb * f64::from(e.quantity))
        .sum();
    let coins = input.currency.coins() as f64 / 50.0;
    let strength = f64::from(input.abilities.str);
    let factor = input.size.capacity_factor();
    let weight_lb = round_lb(items + coins);
    let capacity_lb = strength * 15.0 * factor;

    if weight_lb > capacity_lb {
        warnings.push(format!(
            "carrying {weight_lb} lb, more than the capacity of {capacity_lb} lb"
        ));
    }
    Carrying {
        weight_lb,
        capacity_lb,
        push_drag_lift_lb: strength * 30.0 * factor,
        over_capacity: weight_lb > capacity_lb,
    }
}

/// Computes every derived stat, or explains why the input is invalid.
pub fn compute(input: &CharacterInput) -> Result<DerivedStats, Vec<StatsError>> {
    let errors = check(input);
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut warnings = Vec::new();
    let proficiency = proficiency_bonus(input.level);
    let armor = worn(input, false).and_then(|e| e.armor.as_ref().map(|a| (e, a)));
    let mut speed_penalty_ft = 0;

    if let Some((item, stats)) = armor
        && let Some(required) = stats.strength_required
        && input.abilities.str < required
    {
        speed_penalty_ft = 10;
        warnings.push(format!(
            "{}: Strength {required} required, speed reduced by 10 ft",
            item.name
        ));
    }
    let spellcasting = input.class.spellcasting.as_ref().map(|sc| {
        let modifier = ability_modifier(input.abilities.score(sc.ability));
        SpellcastingStats {
            ability: sc.ability,
            save_dc: 8 + proficiency + modifier,
            attack_bonus: proficiency + modifier,
            slots: sc.slots.clone(),
        }
    });

    Ok(DerivedStats {
        level: input.level,
        proficiency_bonus: proficiency,
        abilities: abilities(input, proficiency),
        armor_class: armor_class(input, &mut warnings),
        hit_point_maximum: hit_point_maximum(input),
        initiative: initiative(input, proficiency),
        spellcasting,
        carrying: carrying(input, &mut warnings),
        speed_penalty_ft,
        stealth_disadvantage: armor.is_some_and(|(_, a)| a.stealth_disadvantage),
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_round_down() {
        let expected = [
            (1, -5),
            (3, -4),
            (8, -1),
            (9, -1),
            (10, 0),
            (11, 0),
            (12, 1),
            (15, 2),
            (20, 5),
            (30, 10),
        ];

        for (score, modifier) in expected {
            assert_eq!(ability_modifier(score), modifier, "score {score}");
        }
    }

    #[test]
    fn proficiency_by_level() {
        let expected = [
            (1, 2),
            (4, 2),
            (5, 3),
            (8, 3),
            (9, 4),
            (13, 5),
            (17, 6),
            (20, 6),
        ];

        for (level, bonus) in expected {
            assert_eq!(proficiency_bonus(level), bonus, "level {level}");
        }
    }

    #[test]
    fn average_hit_dice() {
        assert_eq!([6, 8, 10, 12].map(average_hit_die), [4, 5, 6, 7]);
    }
}
