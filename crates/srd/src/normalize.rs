/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** normalize.rs
 */

use crate::creation::{
    ItemIndex, canonical, markdown_table, parse_equipment, parse_skill_choice, parse_skills,
    slugify, split_list,
};
use crate::error::{Result, SrdError};
use crate::model::{
    ABILITIES, Background, BackgroundData, Class, ClassData, ClassLevel, Condition, Feat, FeatData,
    Feature, Item, LevelFeature, MAX_LEVEL, Monster, Rule, Species, SpeciesData, Spell, Subclass,
    SubclassData,
};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

const DROPPED_FIELDS: [&str; 3] = ["key", "document", "crossreferences"];
const SIZES: [&str; 6] = ["Tiny", "Small", "Medium", "Large", "Huge", "Gargantuan"];

fn err(kind: &'static str, key: &str, reason: impl Into<String>) -> SrdError {
    SrdError::Normalize {
        kind,
        key: key.to_string(),
        reason: reason.into(),
    }
}

fn key_of(raw: &Value) -> &str {
    raw.get("key").and_then(Value::as_str).unwrap_or("<no key>")
}

pub fn slug_from_key(key: &str, document: &str) -> String {
    key.strip_prefix(&format!("{document}_"))
        .unwrap_or(key)
        .to_string()
}

fn str_field(raw: &Value, field: &str) -> Option<String> {
    raw.get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn named_field(raw: &Value, field: &str) -> Option<String> {
    raw.get(field).and_then(|v| str_field(v, "name"))
}

fn required(kind: &'static str, raw: &Value, value: Option<String>, field: &str) -> Result<String> {
    value.ok_or_else(|| err(kind, key_of(raw), format!("missing field '{field}'")))
}

fn clean_data(raw: &Value) -> Value {
    let mut map: Map<String, Value> = raw.as_object().cloned().unwrap_or_default();

    for field in DROPPED_FIELDS {
        map.remove(field);
    }
    Value::Object(map)
}

fn base(kind: &'static str, raw: &Value, document: &str) -> Result<(String, String)> {
    let key = raw
        .get("key")
        .and_then(Value::as_str)
        .ok_or_else(|| err(kind, "<no key>", "missing field 'key'"))?;
    let name = required(kind, raw, str_field(raw, "name"), "name")?;

    Ok((slug_from_key(key, document), name))
}

fn sort_by_slug<T>(mut entries: Vec<T>, slug: impl Fn(&T) -> &str) -> Vec<T> {
    entries.sort_by(|a, b| slug(a).cmp(slug(b)));
    entries
}

fn array<'a>(raw: &'a Value, field: &str) -> &'a [Value] {
    raw.get(field)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

pub fn spells(raws: &[Value], document: &str) -> Result<Vec<Spell>> {
    let mut out = Vec::with_capacity(raws.len());

    for raw in raws {
        let (slug, name) = base("spell", raw, document)?;
        let level = raw
            .get("level")
            .and_then(Value::as_i64)
            .ok_or_else(|| err("spell", key_of(raw), "missing field 'level'"))?;
        let flag = |f: &str| raw.get(f).and_then(Value::as_bool).unwrap_or(false);
        let components: Vec<&str> = [("V", "verbal"), ("S", "somatic"), ("M", "material")]
            .into_iter()
            .filter(|(_, field)| flag(field))
            .map(|(letter, _)| letter)
            .collect();
        let mut classes: Vec<String> = array(raw, "classes")
            .iter()
            .filter_map(|c| c.get("key").and_then(Value::as_str))
            .map(|k| slug_from_key(k, document))
            .collect();

        classes.sort();
        classes.dedup();

        out.push(Spell {
            slug,
            name,
            level: level as i16,
            school: required("spell", raw, named_field(raw, "school"), "school")?,
            casting_time: required("spell", raw, str_field(raw, "casting_time"), "casting_time")?,
            range: str_field(raw, "range_text").unwrap_or_else(|| "Self".to_string()),
            duration: required("spell", raw, str_field(raw, "duration"), "duration")?,
            components: components.join(", "),
            concentration: flag("concentration"),
            ritual: flag("ritual"),
            classes,
            data: clean_data(raw),
        });
    }
    Ok(sort_by_slug(out, |s| &s.slug))
}

pub fn monsters(raws: &[Value], document: &str) -> Result<Vec<Monster>> {
    let mut out = Vec::with_capacity(raws.len());

    for raw in raws {
        let (slug, name) = base("monster", raw, document)?;
        let challenge_rating = raw
            .get("challenge_rating")
            .or_else(|| raw.get("challenge_rating_decimal"))
            .and_then(|v| v.as_f64().or_else(|| v.as_str()?.parse().ok()))
            .ok_or_else(|| err("monster", key_of(raw), "missing field 'challenge_rating'"))?;
        let int = |field: &str| raw.get(field).and_then(Value::as_i64).map(|v| v as i32);

        out.push(Monster {
            slug,
            name,
            challenge_rating,
            size: required("monster", raw, named_field(raw, "size"), "size")?,
            monster_type: required("monster", raw, named_field(raw, "type"), "type")?,
            armor_class: int("armor_class")
                .ok_or_else(|| err("monster", key_of(raw), "missing field 'armor_class'"))?,
            hit_points: int("hit_points")
                .ok_or_else(|| err("monster", key_of(raw), "missing field 'hit_points'"))?,
            hit_dice: str_field(raw, "hit_dice").unwrap_or_default(),
            experience_points: int("experience_points").unwrap_or(0),
            data: clean_data(raw),
        });
    }
    Ok(sort_by_slug(out, |m| &m.slug))
}

pub fn items(mundane: &[Value], magic: &[Value], document: &str) -> Result<Vec<Item>> {
    let mut by_slug: BTreeMap<String, Item> = BTreeMap::new();

    for (raws, is_magic) in [(mundane, false), (magic, true)] {
        for raw in raws {
            let (slug, name) = base("item", raw, document)?;
            let mut data = clean_data(raw);

            data["magic"] = Value::Bool(is_magic);
            let item = Item {
                slug: slug.clone(),
                name,
                item_type: named_field(raw, "category").unwrap_or_else(|| "Gear".to_string()),
                rarity: named_field(raw, "rarity"),
                is_magic,
                requires_attunement: is_magic
                    && raw.get("requires_attunement").and_then(Value::as_bool) == Some(true),
                data,
            };
            if by_slug.insert(slug.clone(), item).is_some() {
                tracing::warn!("item '{slug}' exists as mundane and magic item, keeping magic one");
            }
        }
    }
    Ok(by_slug.into_values().collect())
}

fn parse_hit_die(value: &str) -> Option<i16> {
    value
        .to_ascii_lowercase()
        .rsplit('d')
        .next()?
        .trim()
        .parse()
        .ok()
}

fn feature_type(feature: &Value) -> &str {
    feature
        .get("feature_type")
        .and_then(Value::as_str)
        .unwrap_or("")
}

fn table_value(feature: &Value, level: i16) -> Option<String> {
    array(feature, "data_for_class_table")
        .iter()
        .find(|row| row.get("level").and_then(Value::as_i64) == Some(i64::from(level)))
        .and_then(|row| str_field(row, "column_value"))
        .filter(|v| !matches!(v.as_str(), "—" | "–" | "-"))
}

fn leading_int(text: &str) -> Option<i16> {
    let digits: String = text
        .trim()
        .trim_start_matches('+')
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();

    digits.parse().ok()
}

fn gained_levels(feature: &Value) -> Vec<(i16, Option<String>)> {
    array(feature, "gained_at")
        .iter()
        .filter_map(|g| {
            let level = g.get("level").and_then(Value::as_i64)? as i16;
            Some((level, str_field(g, "detail")))
        })
        .collect()
}

fn to_feature(raw: &Value, detail: Option<String>) -> Feature {
    Feature {
        name: str_field(raw, "name").unwrap_or_default(),
        desc: str_field(raw, "desc").unwrap_or_default(),
        detail,
    }
}

fn class_levels(features: &[Value], caster_type: Option<&str>) -> Vec<ClassLevel> {
    (1..=MAX_LEVEL)
        .map(|level| {
            let proficiency_bonus = features
                .iter()
                .find(|f| feature_type(f) == "PROFICIENCY_BONUS")
                .and_then(|f| table_value(f, level))
                .and_then(|v| leading_int(&v))
                .unwrap_or(2 + (level - 1) / 4);
            let mut spell_slots = vec![0i16; 9];
            let mut columns = BTreeMap::new();
            let mut level_features: BTreeMap<String, Feature> = BTreeMap::new();

            for f in features {
                let name = str_field(f, "name").unwrap_or_default();
                match feature_type(f) {
                    "SPELL_SLOTS" => {
                        let slot = leading_int(&name).unwrap_or(0) as usize;
                        let count = table_value(f, level).and_then(|v| leading_int(&v));

                        if let (1..=9, Some(count)) = (slot, count) {
                            spell_slots[slot - 1] = count;
                        }
                    }
                    "CLASS_TABLE_DATA" => {
                        if let Some(value) = table_value(f, level) {
                            columns.insert(slugify(&name), value);
                        }
                    }
                    "CLASS_LEVEL_FEATURE" => {
                        for (_, detail) in gained_levels(f).into_iter().filter(|(l, _)| *l == level)
                        {
                            level_features
                                .entry(name.clone())
                                .or_insert_with(|| to_feature(f, detail));
                        }
                    }
                    _ => {}
                }
            }
            if caster_type == Some("pact") {
                let count = columns.get("spell-slots").and_then(|v| leading_int(v));
                let slot = columns.get("slot-level").and_then(|v| leading_int(v));

                if let (Some(count), Some(slot @ 1..=9)) = (count, slot) {
                    spell_slots[slot as usize - 1] = count;
                }
            }
            ClassLevel {
                level,
                proficiency_bonus,
                spell_slots,
                columns,
                features: level_features.into_values().collect(),
            }
        })
        .collect()
}

fn class_data(raw: &Value, index: &ItemIndex) -> Result<ClassData> {
    let features = array(raw, "features");
    let core = features
        .iter()
        .find(|f| feature_type(f) == "CORE_TRAITS_TABLE")
        .and_then(|f| str_field(f, "desc"))
        .map(|desc| markdown_table(&desc))
        .ok_or_else(|| err("class", key_of(raw), "missing core traits table"))?;
    let row = |name: &str| {
        core.get(name)
            .cloned()
            .ok_or_else(|| err("class", key_of(raw), format!("missing core trait '{name}'")))
    };
    let caster_type = str_field(raw, "caster_type")
        .map(|c| c.to_ascii_lowercase())
        .filter(|c| c != "none");
    let hit_points = raw.get("hit_points").cloned().unwrap_or_default();

    Ok(ClassData {
        caster_type,
        primary_ability: row("Primary Ability")?,
        saving_throws: split_list(&row("Saving Throw Proficiencies")?),
        skills: parse_skill_choice(&row("Skill Proficiencies")?)
            .map_err(|e| err("class", key_of(raw), e))?,
        weapon_proficiencies: row("Weapon Proficiencies")?,
        armor_training: row("Armor Training")?,
        tool_proficiencies: core.get("Tool Proficiencies").cloned(),
        hit_points_at_1st_level: str_field(&hit_points, "hit_points_at_1st_level")
            .unwrap_or_default(),
        hit_points_at_higher_levels: str_field(&hit_points, "hit_points_at_higher_levels")
            .unwrap_or_default(),
        starting_equipment: parse_equipment(&row("Starting Equipment")?, index),
        feature_options: features
            .iter()
            .filter(|f| feature_type(f) == "CLASS_FEATURE_OPTION_LIST")
            .map(|f| to_feature(f, None))
            .collect(),
    })
}

fn subclass(raw: &Value, document: &str, parent: String) -> Result<Subclass> {
    let (slug, name) = base("subclass", raw, document)?;
    let mut features: Vec<LevelFeature> = array(raw, "features")
        .iter()
        .filter(|f| feature_type(f) == "CLASS_LEVEL_FEATURE")
        .flat_map(|f| {
            gained_levels(f)
                .into_iter()
                .filter(|(level, _)| *level <= MAX_LEVEL)
                .map(|(level, detail)| LevelFeature {
                    level,
                    feature: to_feature(f, detail),
                })
                .collect::<Vec<_>>()
        })
        .collect();

    features.sort_by(|a, b| (a.level, &a.feature.name).cmp(&(b.level, &b.feature.name)));
    features.dedup_by(|a, b| a.level == b.level && a.feature.name == b.feature.name);
    Ok(Subclass {
        slug,
        name,
        class_slug: parent,
        data: SubclassData {
            desc: str_field(raw, "desc").unwrap_or_default(),
            features,
        },
    })
}

pub fn classes(
    raws: &[Value],
    document: &str,
    index: &ItemIndex,
) -> Result<(Vec<Class>, Vec<Subclass>)> {
    let parent_of = |raw: &Value| -> Option<String> {
        raw.get("subclass_of")
            .and_then(|p| p.get("key"))
            .and_then(Value::as_str)
            .map(|k| slug_from_key(k, document))
    };
    let mut classes = Vec::new();
    let mut subclasses = Vec::new();

    for raw in raws {
        if let Some(parent) = parent_of(raw) {
            subclasses.push(subclass(raw, document, parent)?);
            continue;
        }
        let (slug, name) = base("class", raw, document)?;
        let hit_die = str_field(raw, "hit_dice")
            .as_deref()
            .and_then(parse_hit_die)
            .ok_or_else(|| err("class", key_of(raw), "missing or invalid 'hit_dice'"))?;
        let data = class_data(raw, index)?;

        classes.push(Class {
            slug,
            name,
            hit_die,
            levels: class_levels(array(raw, "features"), data.caster_type.as_deref()),
            data,
        });
    }
    Ok((
        sort_by_slug(classes, |c| &c.slug),
        sort_by_slug(subclasses, |s| &s.slug),
    ))
}

fn benefit(raw: &Value, benefit_type: &str) -> Option<String> {
    array(raw, "benefits")
        .iter()
        .find(|b| b.get("type").and_then(Value::as_str) == Some(benefit_type))
        .and_then(|b| str_field(b, "desc"))
}

fn feat_slug(text: &str, feats: &[Feat]) -> Option<String> {
    let base = text.split_once(" (").map_or(text, |(base, _)| base);

    feats
        .iter()
        .find(|f| canonical(&f.name) == canonical(base))
        .map(|f| f.slug.clone())
}

pub fn backgrounds(
    raws: &[Value],
    document: &str,
    index: &ItemIndex,
    feats: &[Feat],
) -> Result<Vec<Background>> {
    let mut out = Vec::with_capacity(raws.len());

    for raw in raws {
        let (slug, name) = base("background", raw, document)?;
        let ability_scores: Vec<String> = benefit(raw, "ability_score")
            .map(|a| split_list(&a))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|a| ABILITIES.iter().find(|x| x.eq_ignore_ascii_case(&a)))
            .map(|a| a.to_string())
            .collect();
        let skills = benefit(raw, "skill_proficiency")
            .map(|s| parse_skills(&s))
            .transpose()
            .map_err(|e| err("background", key_of(raw), e))?
            .unwrap_or_default();

        out.push(Background {
            slug,
            name,
            data: BackgroundData {
                desc: str_field(raw, "desc").unwrap_or_default(),
                ability_scores,
                skills,
                tool_proficiency: benefit(raw, "tool_proficiency"),
                feat_slug: benefit(raw, "feat").and_then(|f| feat_slug(&f, feats)),
                feat: benefit(raw, "feat"),
                starting_equipment: benefit(raw, "equipment")
                    .map(|e| parse_equipment(&e, index))
                    .unwrap_or_default(),
            },
        });
    }
    Ok(sort_by_slug(out, |b| &b.slug))
}

pub fn feats(raws: &[Value], document: &str) -> Result<Vec<Feat>> {
    let mut out = Vec::with_capacity(raws.len());

    for raw in raws {
        let (slug, name) = base("feat", raw, document)?;
        let benefits: Vec<String> = array(raw, "benefits")
            .iter()
            .filter_map(|b| str_field(b, "desc"))
            .collect();

        out.push(Feat {
            slug,
            name,
            feat_type: required("feat", raw, str_field(raw, "type"), "type")?,
            prerequisite: str_field(raw, "prerequisite"),
            data: FeatData {
                desc: str_field(raw, "desc").unwrap_or_default(),
                repeatable: benefits.iter().any(|b| b.contains("more than once")),
                benefits,
            },
        });
    }
    Ok(sort_by_slug(out, |f| &f.slug))
}

pub fn conditions(raws: &[Value], document: &str) -> Result<Vec<Condition>> {
    let mut out = Vec::new();

    for raw in raws {
        let (slug, name) = base("condition", raw, "core")?;
        let Some(description) = array(raw, "descriptions")
            .iter()
            .find(|d| d.get("document").and_then(Value::as_str) == Some(document))
            .and_then(|d| str_field(d, "desc"))
        else {
            continue;
        };
        let mut data = Map::new();

        if let Some(icon) = str_field(raw, "icon") {
            data.insert("icon".to_string(), Value::String(icon));
        }
        out.push(Condition {
            slug,
            name,
            description,
            data: Value::Object(data),
        });
    }
    Ok(sort_by_slug(out, |c| &c.slug))
}

pub fn rules(rulesets: &[Value], document: &str) -> Result<Vec<Rule>> {
    let mut out = Vec::new();

    for set in rulesets {
        let (chapter_slug, chapter) = base("ruleset", set, document)?;

        if let Some(intro) = str_field(set, "desc") {
            out.push(Rule {
                slug: chapter_slug.clone(),
                chapter_slug: chapter_slug.clone(),
                chapter: chapter.clone(),
                position: 0,
                name: chapter.clone(),
                description: intro,
            });
        }
        for (position, raw) in array(set, "rules").iter().enumerate() {
            let (slug, name) = base("rule", raw, document)?;

            out.push(Rule {
                slug,
                chapter_slug: chapter_slug.clone(),
                chapter: chapter.clone(),
                position: position as i16 + 1,
                name,
                description: str_field(raw, "desc").unwrap_or_default(),
            });
        }
    }
    Ok(sort_by_slug(out, |r| &r.slug))
}

fn trait_desc(raw: &Value, trait_type: &str) -> Option<String> {
    array(raw, "traits")
        .iter()
        .find(|t| t.get("type").and_then(Value::as_str) == Some(trait_type))
        .and_then(|t| str_field(t, "desc"))
}

fn first_number(text: &str) -> Option<i32> {
    let digits: String = text
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();

    digits.parse().ok()
}

fn sizes(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();

    for word in text.split(|c: char| !c.is_alphabetic()) {
        if let Some(size) = SIZES.iter().find(|s| s.eq_ignore_ascii_case(word))
            && !found.iter().any(|f| f == size)
        {
            found.push(size.to_string());
        }
    }
    found
}

pub fn species(raws: &[Value], document: &str) -> Result<Vec<Species>> {
    let mut out = Vec::new();

    for raw in raws {
        if raw.get("is_subspecies").and_then(Value::as_bool) == Some(true) {
            tracing::warn!("subspecies '{}' ignored", key_of(raw));
            continue;
        }
        let (slug, name) = base("species", raw, document)?;
        let speed = trait_desc(raw, "SPEED")
            .as_deref()
            .and_then(first_number)
            .unwrap_or_else(|| {
                tracing::warn!("species '{slug}' has no SPEED trait, defaulting to 30");
                30
            });
        let mut sizes = trait_desc(raw, "SIZE")
            .as_deref()
            .map(sizes)
            .unwrap_or_default();

        if sizes.is_empty() {
            sizes.push("Medium".to_string());
        }
        let traits = array(raw, "traits")
            .iter()
            .filter(|t| {
                !matches!(
                    t.get("type").and_then(Value::as_str),
                    Some("SIZE" | "SPEED")
                )
            })
            .map(|t| to_feature(t, None))
            .collect();

        out.push(Species {
            slug,
            name,
            speed,
            size: sizes[0].clone(),
            data: SpeciesData {
                desc: str_field(raw, "desc").unwrap_or_default(),
                sizes,
                traits,
            },
        });
    }
    Ok(sort_by_slug(out, |s| &s.slug))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DOC: &str = "srd-2024";

    fn index() -> ItemIndex {
        ItemIndex::new(&[Item {
            slug: "chain-mail".into(),
            name: "Chain Mail".into(),
            item_type: "Armor".into(),
            rarity: None,
            is_magic: false,
            requires_attunement: false,
            data: json!({"magic": false}),
        }])
    }

    fn table(values: &[(i64, &str)]) -> Value {
        Value::Array(
            values
                .iter()
                .map(|(l, v)| json!({"level": l, "column_value": v}))
                .collect(),
        )
    }

    fn fighter() -> Value {
        json!({
            "key": "srd-2024_fighter", "name": "Fighter", "hit_dice": "D10",
            "subclass_of": null, "caster_type": "NONE",
            "hit_points": {"hit_points_at_1st_level": "10 + your Constitution modifier"},
            "features": [
                {"name": "Core Fighter Traits", "feature_type": "CORE_TRAITS_TABLE", "gained_at": [],
                 "desc": "|||\n|---|---|\n|Primary Ability|Strength or Dexterity|\n\
                          |Saving Throw Proficiencies|Strength and Constitution|\n\
                          |Skill Proficiencies|Choose 2: Acrobatics, Athletics, or Survival|\n\
                          |Weapon Proficiencies|Simple and Martial weapons|\n\
                          |Armor Training|All armor and Shields|\n\
                          |Starting Equipment|Choose A or B: (A) Chain Mail and 4 GP; or (B) 155 GP|"},
                {"name": "Proficiency Bonus", "feature_type": "PROFICIENCY_BONUS", "gained_at": [],
                 "data_for_class_table": table(&[(1, "+2"), (2, "+2"), (3, "+2"), (4, "+2"), (5, "+3")])},
                {"name": "Second Wind", "feature_type": "CLASS_TABLE_DATA", "gained_at": [],
                 "data_for_class_table": table(&[(1, "2"), (4, "3")])},
                {"name": "Second Wind", "feature_type": "CLASS_LEVEL_FEATURE", "desc": "Heal.",
                 "gained_at": [{"level": 1, "detail": null}]},
                {"name": "Extra Attack", "feature_type": "CLASS_LEVEL_FEATURE", "desc": "Twice.",
                 "gained_at": [{"level": 5, "detail": null}]},
                {"name": "Indomitable", "feature_type": "CLASS_LEVEL_FEATURE", "desc": "Reroll.",
                 "gained_at": [{"level": 9, "detail": "one use"}]}
            ]
        })
    }

    #[test]
    fn slug_strips_document_prefix() {
        assert_eq!(slug_from_key("srd-2024_acid-arrow", DOC), "acid-arrow");
        assert_eq!(slug_from_key("homebrew", DOC), "homebrew");
    }

    #[test]
    fn spell_is_normalized() {
        let raw = json!({
            "key": "srd-2024_acid-arrow", "name": "Acid Arrow", "level": 2,
            "school": {"name": "Evocation", "key": "evocation"},
            "casting_time": "action", "range_text": "90 feet", "duration": "instantaneous",
            "verbal": true, "somatic": true, "material": true,
            "document": {"key": "srd-2024"}, "crossreferences": {"to": []},
        });
        let spell = &spells(&[raw], DOC).unwrap()[0];

        assert_eq!(spell.slug, "acid-arrow");
        assert_eq!(spell.components, "V, S, M");
        assert!(spell.data.get("document").is_none());
    }

    #[test]
    fn monster_fractional_cr() {
        let raw = json!({"key": "srd-2024_rat", "name": "Rat", "challenge_rating": 0.125,
            "size": {"name": "Tiny"}, "type": {"name": "Beast"},
            "armor_class": 10, "hit_points": 1});

        assert_eq!(monsters(&[raw], DOC).unwrap()[0].challenge_rating, 0.125);
    }

    #[test]
    fn magic_item_wins_on_collision() {
        let mundane = json!({"key": "srd-2024_potion", "name": "Potion"});
        let magic =
            json!({"key": "srd-2024_potion", "name": "Potion", "rarity": {"name": "Common"}});
        let items = items(&[mundane], &[magic], DOC).unwrap();

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].rarity.as_deref(), Some("Common"));
    }

    #[test]
    fn class_core_traits_and_levels() {
        let (fighters, subclasses) = classes(&[fighter()], DOC, &index()).unwrap();
        let fighter = &fighters[0];

        assert!(subclasses.is_empty());
        assert_eq!(fighter.hit_die, 10);
        assert_eq!(fighter.data.caster_type, None);
        assert_eq!(fighter.data.saving_throws, ["Strength", "Constitution"]);
        assert_eq!(fighter.data.skills.count, 2);
        assert_eq!(fighter.data.starting_equipment[0].gold, 4);
        assert_eq!(
            fighter.data.starting_equipment[0].items[0]
                .item_slug
                .as_deref(),
            Some("chain-mail")
        );
        assert_eq!(fighter.levels.len(), MAX_LEVEL as usize);
        assert_eq!(fighter.levels[0].features[0].name, "Second Wind");
        assert_eq!(fighter.levels[0].columns["second-wind"], "2");
        assert_eq!(fighter.levels[4].proficiency_bonus, 3);
        assert_eq!(fighter.levels[4].features[0].name, "Extra Attack");
        assert!(fighter.levels.iter().all(|l| l.spell_slots == [0; 9]));
    }

    #[test]
    fn spell_slots_full_and_pact() {
        let mut wizard = fighter();
        wizard["caster_type"] = json!("FULL");
        wizard["features"].as_array_mut().unwrap().push(
            json!({"name": "1st", "feature_type": "SPELL_SLOTS", "gained_at": [],
                         "data_for_class_table": table(&[(1, "2"), (2, "3")])}),
        );
        let (wizards, _) = classes(&[wizard], DOC, &index()).unwrap();
        assert_eq!(wizards[0].levels[1].spell_slots[0], 3);

        let mut warlock = fighter();
        warlock["caster_type"] = json!("PACT");
        let features = warlock["features"].as_array_mut().unwrap();
        features.push(
            json!({"name": "Spell Slots", "feature_type": "CLASS_TABLE_DATA",
            "gained_at": [], "data_for_class_table": table(&[(3, "2")])}),
        );
        features.push(
            json!({"name": "Slot Level", "feature_type": "CLASS_TABLE_DATA",
            "gained_at": [], "data_for_class_table": table(&[(3, "2nd")])}),
        );
        let (warlocks, _) = classes(&[warlock], DOC, &index()).unwrap();
        assert_eq!(warlocks[0].levels[2].spell_slots[1], 2);
    }

    #[test]
    fn subclass_keeps_levels_up_to_max() {
        let champion = json!({"key": "srd-2024_champion", "name": "Champion",
        "subclass_of": {"key": "srd-2024_fighter"}, "features": [
            {"name": "Improved Critical", "feature_type": "CLASS_LEVEL_FEATURE",
             "desc": "19-20", "gained_at": [{"level": 3, "detail": null}]},
            {"name": "Survivor", "feature_type": "CLASS_LEVEL_FEATURE",
             "desc": "Heal", "gained_at": [{"level": 18, "detail": null}]}
        ]});
        let (_, subclasses) = classes(&[fighter(), champion], DOC, &index()).unwrap();

        assert_eq!(subclasses[0].class_slug, "fighter");
        assert_eq!(subclasses[0].data.features.len(), 1);
        assert_eq!(subclasses[0].data.features[0].level, 3);
    }

    #[test]
    fn background_benefits() {
        let raw = json!({"key": "srd-2024_acolyte", "name": "Acolyte", "benefits": [
            {"type": "ability_score", "desc": "Intelligence, Wisdom, Charisma"},
            {"type": "skill_proficiency", "desc": "Insight and Religion"},
            {"type": "tool_proficiency", "desc": "Calligrapher's Supplies"},
            {"type": "feat", "desc": "Magic Initiate (Cleric)"},
            {"type": "equipment", "desc": "*Choose A or B:* (A) Chain Mail, 8 GP; or (B) 50 GP"}
        ]});
        let feats = feats(
            &[json!({"key": "srd-2024_magic-initiate", "name": "Magic Initiate", "type": "Origin"})],
            DOC,
        )
        .unwrap();
        let bg = &backgrounds(&[raw], DOC, &index(), &feats).unwrap()[0];

        assert_eq!(
            bg.data.ability_scores,
            ["Intelligence", "Wisdom", "Charisma"]
        );
        assert_eq!(bg.data.skills, ["Insight", "Religion"]);
        assert_eq!(bg.data.feat.as_deref(), Some("Magic Initiate (Cleric)"));
        assert_eq!(bg.data.feat_slug.as_deref(), Some("magic-initiate"));
        assert_eq!(bg.data.starting_equipment.len(), 2);
    }

    #[test]
    fn species_sizes_and_traits() {
        let raw = json!({"key": "srd-2024_human", "name": "Human", "is_subspecies": false,
        "traits": [
            {"type": "SIZE", "name": "Size", "desc": "Medium (about 4-7 feet tall) or Small"},
            {"type": "SPEED", "name": "Speed", "desc": "30 feet"},
            {"type": null, "name": "Resourceful", "desc": "Heroic Inspiration."}
        ]});
        let human = &species(&[raw], DOC).unwrap()[0];

        assert_eq!(human.speed, 30);
        assert_eq!(human.size, "Medium");
        assert_eq!(human.data.sizes, ["Medium", "Small"]);
        assert_eq!(human.data.traits.len(), 1);
    }

    #[test]
    fn spell_classes_and_flags() {
        let raw = json!({"key": "srd-2024_bless", "name": "Bless", "level": 1,
            "school": {"name": "Enchantment"}, "casting_time": "action", "duration": "1 minute",
            "concentration": true, "ritual": false,
            "classes": [{"key": "srd-2024_paladin"}, {"key": "srd-2024_cleric"}]});
        let spell = &spells(&[raw], DOC).unwrap()[0];

        assert!(spell.concentration && !spell.ritual);
        assert_eq!(spell.classes, ["cleric", "paladin"]);
    }

    #[test]
    fn monster_core_stats() {
        let raw = json!({"key": "srd-2024_aboleth", "name": "Aboleth", "challenge_rating": 10.0,
            "size": {"name": "Large"}, "type": {"name": "Aberration"},
            "armor_class": 17, "hit_points": 150, "hit_dice": "20d10 + 40",
            "experience_points": 5900});
        let m = &monsters(&[raw], DOC).unwrap()[0];

        assert_eq!(
            (m.armor_class, m.hit_points, m.experience_points),
            (17, 150, 5900)
        );
        assert_eq!(m.hit_dice, "20d10 + 40");
    }

    #[test]
    fn attunement_only_on_magic_items() {
        let mundane = json!({"key": "srd-2024_rope", "name": "Rope", "requires_attunement": true});
        let magic = json!({"key": "srd-2024_ring", "name": "Ring", "requires_attunement": true,
            "rarity": {"name": "Rare"}});
        let items = items(&[mundane], &[magic], DOC).unwrap();

        assert!(items[0].is_magic && items[0].requires_attunement);
        assert!(!items[1].is_magic && !items[1].requires_attunement);
    }

    #[test]
    fn conditions_keep_document_description() {
        let raw = json!({"key": "grappled", "name": "Grappled", "icon": null, "descriptions": [
            {"document": "srd-2014", "desc": "Old text"},
            {"document": "srd-2024", "desc": "Speed 0."}
        ]});
        let a5e = json!({"key": "a5e-ag_bloodied", "name": "Bloodied", "descriptions": [
            {"document": "a5e-ag", "desc": "Half HP."}
        ]});
        let conditions = conditions(&[raw, a5e], DOC).unwrap();

        assert_eq!(conditions.len(), 1);
        assert_eq!(conditions[0].slug, "grappled");
        assert_eq!(conditions[0].description, "Speed 0.");
    }

    #[test]
    fn feats_prerequisite_and_repeatable() {
        let raw = json!({"key": "srd-2024_skilled", "name": "Skilled", "type": "Origin",
        "prerequisite": "", "benefits": [
            {"desc": "You gain proficiency in any combination of three skills."},
            {"desc": "You can take this feat more than once."}
        ]});
        let feat = &feats(&[raw], DOC).unwrap()[0];

        assert_eq!(feat.prerequisite, None);
        assert!(feat.data.repeatable);
        assert_eq!(feat.data.benefits.len(), 2);
    }

    #[test]
    fn rules_are_ordered_by_list_position() {
        let set = json!({"key": "srd-2024_exploration", "name": "Exploration", "desc": "Intro.",
        "rules": [
            {"key": "srd-2024_exploration_vision", "name": "Vision", "index": 3, "desc": "A"},
            {"key": "srd-2024_exploration_hiding", "name": "Hiding", "index": 3, "desc": "B"}
        ]});
        let rules = rules(&[set], DOC).unwrap();
        let position = |slug: &str| rules.iter().find(|r| r.slug == slug).unwrap().position;

        assert_eq!(rules.len(), 3);
        assert_eq!(position("exploration"), 0);
        assert_eq!(position("exploration_vision"), 1);
        assert_eq!(position("exploration_hiding"), 2);
    }
}
