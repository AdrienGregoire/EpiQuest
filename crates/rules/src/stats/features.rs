/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** features.rs
 */

//! What the SRD data does not give in a structured way: the spellcasting
//! ability of each class and the features that change derived stats
//! (Unarmored Defense, Dwarven Toughness...). Rules are data: they live in
//! `crates/rules/data/srd-2024-features.json`, not in the code.

use super::input::{SourcedModifier, StatModifier};
use crate::ability::Ability;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SRD_2024: &str = include_str!("../../data/srd-2024-features.json");

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrantedFeature {
    pub name: String,
    /// Level (class level for a class feature) at which it is gained.
    pub level: u8,
    pub modifiers: Vec<StatModifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureSet {
    #[serde(default)]
    pub spellcasting_ability: Option<Ability>,
    #[serde(default)]
    pub features: Vec<GrantedFeature>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureRules {
    pub format_version: u32,
    pub document: String,
    pub classes: BTreeMap<String, FeatureSet>,
    #[serde(default)]
    pub subclasses: BTreeMap<String, FeatureSet>,
    #[serde(default)]
    pub species: BTreeMap<String, FeatureSet>,
    #[serde(default)]
    pub feats: BTreeMap<String, FeatureSet>,
}

/// What a character has, to select the features that apply.
#[derive(Debug, Clone, Default)]
pub struct Selection<'a> {
    pub class: &'a str,
    pub subclass: Option<&'a str>,
    pub species: Option<&'a str>,
    pub feats: &'a [&'a str],
    pub level: u8,
}

static RULES: LazyLock<FeatureRules> =
    LazyLock::new(|| serde_json::from_str(SRD_2024).expect("srd-2024-features.json is valid"));

impl FeatureRules {
    /// Feature rules of the SRD 5.2, embedded in the binary.
    pub fn srd_2024() -> &'static FeatureRules {
        &RULES
    }

    pub fn spellcasting_ability(&self, class: &str) -> Option<Ability> {
        self.classes.get(class)?.spellcasting_ability
    }

    /// Stat modifiers granted at `selection.level`, with their source name.
    pub fn modifiers(&self, selection: &Selection) -> Vec<SourcedModifier> {
        let sets = [
            self.classes.get(selection.class),
            selection.subclass.and_then(|s| self.subclasses.get(s)),
            selection.species.and_then(|s| self.species.get(s)),
        ]
        .into_iter()
        .flatten()
        .chain(selection.feats.iter().filter_map(|f| self.feats.get(*f)));

        sets.flat_map(|set| &set.features)
            .filter(|f| f.level <= selection.level)
            .flat_map(|f| {
                f.modifiers.iter().map(|m| SourcedModifier {
                    source: f.name.clone(),
                    modifier: m.clone(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_rules_load() {
        let rules = FeatureRules::srd_2024();

        assert_eq!(rules.document, "srd-2024");
        assert_eq!(rules.classes.len(), 12);
        assert_eq!(rules.spellcasting_ability("wizard"), Some(Ability::Int));
        assert_eq!(rules.spellcasting_ability("fighter"), None);
    }

    #[test]
    fn features_depend_on_level() {
        let rules = FeatureRules::srd_2024();
        let at = |level| {
            rules.modifiers(&Selection {
                class: "sorcerer",
                subclass: Some("draconic-sorcery"),
                level,
                ..Default::default()
            })
        };

        assert!(at(2).is_empty());
        assert_eq!(at(3).len(), 2);
        assert_eq!(at(3)[0].source, "Draconic Resilience");
    }
}
