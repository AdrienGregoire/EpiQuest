/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** srd.rs
 */

//! Builds the engine input from the SRD data, as stored by the importer
//! (`classes.data`, `class_levels.spell_slots`, `items` rows). Works on JSON
//! values so that the rules crate does not depend on the database.

use super::features::FeatureRules;
use super::input::{ArmorCategory, ArmorStats, ClassRules, Equipment, Spellcasting};
use crate::ability::Ability;
use serde_json::Value;

/// "Light, Medium, and Heavy armor and Shields" -> [Light, Medium, Heavy, Shield]
pub fn armor_training(text: &str) -> Vec<ArmorCategory> {
    let lower = text.to_lowercase();
    let all = lower.contains("all armor");
    let mut out = Vec::new();

    for (word, category) in [
        ("light", ArmorCategory::Light),
        ("medium", ArmorCategory::Medium),
        ("heavy", ArmorCategory::Heavy),
    ] {
        if all || lower.contains(word) {
            out.push(category);
        }
    }
    if lower.contains("shield") {
        out.push(ArmorCategory::Shield);
    }
    out
}

/// A class at a given level. `data` is `classes.data` (`ClassData`),
/// `spell_slots` the `class_levels.spell_slots` of that level.
pub fn class_rules(
    slug: &str,
    hit_die: u8,
    data: &Value,
    spell_slots: &[i16],
    features: &FeatureRules,
) -> Result<ClassRules, String> {
    let saving_throws = data
        .get("saving_throws")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{slug}: no saving_throws"))?
        .iter()
        .map(|s| {
            s.as_str()
                .and_then(Ability::from_name)
                .ok_or_else(|| format!("{slug}: unknown saving throw {s}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let caster = data
        .get("caster_type")
        .and_then(Value::as_str)
        .is_some_and(|c| !c.is_empty());
    let spellcasting = if caster {
        let ability = features
            .spellcasting_ability(slug)
            .ok_or_else(|| format!("{slug}: spellcasting ability missing in the feature rules"))?;
        let mut slots: Vec<u8> = spell_slots.iter().map(|s| (*s).max(0) as u8).collect();

        slots.resize(9, 0);
        Some(Spellcasting { ability, slots })
    } else {
        None
    };

    Ok(ClassRules {
        slug: slug.to_string(),
        hit_die,
        saving_throws,
        armor_training: armor_training(
            data.get("armor_training")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        ),
        spellcasting,
    })
}

fn number(value: Option<&Value>) -> Option<f64> {
    let value = value?;

    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|s| s.trim().parse().ok()))
}

/// An inventory line from an `items` row (`name` + `data`).
pub fn equipment(item: &Value, quantity: u32, equipped: bool) -> Result<Equipment, String> {
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .ok_or("item without name")?
        .to_string();
    let data = item.get("data").unwrap_or(item);
    let armor = match data.get("armor").filter(|a| a.is_object()) {
        None => None,
        Some(a) => {
            // Open5e lists the Shield as heavy armor.
            let category = if name.eq_ignore_ascii_case("shield") {
                ArmorCategory::Shield
            } else {
                serde_json::from_value(a.get("category").cloned().unwrap_or_default())
                    .map_err(|_| format!("{name}: unknown armor category"))?
            };
            Some(ArmorStats {
                category,
                base_ac: number(a.get("ac_base")).ok_or(format!("{name}: no ac_base"))? as i32,
                adds_dex: a
                    .get("ac_add_dexmod")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                dex_cap: number(a.get("ac_cap_dexmod")).map(|c| c as i32),
                strength_required: number(a.get("strength_score_required")).map(|s| s as u8),
                stealth_disadvantage: a
                    .get("grants_stealth_disadvantage")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            })
        }
    };

    Ok(Equipment {
        name,
        quantity,
        weight_lb: number(data.get("weight")).unwrap_or(0.0),
        equipped,
        armor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn armor_training_text() {
        use ArmorCategory::*;

        assert_eq!(
            armor_training("Light, Medium, and Heavy armor and Shields"),
            [Light, Medium, Heavy, Shield]
        );
        assert_eq!(armor_training("Light armor"), [Light]);
        assert!(armor_training("None").is_empty());
    }

    #[test]
    fn shield_is_not_heavy_armor() {
        let shield = json!({"name": "Shield", "data": {"weight": "6.000",
            "armor": {"category": "heavy", "ac_base": 2, "ac_add_dexmod": false}}});
        let item = equipment(&shield, 1, true).unwrap();

        assert_eq!(item.armor.unwrap().category, ArmorCategory::Shield);
        assert_eq!(item.weight_lb, 6.0);
    }
}
