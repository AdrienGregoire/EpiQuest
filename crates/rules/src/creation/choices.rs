/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** choices.rs
 */


use super::data::{BackgroundDef, ClassDef, RulesData, SpeciesDef};
use super::draft::CreationDraft;
use super::error::CreationError;
use crate::ability::Ability;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SKILLS: [&str; 18] = [
    "acrobatics",
    "animal-handling",
    "arcana",
    "athletics",
    "deception",
    "history",
    "insight",
    "intimidation",
    "investigation",
    "medicine",
    "nature",
    "perception",
    "performance",
    "persuasion",
    "religion",
    "sleight-of-hand",
    "stealth",
    "survival",
];

pub const MAGIC_INITIATE_CLASSES: [&str; 3] = ["cleric", "druid", "wizard"];
pub const MAGIC_INITIATE: &str = "magic-initiate";
pub const SKILLED: &str = "skilled";

const SPELLCASTING_ABILITIES: [Ability; 3] = [Ability::Int, Ability::Wis, Ability::Cha];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SpeciesChoices {
    pub draconic_ancestry: Option<String>,
    pub lineage: Option<String>,
    pub lineage_ability: Option<Ability>,
    pub giant_ancestry: Option<String>,
    pub fiendish_legacy: Option<String>,
    pub keen_senses: Option<String>,
    pub skillful: Option<String>,
    pub versatile_feat: Option<String>,
    pub skilled: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClassChoices {
    pub weapon_masteries: Vec<String>,
    pub fighting_style: Option<String>,
    pub expertise: Vec<String>,
    pub divine_order: Option<String>,
    pub primal_order: Option<String>,
    pub eldritch_invocation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MagicInitiateChoice {
    pub class: String,
    pub ability: Ability,
    pub cantrips: Vec<String>,
    pub spell: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LevelOneChoices {
    pub size: Option<String>,
    pub species: SpeciesChoices,
    pub class: ClassChoices,
    pub spellbook: Vec<String>,
    pub magic_initiate: Vec<MagicInitiateChoice>,
}

struct Checker<'a> {
    errors: &'a mut Vec<CreationError>,
}

impl Checker<'_> {
    fn push(&mut self, error: CreationError) {
        self.errors.push(error);
    }

    fn option(&mut self, choice: &'static str, value: &Option<String>, options: Option<&[String]>) {
        match (value, options) {
            (None, Some(_)) => self.push(CreationError::MissingChoice(choice)),
            (Some(_), None) => self.push(CreationError::UnexpectedChoice(choice)),
            (Some(v), Some(options)) if !options.iter().any(|o| o.eq_ignore_ascii_case(v)) => self
                .push(CreationError::InvalidOption {
                    choice,
                    value: v.clone(),
                }),
            _ => {}
        }
    }

    fn count(&mut self, choice: &'static str, values: &[String], expected: usize) {
        if values.len() != expected {
            self.push(CreationError::WrongChoiceCount {
                choice,
                expected,
                got: values.len(),
            });
        }
        let mut seen = HashSet::new();
        for v in values {
            if !seen.insert(v) {
                self.push(CreationError::DuplicateChoice {
                    choice,
                    value: v.clone(),
                });
            }
        }
    }

    fn grant_skill(&mut self, skill: &str, skills: &mut Vec<String>) {
        if !SKILLS.contains(&skill) {
            self.push(CreationError::UnknownSkill(skill.to_string()));
        } else if skills.iter().any(|s| s == skill) {
            self.push(CreationError::DuplicateSkill(skill.to_string()));
        } else {
            skills.push(skill.to_string());
        }
    }
}

fn check_size(c: &mut Checker, species: &SpeciesDef, size: &Option<String>) {
    match size {
        None if species.sizes.len() > 1 => c.push(CreationError::MissingChoice("size")),
        Some(s) if !species.sizes.iter().any(|o| o.eq_ignore_ascii_case(s)) => {
            c.push(CreationError::InvalidOption {
                choice: "size",
                value: s.clone(),
            })
        }
        _ => {}
    }
}

fn check_versatile(
    c: &mut Checker,
    data: &RulesData,
    species: &SpeciesDef,
    background: &BackgroundDef,
    feat: &Option<String>,
) {
    match (feat, species.traits.versatile) {
        (None, true) => c.push(CreationError::MissingChoice("versatile feat")),
        (Some(_), false) => c.push(CreationError::UnexpectedChoice("versatile feat")),
        (Some(id), true) => match data.feat(id) {
            None => c.push(CreationError::InvalidOption {
                choice: "versatile feat",
                value: id.clone(),
            }),
            Some(f) if !f.is_origin => c.push(CreationError::NotAnOriginFeat(id.clone())),
            Some(f) if !f.repeatable && background.origin_feat.as_deref() == Some(id) => {
                c.push(CreationError::FeatAlreadyTaken(id.clone()))
            }
            Some(_) => {}
        },
        (None, false) => {}
    }
}

fn check_species(
    c: &mut Checker,
    data: &RulesData,
    species: &SpeciesDef,
    background: &BackgroundDef,
    choices: &SpeciesChoices,
    skills: &mut Vec<String>,
) {
    let traits = &species.traits;

    c.option(
        "draconic ancestry",
        &choices.draconic_ancestry,
        traits.draconic_ancestry.as_deref(),
    );
    c.option("lineage", &choices.lineage, traits.lineage.as_deref());
    c.option(
        "giant ancestry",
        &choices.giant_ancestry,
        traits.giant_ancestry.as_deref(),
    );
    c.option(
        "fiendish legacy",
        &choices.fiendish_legacy,
        traits.fiendish_legacy.as_deref(),
    );
    c.option(
        "keen senses",
        &choices.keen_senses,
        traits.keen_senses.as_deref(),
    );
    match (choices.lineage_ability, traits.lineage_has_ability) {
        (None, true) => c.push(CreationError::MissingChoice("lineage ability")),
        (Some(_), false) => c.push(CreationError::UnexpectedChoice("lineage ability")),
        (Some(a), true) if !SPELLCASTING_ABILITIES.contains(&a) => {
            c.push(CreationError::InvalidAbility {
                choice: "lineage ability",
                ability: a,
            })
        }
        _ => {}
    }
    if let Some(skill) = choices
        .keen_senses
        .as_deref()
        .filter(|_| traits.keen_senses.is_some())
    {
        c.grant_skill(skill, skills);
    }
    match (&choices.skillful, traits.skillful) {
        (None, true) => c.push(CreationError::MissingChoice("skillful")),
        (Some(_), false) => c.push(CreationError::UnexpectedChoice("skillful")),
        (Some(skill), true) => c.grant_skill(skill, skills),
        (None, false) => {}
    }
    check_versatile(c, data, species, background, &choices.versatile_feat);
    let takes_skilled = choices.versatile_feat.as_deref() == Some(SKILLED);
    if takes_skilled {
        c.count("skilled", &choices.skilled, 3);
        for p in &choices.skilled {
            if SKILLS.contains(&p.as_str()) {
                c.grant_skill(p, skills);
            }
        }
    } else if !choices.skilled.is_empty() {
        c.push(CreationError::UnexpectedChoice("skilled"));
    }
}

fn check_class(
    c: &mut Checker,
    data: &RulesData,
    class: &ClassDef,
    choices: &ClassChoices,
    skills: &[String],
) {
    match class.weapon_mastery {
        Some(wm) => {
            c.count(
                "weapon masteries",
                &choices.weapon_masteries,
                usize::from(wm.count),
            );
            for id in &choices.weapon_masteries {
                match data.item(id).and_then(|i| i.weapon_melee) {
                    None => c.push(CreationError::NotAWeapon(id.clone())),
                    Some(false) if wm.melee_only => {
                        c.push(CreationError::NotAMeleeWeapon(id.clone()))
                    }
                    Some(_) => {}
                }
            }
        }
        None if !choices.weapon_masteries.is_empty() => {
            c.push(CreationError::UnexpectedChoice("weapon masteries"))
        }
        None => {}
    }
    match (&choices.fighting_style, class.fighting_style) {
        (None, true) => c.push(CreationError::MissingChoice("fighting style")),
        (Some(_), false) => c.push(CreationError::UnexpectedChoice("fighting style")),
        (Some(id), true) if !data.feat(id).is_some_and(|f| f.is_fighting_style) => {
            c.push(CreationError::NotAFightingStyle(id.clone()))
        }
        _ => {}
    }
    match class.expertise_count {
        Some(n) => {
            c.count("expertise", &choices.expertise, usize::from(n));
            for skill in &choices.expertise {
                if !skills.contains(skill) {
                    c.push(CreationError::ExpertiseWithoutProficiency(skill.clone()));
                }
            }
        }
        None if !choices.expertise.is_empty() => {
            c.push(CreationError::UnexpectedChoice("expertise"))
        }
        None => {}
    }
    c.option(
        "divine order",
        &choices.divine_order,
        class.divine_order.as_deref(),
    );
    c.option(
        "primal order",
        &choices.primal_order,
        class.primal_order.as_deref(),
    );
    c.option(
        "eldritch invocation",
        &choices.eldritch_invocation,
        class.eldritch_invocations.as_deref(),
    );
}

fn check_spellbook(c: &mut Checker, class: &ClassDef, draft: &CreationDraft) {
    let book = &draft.choices.spellbook;
    let grimoire = class
        .spellcasting
        .as_ref()
        .and_then(|sc| sc.grimoire_size.map(|n| (n, &sc.spell_list)));

    match grimoire {
        Some((size, list)) => {
            c.count("spellbook", book, size);
            for spell in book {
                if !list.contains(spell) {
                    c.push(CreationError::SpellNotAllowed {
                        kind: "spellbook",
                        name: spell.clone(),
                    });
                }
            }
            for spell in &draft.spells {
                if !book.contains(spell) {
                    c.push(CreationError::SpellNotInSpellbook(spell.clone()));
                }
            }
        }
        None if !book.is_empty() => c.push(CreationError::UnexpectedChoice("spellbook")),
        None => {}
    }
}

fn check_magic_initiate(
    c: &mut Checker,
    data: &RulesData,
    background: &BackgroundDef,
    draft: &CreationDraft,
) {
    let picks = &draft.choices.magic_initiate;
    let mut expected: Vec<Option<&str>> = Vec::new();

    if let Some(class) = background.magic_initiate_class.as_deref() {
        expected.push(Some(class));
    }
    if draft.choices.species.versatile_feat.as_deref() == Some(MAGIC_INITIATE) {
        expected.push(None);
    }
    if picks.len() != expected.len() {
        c.push(CreationError::WrongChoiceCount {
            choice: "magic initiate",
            expected: expected.len(),
            got: picks.len(),
        });
        return;
    }
    let mut lists = HashSet::new();
    for (pick, fixed) in picks.iter().zip(expected) {
        let allowed = fixed.map_or(MAGIC_INITIATE_CLASSES.contains(&pick.class.as_str()), |f| {
            f == pick.class
        });
        if !allowed || !lists.insert(pick.class.as_str()) {
            c.push(CreationError::InvalidOption {
                choice: "magic initiate class",
                value: pick.class.clone(),
            });
            continue;
        }
        if !SPELLCASTING_ABILITIES.contains(&pick.ability) {
            c.push(CreationError::InvalidAbility {
                choice: "magic initiate ability",
                ability: pick.ability,
            });
        }
        let Some(sc) = data
            .class(&pick.class)
            .and_then(|cl| cl.spellcasting.as_ref())
        else {
            continue;
        };
        c.count("magic initiate cantrips", &pick.cantrips, 2);
        for cantrip in &pick.cantrips {
            if !sc.cantrip_list.contains(cantrip) {
                c.push(CreationError::SpellNotAllowed {
                    kind: "magic initiate cantrips",
                    name: cantrip.clone(),
                });
            }
        }
        if !sc.spell_list.contains(&pick.spell) {
            c.push(CreationError::SpellNotAllowed {
                kind: "magic initiate spell",
                name: pick.spell.clone(),
            });
        }
    }
}

pub(super) fn validate_choices(
    data: &RulesData,
    draft: &CreationDraft,
    species: &SpeciesDef,
    class: &ClassDef,
    background: &BackgroundDef,
    skills: &mut Vec<String>,
    errors: &mut Vec<CreationError>,
) -> Vec<String> {
    let mut c = Checker { errors };
    let choices = &draft.choices;

    check_size(&mut c, species, &choices.size);
    check_species(&mut c, data, species, background, &choices.species, skills);
    check_class(&mut c, data, class, &choices.class, skills);
    check_spellbook(&mut c, class, draft);
    check_magic_initiate(&mut c, data, background, draft);

    [
        background.origin_feat.clone(),
        choices.species.versatile_feat.clone(),
        choices.class.fighting_style.clone(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
