/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** srd.rs
 */


use super::data::{ClassProgression, FeatDef, LevelDef, SpellEntry, SubclassDef};
use crate::ability::Ability;
use serde_json::Value;

const DEFAULT_SUBCLASS_LEVEL: u8 = 3;

fn str_of<'a>(v: &'a Value, field: &str) -> Option<&'a str> {
    v.get(field).and_then(Value::as_str)
}

fn count(column: Option<&Value>) -> usize {
    column
        .and_then(|v| {
            v.as_str()
                .map(str::to_string)
                .or_else(|| v.as_u64().map(|n| n.to_string()))
        })
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn level_def(raw: &Value) -> Option<LevelDef> {
    let features: Vec<String> = raw
        .get("features")?
        .as_array()?
        .iter()
        .filter_map(|f| str_of(f, "name").map(str::to_string))
        .collect();
    let slots = raw
        .get("spell_slots")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let max_spell_level = slots
        .iter()
        .rposition(|s| s.as_u64().unwrap_or(0) > 0)
        .map_or(0, |i| i as u8 + 1);
    let columns = raw.get("columns");

    Some(LevelDef {
        level: raw.get("level")?.as_u64()? as u8,
        ability_score_improvement: features.iter().any(|f| f == "Ability Score Improvement"),
        features,
        cantrips: count(columns.and_then(|c| c.get("cantrips"))),
        prepared_spells: count(columns.and_then(|c| c.get("prepared-spells"))),
        max_spell_level,
    })
}

pub fn progression(
    class: &Value,
    subclasses: &[Value],
    spells: &[Value],
) -> Result<ClassProgression, String> {
    let slug = str_of(class, "slug").ok_or("class without slug")?;
    let levels: Vec<LevelDef> = class
        .get("levels")
        .and_then(Value::as_array)
        .ok_or(format!("{slug}: no levels"))?
        .iter()
        .filter_map(level_def)
        .collect();
    // "Fighter Subclass" / "Cleric Subclasses"; missing for the Bard in Open5e.
    let subclass_level = levels
        .iter()
        .find(|l| l.features.iter().any(|f| f.contains("Subclass")))
        .map_or(DEFAULT_SUBCLASS_LEVEL, |l| l.level);

    Ok(ClassProgression {
        class_id: slug.to_string(),
        hit_die: class
            .get("hit_die")
            .and_then(Value::as_u64)
            .ok_or(format!("{slug}: no hit_die"))? as u8,
        subclass_level,
        levels,
        subclasses: subclasses
            .iter()
            .filter(|s| str_of(s, "class_slug") == Some(slug))
            .map(|s| SubclassDef {
                id: str_of(s, "slug").unwrap_or_default().to_string(),
                name: str_of(s, "name").unwrap_or_default().to_string(),
                features: s["data"]["features"]
                    .as_array()
                    .map_or(&[][..], Vec::as_slice)
                    .iter()
                    .filter_map(|f| {
                        Some((
                            f.get("level")?.as_u64()? as u8,
                            str_of(f, "name")?.to_string(),
                        ))
                    })
                    .collect(),
            })
            .collect(),
        spells: spells
            .iter()
            .filter(|s| {
                s.get("classes")
                    .and_then(Value::as_array)
                    .is_some_and(|c| c.iter().any(|c| c.as_str() == Some(slug)))
            })
            .filter_map(|s| {
                Some(SpellEntry {
                    id: str_of(s, "slug")?.to_string(),
                    level: s.get("level")?.as_u64()? as u8,
                })
            })
            .collect(),
    })
}

fn abilities_in(text: &str) -> Vec<Ability> {
    Ability::ALL
        .into_iter()
        .filter(|a| text.contains(a.name()))
        .collect()
}

pub fn feats(raws: &[Value]) -> Vec<FeatDef> {
    raws.iter()
        .filter_map(|f| {
            let id = str_of(f, "slug")?.to_string();
            let mut def = FeatDef {
                name: str_of(f, "name").unwrap_or(&id).to_string(),
                category: str_of(f, "feat_type").unwrap_or_default().to_string(),
                min_level: 1,
                prerequisite_abilities: vec![],
                min_score: 0,
                prerequisite_feature: None,
                ability_options: vec![],
                repeatable: f["data"]["repeatable"].as_bool().unwrap_or(false),
                id,
            };
            for part in str_of(f, "prerequisite").unwrap_or_default().split(", ") {
                let part = part.trim();
                if let Some(level) = part
                    .strip_prefix("Level ")
                    .and_then(|l| l.trim_end_matches('+').parse().ok())
                {
                    def.min_level = level;
                } else if let Some(feature) = part.strip_suffix(" Feature") {
                    def.prerequisite_feature = Some(feature.to_string());
                } else if let Some(score) = part
                    .rsplit(' ')
                    .next()
                    .and_then(|s| s.trim_end_matches('+').parse().ok())
                {
                    def.prerequisite_abilities = abilities_in(part);
                    def.min_score = score;
                }
            }
            let benefits = f["data"]["benefits"]
                .as_array()
                .map_or(&[][..], Vec::as_slice);
            if let Some(text) = benefits
                .iter()
                .filter_map(Value::as_str)
                .find(|b| b.contains("score by 1"))
            {
                def.ability_options = if text.contains("of your choice") {
                    Ability::ALL.to_vec()
                } else {
                    abilities_in(text)
                };
            }
            Some(def)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn feat_prerequisites() {
        let raw = json!({"slug": "grappler", "name": "Grappler", "feat_type": "General",
            "prerequisite": "Level 4+, Strength or Dexterity 13+",
            "data": {"repeatable": false, "benefits": [
                "Increase your Strength or Dexterity score by 1, to a maximum of 20."]}});
        let style = json!({"slug": "archery", "name": "Archery", "feat_type": "Fighting Style",
            "prerequisite": "Fighting Style Feature", "data": {"benefits": ["+2 to ranged attacks"]}});
        let feats = feats(&[raw, style]);

        assert_eq!(feats[0].min_level, 4);
        assert_eq!(
            feats[0].prerequisite_abilities,
            [Ability::Str, Ability::Dex]
        );
        assert_eq!(feats[0].min_score, 13);
        assert_eq!(feats[0].ability_options, [Ability::Str, Ability::Dex]);
        assert_eq!(
            feats[1].prerequisite_feature.as_deref(),
            Some("Fighting Style")
        );
    }

    #[test]
    fn level_columns_and_spell_level() {
        let raw = json!({"level": 5, "spell_slots": [4, 3, 2, 0, 0, 0, 0, 0, 0],
            "columns": {"cantrips": "4", "prepared-spells": "9"},
            "features": [{"name": "Memorize Spell"}]});
        let def = level_def(&raw).unwrap();

        assert_eq!(
            (def.cantrips, def.prepared_spells, def.max_spell_level),
            (4, 9, 3)
        );
        assert!(!def.ability_score_improvement);
    }
}
