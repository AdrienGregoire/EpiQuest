/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** load.rs
 */

//! Builds a [`RulesData`] from the SRD 5.2 (2024) snapshot
//! (`data/srd/srd-2024/*.json`) and the feature rules
//! (`crates/rules/data/srd-2024-features.json`). Pure function: the caller
//! supplies the parsed JSON, so the API can later feed it from the database
//! using the same shapes instead of these files.

use super::data::{
    BackgroundDef, ClassDef, FeatDef, ItemDef, RulesData, SpeciesDef, SpeciesTraitChoices,
    SpellcastingDef, WeaponMastery,
};
use crate::ability::Ability;
use crate::stats::features::FeatureRules;
use crate::stats::srd::{armor_training, equipment};
use serde_json::Value;

/// The SRD 5.2 snapshot files, already parsed.
pub struct SrdSource<'a> {
    pub classes: &'a Value,
    pub species: &'a Value,
    pub backgrounds: &'a Value,
    pub feats: &'a Value,
    pub items: &'a Value,
    pub spells: &'a Value,
}

/// `"Animal Handling"` -> `"animal-handling"`. The SRD text never gives
/// skills a slug, so this is the one canonical form used everywhere a skill
/// name is read from the snapshot.
pub fn skill_slug(name: &str) -> String {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

fn str_at<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn arr<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default()
}

/// The first column of a markdown table in a trait's description, skipping
/// the header and separator rows (e.g. the Draconic Ancestors, Elven
/// Lineages and Fiendish Legacies tables).
fn parse_table_first_column(desc: &str) -> Vec<String> {
    desc.lines()
        .map(str::trim)
        .filter(|l| l.starts_with('|'))
        .skip(2)
        .filter_map(|row| row.trim_matches('|').split('|').next())
        .map(|cell| cell.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// `"**Forest Gnome.** ... **Rock Gnome.** ..."` -> `["Forest Gnome", "Rock Gnome"]`.
fn parse_bold_options(desc: &str) -> Vec<String> {
    desc.split("**")
        .skip(1)
        .step_by(2)
        .filter(|s| s.ends_with('.'))
        .map(|s| s.trim_end_matches('.').to_string())
        .collect()
}

/// The `(X Giant)` name in each `- **...**.` bullet of Giant Ancestry.
fn parse_parenthesised_bullets(desc: &str) -> Vec<String> {
    desc.lines()
        .filter(|l| l.trim_start().starts_with("- **"))
        .filter_map(|l| {
            let start = l.find('(')?;
            let end = l[start..].find(')')? + start;
            Some(l[start + 1..end].to_string())
        })
        .collect()
}

/// `"Insight, Perception, or Survival"` -> 3 skill names.
fn parse_or_list(text: &str) -> Vec<String> {
    text.split(',')
        .flat_map(|p| p.split(" or "))
        .map(|p| p.trim().trim_start_matches("and ").trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// Elf's Keen Senses: "You have proficiency in the Insight, Perception, or
/// Survival skill."
fn parse_keen_senses(desc: &str) -> Vec<String> {
    let after = desc.split("proficiency in the ").nth(1).unwrap_or_default();
    let list = after.split(" skill").next().unwrap_or_default();
    parse_or_list(list).iter().map(|s| skill_slug(s)).collect()
}

/// Warlock's Eldritch Invocation Options: one `### Name` section per
/// invocation. Only the ones with no `*Prerequisite...*` line are legal at
/// level 1 (every prerequisite in this list requires level 2+).
fn parse_invocation_options(desc: &str) -> Vec<String> {
    desc.split("\n### ")
        .skip(1)
        .filter_map(|chunk| {
            let name = chunk.lines().next()?.trim().trim_matches('*').trim();
            let has_prerequisite = chunk
                .lines()
                .any(|l| l.trim_start().starts_with("*Prerequisite"));
            (!has_prerequisite).then(|| name.to_string())
        })
        .collect()
}

fn feature<'a>(level1: &'a Value, name: &str) -> Option<&'a Value> {
    arr(level1, "features")
        .iter()
        .find(|f| str_at(f, "name") == Some(name))
}

fn feature_option<'a>(class: &'a Value, name: &str) -> Option<&'a Value> {
    arr(&class["data"], "feature_options")
        .iter()
        .find(|f| str_at(f, "name") == Some(name))
}

/// "You gain Expertise in two of your skill proficiencies..." -> 2.
fn expertise_count(desc: &str) -> Option<u8> {
    let word = desc.split("Expertise in ").nth(1)?.split(' ').next()?;
    match word {
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        _ => None,
    }
}

/// `starting_equipment` is a list of lettered options; exactly one has no
/// items (the flat-gold alternative), the rest are item packages.
fn load_equipment(options: &[Value]) -> (Vec<(String, Vec<String>)>, u32) {
    let mut packages = Vec::new();
    let mut starting_gold = 0;

    for option in options {
        let items = arr(option, "items");
        let gold = option.get("gold").and_then(Value::as_u64).unwrap_or(0) as u32;

        if items.is_empty() {
            starting_gold = gold;
            continue;
        }
        let label = str_at(option, "label").unwrap_or_default().to_lowercase();
        let names = items
            .iter()
            .flat_map(|item| {
                let id = str_at(item, "item_slug")
                    .map(str::to_string)
                    .unwrap_or_else(|| str_at(item, "name").unwrap_or_default().to_string());
                let quantity = item.get("quantity").and_then(Value::as_u64).unwrap_or(1);
                std::iter::repeat_n(id, quantity as usize)
            })
            .collect();

        packages.push((label, names));
    }
    (packages, starting_gold)
}

fn load_species(species: &[Value]) -> Vec<SpeciesDef> {
    species
        .iter()
        .map(|s| {
            let traits = arr(&s["data"], "traits");
            let find = |name: &str| {
                traits
                    .iter()
                    .find(|t| str_at(t, "name") == Some(name))
                    .and_then(|t| str_at(t, "desc"))
            };
            // Elven Lineage lists its options in a markdown table; Gnomish
            // Lineage lists them as "**Forest Gnome.** ... **Rock Gnome.**"
            // bold headers, like Divine/Primal Order.
            let lineage = find("Elven Lineage")
                .map(parse_table_first_column)
                .or_else(|| find("Gnomish Lineage").map(parse_bold_options));
            let has_lineage = find("Elven Lineage").is_some() || find("Gnomish Lineage").is_some();

            SpeciesDef {
                id: str_at(s, "slug").unwrap_or_default().to_string(),
                name: str_at(s, "name").unwrap_or_default().to_string(),
                speed: s.get("speed").and_then(Value::as_u64).unwrap_or(30) as u8,
                sizes: arr(&s["data"], "sizes")
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.to_lowercase())
                    .collect(),
                traits: SpeciesTraitChoices {
                    draconic_ancestry: find("Draconic Ancestry").map(parse_table_first_column),
                    lineage,
                    lineage_has_ability: has_lineage || find("Fiendish Legacy").is_some(),
                    giant_ancestry: find("Giant Ancestry").map(parse_parenthesised_bullets),
                    fiendish_legacy: find("Fiendish Legacy").map(parse_table_first_column),
                    keen_senses: find("Keen Senses").map(parse_keen_senses),
                    skillful: find("Skillful").is_some(),
                    versatile: find("Versatile").is_some(),
                },
            }
        })
        .collect()
}

fn load_classes(classes: &[Value], features: &FeatureRules, spells: &[Value]) -> Vec<ClassDef> {
    classes
        .iter()
        .map(|c| {
            let slug = str_at(c, "slug").unwrap_or_default().to_string();
            let data = &c["data"];
            let level1 = arr(c, "levels")
                .iter()
                .find(|l| l.get("level").and_then(Value::as_i64) == Some(1))
                .cloned()
                .unwrap_or_default();
            let columns = &level1["columns"];
            let column = |key: &str| str_at(columns, key).and_then(|v| v.parse::<u8>().ok());
            let saving_throws = arr(data, "saving_throws")
                .iter()
                .filter_map(Value::as_str)
                .filter_map(Ability::from_name)
                .collect();
            let skill_choices = arr(&data["skills"], "from")
                .iter()
                .filter_map(Value::as_str)
                .map(skill_slug)
                .collect();
            let (equipment_packages, starting_gold) =
                load_equipment(arr(data, "starting_equipment"));

            let weapon_mastery = column("weapon-mastery").map(|count| WeaponMastery {
                count,
                melee_only: feature(&level1, "Weapon Mastery")
                    .and_then(|f| str_at(f, "desc"))
                    .is_some_and(|d| d.contains("Simple or Martial Melee")),
            });
            let spellcasting = features.spellcasting_ability(&slug).map(|ability| {
                let cantrip_list = spells
                    .iter()
                    .filter(|s| s.get("level").and_then(Value::as_i64) == Some(0))
                    .filter(|s| arr(s, "classes").iter().any(|c| c.as_str() == Some(&slug)))
                    .filter_map(|s| str_at(s, "slug").map(str::to_string))
                    .collect();
                let spell_list: Vec<String> = spells
                    .iter()
                    .filter(|s| s.get("level").and_then(Value::as_i64) == Some(1))
                    .filter(|s| arr(s, "classes").iter().any(|c| c.as_str() == Some(&slug)))
                    .filter_map(|s| str_at(s, "slug").map(str::to_string))
                    .collect();

                SpellcastingDef {
                    ability,
                    cantrips_known: column("cantrips").unwrap_or(0) as usize,
                    spells_prepared: column("prepared-spells").unwrap_or(0) as usize,
                    cantrip_list,
                    spell_list,
                    grimoire_size: (slug == "wizard").then_some(6),
                }
            });

            ClassDef {
                id: slug.clone(),
                name: str_at(c, "name").unwrap_or_default().to_string(),
                hit_die: c.get("hit_die").and_then(Value::as_u64).unwrap_or(0) as u8,
                saving_throws,
                skill_choices,
                skill_count: data["skills"]["count"].as_u64().unwrap_or(0) as usize,
                armor_training: armor_training(str_at(data, "armor_training").unwrap_or_default()),
                equipment_packages,
                starting_gold,
                spellcasting,
                weapon_mastery,
                fighting_style: feature(&level1, "Fighting Style").is_some(),
                expertise_count: feature(&level1, "Expertise")
                    .and_then(|f| str_at(f, "desc"))
                    .and_then(expertise_count),
                divine_order: feature(&level1, "Divine Order")
                    .and_then(|f| str_at(f, "desc"))
                    .map(parse_bold_options),
                primal_order: feature(&level1, "Primal Order")
                    .and_then(|f| str_at(f, "desc"))
                    .map(parse_bold_options),
                eldritch_invocations: feature(&level1, "Eldritch Invocations").and_then(|_| {
                    feature_option(c, "Eldritch Invocation Options")
                        .and_then(|f| str_at(f, "desc"))
                        .map(parse_invocation_options)
                }),
            }
        })
        .collect()
}

fn load_backgrounds(backgrounds: &[Value]) -> Vec<BackgroundDef> {
    backgrounds
        .iter()
        .map(|b| {
            let data = &b["data"];
            let (equipment_packages, starting_gold) =
                load_equipment(arr(data, "starting_equipment"));
            let magic_initiate_class = str_at(data, "feat")
                .filter(|f| f.starts_with("Magic Initiate ("))
                .and_then(|f| f.split('(').nth(1))
                .and_then(|f| f.split(')').next())
                .map(|c| c.to_lowercase());

            BackgroundDef {
                id: str_at(b, "slug").unwrap_or_default().to_string(),
                name: str_at(b, "name").unwrap_or_default().to_string(),
                skills: arr(data, "skills")
                    .iter()
                    .filter_map(Value::as_str)
                    .map(skill_slug)
                    .collect(),
                ability_options: arr(data, "ability_scores")
                    .iter()
                    .filter_map(Value::as_str)
                    .filter_map(Ability::from_name)
                    .collect(),
                equipment_packages,
                starting_gold,
                magic_initiate_class,
            }
        })
        .collect()
}

fn load_feats(feats: &[Value]) -> Vec<FeatDef> {
    feats
        .iter()
        .map(|f| FeatDef {
            id: str_at(f, "slug").unwrap_or_default().to_string(),
            name: str_at(f, "name").unwrap_or_default().to_string(),
            is_origin: str_at(f, "feat_type") == Some("Origin"),
            is_fighting_style: str_at(f, "feat_type") == Some("Fighting Style"),
        })
        .collect()
}

fn weapon_is_melee(weapon: &Value) -> bool {
    !arr(weapon, "properties")
        .iter()
        .any(|p| str_at(&p["property"], "name") == Some("Ammunition"))
}

fn load_items(items: &[Value]) -> Result<Vec<ItemDef>, String> {
    items
        .iter()
        .filter(|i| i.get("is_magic").and_then(Value::as_bool) != Some(true))
        .map(|item| {
            let data = &item["data"];
            let armor = match data.get("armor").filter(|a| a.is_object()) {
                None => None,
                Some(_) => Some(equipment(item, 1, false)?.armor.expect("armor present")),
            };
            let weapon = data.get("weapon").filter(|w| w.is_object());

            Ok(ItemDef {
                id: str_at(item, "slug").unwrap_or_default().to_string(),
                name: str_at(item, "name").unwrap_or_default().to_string(),
                armor,
                weapon_melee: weapon.map(weapon_is_melee),
            })
        })
        .collect()
}

/// Builds a [`RulesData`] from the SRD 5.2 snapshot. Fails only if the
/// snapshot's shape does not match what this loader expects.
pub fn load(source: SrdSource, features: &FeatureRules) -> Result<RulesData, String> {
    let classes_json: Vec<Value> = source
        .classes
        .as_array()
        .cloned()
        .ok_or("classes.json: expected an array")?;
    let spells: Vec<Value> = source
        .spells
        .as_array()
        .cloned()
        .ok_or("spells.json: expected an array")?;
    let species: Vec<Value> = source
        .species
        .as_array()
        .cloned()
        .ok_or("species.json: expected an array")?;
    let backgrounds: Vec<Value> = source
        .backgrounds
        .as_array()
        .cloned()
        .ok_or("backgrounds.json: expected an array")?;
    let feats: Vec<Value> = source
        .feats
        .as_array()
        .cloned()
        .ok_or("feats.json: expected an array")?;
    let items: Vec<Value> = source
        .items
        .as_array()
        .cloned()
        .ok_or("items.json: expected an array")?;

    let classes = load_classes(&classes_json, features, &spells);
    let backgrounds = load_backgrounds(&backgrounds);
    let mut skills: Vec<String> = classes
        .iter()
        .flat_map(|c| c.skill_choices.iter().cloned())
        .chain(backgrounds.iter().flat_map(|b| b.skills.iter().cloned()))
        .collect();
    skills.sort();
    skills.dedup();

    Ok(RulesData {
        species: load_species(&species),
        classes,
        backgrounds,
        feats: load_feats(&feats),
        items: load_items(&items)?,
        skills,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_first_column_skips_header_and_separator() {
        let table = "| Dragon | Damage Type |\n|---|---|\n| Black | Acid |\n| Blue | Lightning |";
        assert_eq!(parse_table_first_column(table), ["Black", "Blue"]);
    }

    #[test]
    fn bold_options_only_keeps_sentence_headers() {
        let desc = "Choose one: **Forest Gnome.** You know *Minor Illusion*. **Rock Gnome.** You know *Mending*.";
        assert_eq!(parse_bold_options(desc), ["Forest Gnome", "Rock Gnome"]);
    }

    #[test]
    fn parenthesised_bullets_read_giant_names() {
        let desc =
            "- **Cloud's Jaunt (Cloud Giant)**. Teleport.\n- **Fire's Burn (Fire Giant)**. Burn.";
        assert_eq!(
            parse_parenthesised_bullets(desc),
            ["Cloud Giant", "Fire Giant"]
        );
    }

    #[test]
    fn keen_senses_reads_the_three_skills() {
        let desc = "You have proficiency in the Insight, Perception, or Survival skill.";
        assert_eq!(
            parse_keen_senses(desc),
            ["insight", "perception", "survival"]
        );
    }

    #[test]
    fn invocation_options_exclude_any_with_a_prerequisite() {
        let desc = "Intro.\n\n### Agonizing Blast\n\n*Prerequisite: Level 2+ Warlock*\n\nText.\n\n### Armor of Shadows\n\nYou can cast Mage Armor.";
        assert_eq!(parse_invocation_options(desc), ["Armor of Shadows"]);
    }

    #[test]
    fn expertise_count_reads_the_spelled_out_number() {
        assert_eq!(
            expertise_count("You gain Expertise in two of your skill proficiencies."),
            Some(2)
        );
    }

    #[test]
    fn skill_slug_is_kebab_case() {
        assert_eq!(skill_slug("Animal Handling"), "animal-handling");
        assert_eq!(skill_slug("Sleight of Hand"), "sleight-of-hand");
    }
}
