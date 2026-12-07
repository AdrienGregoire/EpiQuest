/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** model.rs
 */

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

pub const FORMAT_VERSION: u32 = 4;

pub const MAX_LEVEL: i16 = 5;

pub const SKILLS: [&str; 18] = [
    "Acrobatics",
    "Animal Handling",
    "Arcana",
    "Athletics",
    "Deception",
    "History",
    "Insight",
    "Intimidation",
    "Investigation",
    "Medicine",
    "Nature",
    "Perception",
    "Performance",
    "Persuasion",
    "Religion",
    "Sleight of Hand",
    "Stealth",
    "Survival",
];

pub const ABILITIES: [&str; 6] = [
    "Strength",
    "Dexterity",
    "Constitution",
    "Intelligence",
    "Wisdom",
    "Charisma",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spell {
    pub slug: String,
    pub name: String,
    pub level: i16,
    pub school: String,
    pub casting_time: String,
    pub range: String,
    pub duration: String,
    pub components: String,
    pub concentration: bool,
    pub ritual: bool,
    pub classes: Vec<String>,
    pub data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub slug: String,
    pub name: String,
    pub item_type: String,
    pub rarity: Option<String>,
    pub is_magic: bool,
    pub requires_attunement: bool,
    pub data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Monster {
    pub slug: String,
    pub name: String,
    pub challenge_rating: f64,
    pub size: String,
    pub monster_type: String,
    pub armor_class: i32,
    pub hit_points: i32,
    pub hit_dice: String,
    pub experience_points: i32,
    pub data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub name: String,
    pub desc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelFeature {
    pub level: i16,
    #[serde(flatten)]
    pub feature: Feature,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentEntry {
    pub name: String,
    pub quantity: i32,
    pub item_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentOption {
    pub label: String,
    pub items: Vec<EquipmentEntry>,
    pub gold: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillChoice {
    pub count: u8,
    pub from: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassLevel {
    pub level: i16,
    pub proficiency_bonus: i16,
    pub spell_slots: Vec<i16>,
    pub columns: BTreeMap<String, String>,
    pub features: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassData {
    pub caster_type: Option<String>,
    pub primary_ability: String,
    pub saving_throws: Vec<String>,
    pub skills: SkillChoice,
    pub weapon_proficiencies: String,
    pub armor_training: String,
    pub tool_proficiencies: Option<String>,
    pub hit_points_at_1st_level: String,
    pub hit_points_at_higher_levels: String,
    pub starting_equipment: Vec<EquipmentOption>,
    pub feature_options: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Class {
    pub slug: String,
    pub name: String,
    pub hit_die: i16,
    pub levels: Vec<ClassLevel>,
    pub data: ClassData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubclassData {
    pub desc: String,
    pub features: Vec<LevelFeature>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Subclass {
    pub slug: String,
    pub name: String,
    pub class_slug: String,
    pub data: SubclassData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackgroundData {
    pub desc: String,
    pub ability_scores: Vec<String>,
    pub skills: Vec<String>,
    pub tool_proficiency: Option<String>,
    pub feat: Option<String>,
    pub feat_slug: Option<String>,
    pub starting_equipment: Vec<EquipmentOption>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Background {
    pub slug: String,
    pub name: String,
    pub data: BackgroundData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpeciesData {
    pub desc: String,
    pub sizes: Vec<String>,
    pub traits: Vec<Feature>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Species {
    pub slug: String,
    pub name: String,
    pub speed: i32,
    pub size: String,
    pub data: SpeciesData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Condition {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatData {
    pub desc: String,
    pub benefits: Vec<String>,
    pub repeatable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feat {
    pub slug: String,
    pub name: String,
    pub feat_type: String,
    pub prerequisite: Option<String>,
    pub data: FeatData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub slug: String,
    pub chapter_slug: String,
    pub chapter: String,
    pub position: i16,
    pub name: String,
    pub description: String,
}

/// How much of an SRD entry the mapper could express in the effect format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    /// Every mechanic of the text is in `action`.
    Full,
    /// `action` is usable but some of the text is not modelled (see `notes`):
    /// the GM completes it during play.
    Partial,
    /// Nothing the engine can resolve: description only, handled by the GM.
    Manual,
    /// Written or corrected by hand in `data/srd/overrides/`.
    Curated,
}

/// A spell, weapon or monster action converted to the generic effect format.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MappedAction {
    /// `spell:fireball`, `weapon:dagger:thrown`, `monster:goblin-warrior:scimitar`.
    pub slug: String,
    pub source_kind: rules::effect::SourceKind,
    pub source_slug: String,
    pub name: String,
    pub coverage: Coverage,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// `None` when coverage is `manual`.
    pub action: Option<rules::Action>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileEntry {
    pub count: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub format_version: u32,
    pub document: String,
    pub document_name: String,
    pub source: String,
    pub source_url: Option<String>,
    pub license: String,
    pub generated_at: String,
    pub files: BTreeMap<String, FileEntry>,
    pub checksum: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub manifest: Manifest,
    pub classes: Vec<Class>,
    pub subclasses: Vec<Subclass>,
    pub backgrounds: Vec<Background>,
    pub species: Vec<Species>,
    pub spells: Vec<Spell>,
    pub items: Vec<Item>,
    pub monsters: Vec<Monster>,
    pub conditions: Vec<Condition>,
    pub feats: Vec<Feat>,
    pub rules: Vec<Rule>,
    pub actions: Vec<MappedAction>,
}

fn check_slugs<'a>(
    kind: &str,
    entries: impl Iterator<Item = (&'a str, &'a str)>,
    max_len: usize,
    errors: &mut Vec<String>,
) {
    let mut seen = HashSet::new();

    for (slug, name) in entries {
        if slug.is_empty() || slug.len() > max_len {
            errors.push(format!("{kind}: invalid slug '{slug}'"));
        }
        if name.trim().is_empty() || name.len() > max_len {
            errors.push(format!("{kind} '{slug}': invalid name '{name}'"));
        }
        if !seen.insert(slug) {
            errors.push(format!("{kind}: duplicate slug '{slug}'"));
        }
    }
}

fn check_equipment(
    owner: &str,
    options: &[EquipmentOption],
    items: &HashSet<&str>,
    errors: &mut Vec<String>,
) {
    for option in options {
        if option.gold < 0 {
            errors.push(format!("{owner} option {}: negative gold", option.label));
        }
        for entry in &option.items {
            let slugs = entry.item_slug.iter().chain(entry.choices.iter());

            if entry.quantity <= 0 {
                errors.push(format!("{owner}: invalid quantity for '{}'", entry.name));
            }
            for slug in slugs.filter(|s| !items.contains(s.as_str())) {
                errors.push(format!("{owner}: unknown item '{slug}'"));
            }
        }
    }
}

fn check_skills(owner: &str, skills: &[String], errors: &mut Vec<String>) {
    for skill in skills.iter().filter(|s| !SKILLS.contains(&s.as_str())) {
        errors.push(format!("{owner}: unknown skill '{skill}'"));
    }
}

impl Snapshot {
    fn validate_classes(&self, items: &HashSet<&str>, errors: &mut Vec<String>) {
        let expected: Vec<i16> = (1..=MAX_LEVEL).collect();

        for c in &self.classes {
            let owner = format!("class '{}'", c.slug);
            let levels: Vec<i16> = c.levels.iter().map(|l| l.level).collect();

            if ![6, 8, 10, 12].contains(&c.hit_die) {
                errors.push(format!("{owner}: invalid hit die {}", c.hit_die));
            }
            if levels != expected {
                errors.push(format!("{owner}: levels {levels:?}, expected {expected:?}"));
            }
            for l in &c.levels {
                if !(2..=6).contains(&l.proficiency_bonus) || l.spell_slots.len() != 9 {
                    errors.push(format!("{owner} level {}: invalid table", l.level));
                }
            }
            let skills = &c.data.skills;
            if skills.count == 0 || usize::from(skills.count) > skills.from.len() {
                errors.push(format!("{owner}: invalid skill choice"));
            }
            check_skills(&owner, &skills.from, errors);
            check_equipment(&owner, &c.data.starting_equipment, items, errors);
        }
        let classes: HashSet<&str> = self.classes.iter().map(|c| c.slug.as_str()).collect();

        for s in &self.subclasses {
            if !classes.contains(s.class_slug.as_str()) {
                errors.push(format!(
                    "subclass '{}': unknown class '{}'",
                    s.slug, s.class_slug
                ));
            }
        }
    }

    fn validate_origins(&self, items: &HashSet<&str>, errors: &mut Vec<String>) {
        let feats: HashSet<&str> = self.feats.iter().map(|f| f.slug.as_str()).collect();

        for b in &self.backgrounds {
            let owner = format!("background '{}'", b.slug);

            if let Some(feat) = &b.data.feat_slug
                && !feats.contains(feat.as_str())
            {
                errors.push(format!("{owner}: unknown feat '{feat}'"));
            }

            check_skills(&owner, &b.data.skills, errors);
            check_equipment(&owner, &b.data.starting_equipment, items, errors);
            for ability in &b.data.ability_scores {
                if !ABILITIES.contains(&ability.as_str()) {
                    errors.push(format!("{owner}: unknown ability '{ability}'"));
                }
            }
        }
        for s in &self.species {
            if s.speed <= 0 || s.size.is_empty() || s.size.len() > 20 {
                errors.push(format!("species '{}': invalid speed/size", s.slug));
            }
        }
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let items: HashSet<&str> = self.items.iter().map(|i| i.slug.as_str()).collect();

        check_slugs(
            "class",
            self.classes
                .iter()
                .map(|c| (c.slug.as_str(), c.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "subclass",
            self.subclasses
                .iter()
                .map(|s| (s.slug.as_str(), s.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "background",
            self.backgrounds
                .iter()
                .map(|b| (b.slug.as_str(), b.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "species",
            self.species
                .iter()
                .map(|s| (s.slug.as_str(), s.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "spell",
            self.spells
                .iter()
                .map(|s| (s.slug.as_str(), s.name.as_str())),
            150,
            &mut errors,
        );
        check_slugs(
            "item",
            self.items
                .iter()
                .map(|i| (i.slug.as_str(), i.name.as_str())),
            150,
            &mut errors,
        );
        check_slugs(
            "monster",
            self.monsters
                .iter()
                .map(|m| (m.slug.as_str(), m.name.as_str())),
            150,
            &mut errors,
        );
        check_slugs(
            "condition",
            self.conditions
                .iter()
                .map(|c| (c.slug.as_str(), c.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "feat",
            self.feats
                .iter()
                .map(|f| (f.slug.as_str(), f.name.as_str())),
            100,
            &mut errors,
        );
        check_slugs(
            "rule",
            self.rules
                .iter()
                .map(|r| (r.slug.as_str(), r.name.as_str())),
            150,
            &mut errors,
        );
        self.validate_classes(&items, &mut errors);
        self.validate_origins(&items, &mut errors);
        self.validate_catalog(&mut errors);
        self.validate_actions(&mut errors);
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    fn validate_actions(&self, errors: &mut Vec<String>) {
        use rules::effect::SourceKind;

        let spells: HashSet<&str> = self.spells.iter().map(|s| s.slug.as_str()).collect();
        let items: HashSet<&str> = self.items.iter().map(|i| i.slug.as_str()).collect();
        let monsters: HashSet<&str> = self.monsters.iter().map(|m| m.slug.as_str()).collect();
        let mut seen = HashSet::new();

        for a in &self.actions {
            let owner = format!("action '{}'", a.slug);
            let source_exists = match a.source_kind {
                SourceKind::Spell => spells.contains(a.source_slug.as_str()),
                SourceKind::Weapon | SourceKind::Item => items.contains(a.source_slug.as_str()),
                SourceKind::Monster => monsters.contains(a.source_slug.as_str()),
                SourceKind::Feature => true,
            };

            if !seen.insert(a.slug.as_str()) || a.slug.len() > 200 || a.name.len() > 150 {
                errors.push(format!("{owner}: duplicate or too long slug/name"));
            }
            if !source_exists {
                errors.push(format!("{owner}: unknown source '{}'", a.source_slug));
            }
            match (&a.action, a.coverage) {
                (None, Coverage::Manual) => {}
                (None, _) | (Some(_), Coverage::Manual) => {
                    errors.push(format!("{owner}: action must be empty exactly when manual"))
                }
                (Some(action), _) => {
                    if let Err(errs) = action.validate() {
                        for e in errs {
                            errors.push(format!("{owner}: {e}"));
                        }
                    }
                }
            }
        }
    }

    fn validate_catalog(&self, errors: &mut Vec<String>) {
        let classes: HashSet<&str> = self.classes.iter().map(|c| c.slug.as_str()).collect();

        for s in &self.spells {
            if !(0..=9).contains(&s.level) || s.school.is_empty() || s.school.len() > 50 {
                errors.push(format!("spell '{}': invalid level/school", s.slug));
            }
            for class in s.classes.iter().filter(|c| !classes.contains(c.as_str())) {
                errors.push(format!("spell '{}': unknown class '{class}'", s.slug));
            }
        }
        for i in &self.items {
            if i.item_type.is_empty() || i.item_type.len() > 50 {
                errors.push(format!("item '{}': invalid item_type", i.slug));
            }
            if i.requires_attunement && !i.is_magic {
                errors.push(format!("item '{}': attunement on a mundane item", i.slug));
            }
        }
        for m in &self.monsters {
            if !(0.0..=30.0).contains(&m.challenge_rating) {
                errors.push(format!("monster '{}': invalid CR", m.slug));
            }
            if m.size.is_empty() || m.size.len() > 20 || m.monster_type.len() > 50 {
                errors.push(format!("monster '{}': invalid size/type", m.slug));
            }
            if m.armor_class <= 0 || m.hit_points <= 0 || m.experience_points < 0 {
                errors.push(format!("monster '{}': invalid AC/HP/XP", m.slug));
            }
        }
        for f in &self.feats {
            if f.feat_type.is_empty() || f.feat_type.len() > 30 {
                errors.push(format!("feat '{}': invalid feat_type", f.slug));
            }
        }
        for r in &self.rules {
            if r.chapter_slug.is_empty() || r.chapter.len() > 100 || r.position < 0 {
                errors.push(format!("rule '{}': invalid chapter/position", r.slug));
            }
        }
    }

    pub fn unresolved_equipment(&self) -> Vec<String> {
        let class_options = self
            .classes
            .iter()
            .map(|c| (format!("class {}", c.slug), &c.data.starting_equipment));
        let background_options = self
            .backgrounds
            .iter()
            .map(|b| (format!("background {}", b.slug), &b.data.starting_equipment));

        class_options
            .chain(background_options)
            .flat_map(|(owner, options)| {
                options.iter().flat_map(move |o| {
                    let owner = owner.clone();
                    o.items
                        .iter()
                        .filter(|e| e.item_slug.is_none() && e.choices.is_empty())
                        .map(move |e| format!("{owner} ({}): {}", o.label, e.name))
                })
            })
            .collect()
    }
}
