/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** creation.rs
 */

use crate::model::{EquipmentEntry, EquipmentOption, Item, SKILLS, SkillChoice};
use std::collections::{BTreeMap, HashMap};

pub fn canonical(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

pub fn slugify(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-")
}

pub fn markdown_table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.trim().trim_matches('|').split('|').collect();
            match cells.as_slice() {
                [key, value] if !key.trim().is_empty() && !key.starts_with("---") => {
                    Some((key.trim().to_string(), value.trim().to_string()))
                }
                _ => None,
            }
        })
        .collect()
}

pub fn split_list(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut current = String::new();

    for c in text.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if c == ',' && depth == 0 {
            parts.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    parts.push(current);
    parts
        .iter()
        .flat_map(|p| p.split(" and "))
        .map(|p| {
            let p = p.trim();
            let p = p.strip_prefix("and ").unwrap_or(p);
            p.strip_prefix("or ").unwrap_or(p).trim().to_string()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

fn canonical_skill(name: &str) -> Option<String> {
    let key = canonical(name);

    SKILLS
        .iter()
        .find(|s| canonical(s) == key)
        .map(|s| s.to_string())
}

pub fn parse_skills(text: &str) -> Result<Vec<String>, String> {
    split_list(text)
        .iter()
        .map(|s| canonical_skill(s).ok_or_else(|| format!("unknown skill '{s}'")))
        .collect()
}

pub fn parse_skill_choice(text: &str) -> Result<SkillChoice, String> {
    let text = text.trim();
    let Some(rest) = text.strip_prefix("Choose ") else {
        let from = parse_skills(text)?;
        return Ok(SkillChoice {
            count: from.len() as u8,
            from,
        });
    };
    if let Some(any) = rest.strip_prefix("any ") {
        let count = leading_number(any).ok_or(format!("no count in '{text}'"))?;
        return Ok(SkillChoice {
            count: count as u8,
            from: SKILLS.iter().map(|s| s.to_string()).collect(),
        });
    }
    let (count, list) = rest
        .split_once(':')
        .ok_or_else(|| format!("no ':' in '{text}'"))?;
    let count: u8 = count
        .trim()
        .parse()
        .map_err(|_| format!("bad count in '{text}'"))?;

    Ok(SkillChoice {
        count,
        from: parse_skills(list)?,
    })
}

fn leading_number(text: &str) -> Option<i32> {
    let digits: String = text
        .trim()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();

    digits.parse().ok()
}

struct IndexedItem {
    slug: String,
    name: String,
    bundle: i32,
}

pub struct ItemIndex {
    exact: HashMap<String, IndexedItem>,
    groups: BTreeMap<String, Vec<String>>,
}

impl ItemIndex {
    pub fn new(items: &[Item]) -> Self {
        let mut index = ItemIndex {
            exact: HashMap::new(),
            groups: BTreeMap::new(),
        };
        let is_magic = |i: &Item| i.is_magic;
        let ordered = items
            .iter()
            .filter(|i| !is_magic(i))
            .chain(items.iter().filter(|i| is_magic(i)));

        for item in ordered {
            let bundle = item
                .name
                .split_once(" (")
                .map(|(_, paren)| paren.trim_end_matches(')'))
                .filter(|paren| paren.chars().all(|c| c.is_ascii_digit()))
                .and_then(|paren| paren.parse().ok())
                .unwrap_or(1);
            let mut add = |name: &str| {
                index
                    .exact
                    .entry(canonical(name))
                    .or_insert_with(|| IndexedItem {
                        slug: item.slug.clone(),
                        name: item.name.clone(),
                        bundle,
                    });
            };

            add(&item.name);
            if let Some((base, _)) = item.name.split_once(" (") {
                add(base);
            }
            if let Some((group, variant)) = item.name.split_once(", ") {
                add(&format!("{variant} {group}"));
                if !is_magic(item) {
                    index
                        .groups
                        .entry(canonical(group))
                        .or_default()
                        .push(item.slug.clone());
                }
            }
        }
        index
    }

    fn exact(&self, name: &str) -> Option<&IndexedItem> {
        let key = canonical(name);
        let singular = [key.strip_suffix("es"), key.strip_suffix('s')];

        self.exact.get(&key).or_else(|| {
            singular
                .into_iter()
                .flatten()
                .find_map(|k| self.exact.get(k))
        })
    }

    fn group(&self, name: &str) -> Option<&Vec<String>> {
        let key = canonical(name);

        self.groups
            .iter()
            .filter(|(group, _)| key.starts_with(group.as_str()))
            .max_by_key(|(group, _)| group.len())
            .map(|(_, slugs)| slugs)
    }

    pub fn resolve(&self, text: &str) -> EquipmentEntry {
        let text = text.trim();
        let mut quantity = leading_number(text).unwrap_or(1);
        let name = text.trim_start_matches(|c: char| c.is_ascii_digit()).trim();
        let (base, paren) = match name.split_once(" (") {
            Some((base, rest)) => (base.trim(), Some(rest.trim_end_matches(')'))),
            None => (name, None),
        };

        if let Some(n) = paren.and_then(leading_number) {
            quantity = n;
        }
        if let Some(item) = self.exact(name).or_else(|| self.exact(base)) {
            if quantity % item.bundle == 0 {
                quantity /= item.bundle;
            }
            return EquipmentEntry {
                name: item.name.clone(),
                quantity,
                item_slug: Some(item.slug.clone()),
                choices: Vec::new(),
            };
        }
        EquipmentEntry {
            name: name.to_string(),
            quantity,
            item_slug: None,
            choices: self.group(base).cloned().unwrap_or_default(),
        }
    }
}

pub fn parse_equipment(text: &str, index: &ItemIndex) -> Vec<EquipmentOption> {
    let text = text.replace('*', "");
    let bytes = text.as_bytes();
    let markers: Vec<(usize, char)> = (0..bytes.len().saturating_sub(2))
        .filter(|&i| {
            bytes[i] == b'('
                && bytes[i + 1].is_ascii_uppercase()
                && bytes[i + 2] == b')'
                && (i == 0 || bytes[i - 1] == b' ')
        })
        .map(|i| (i, bytes[i + 1] as char))
        .collect();
    let segments: Vec<(String, &str)> = if markers.is_empty() {
        let body = text.split_once(':').map_or(text.as_str(), |(_, b)| b);
        vec![("A".to_string(), body)]
    } else {
        markers
            .iter()
            .enumerate()
            .map(|(n, &(start, label))| {
                let end = markers.get(n + 1).map_or(text.len(), |m| m.0);
                (label.to_string(), &text[start + 3..end])
            })
            .collect()
    };

    segments
        .into_iter()
        .map(|(label, body)| {
            let body = body.trim();
            let body = body
                .strip_suffix(" or")
                .unwrap_or(body)
                .trim()
                .trim_end_matches([';', ',', '.'])
                .trim();
            let mut option = EquipmentOption {
                label,
                items: Vec::new(),
                gold: 0,
            };

            for part in split_list(body) {
                match part
                    .strip_suffix(" GP")
                    .and_then(|n| n.trim().parse::<i32>().ok())
                {
                    Some(gold) => option.gold += gold,
                    None => option.items.push(index.resolve(&part)),
                }
            }
            option
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn item(slug: &str, name: &str) -> Item {
        Item {
            slug: slug.into(),
            name: name.into(),
            item_type: "Gear".into(),
            rarity: None,
            is_magic: false,
            requires_attunement: false,
            data: json!({"magic": false}),
        }
    }

    fn index() -> ItemIndex {
        ItemIndex::new(&[
            item("chain-mail", "Chain Mail"),
            item("leather-armor", "Leather Armor"),
            item("javelin", "Javelin"),
            item("handaxe", "Handaxe"),
            item("pouch", "Pouch"),
            item("arrows-20", "Arrows (20)"),
            item("book", "Book"),
            item("parchment", "Parchment"),
            item("clothes-travelers", "Clothes, Traveler's"),
            item("holy-symbol-amulet", "Holy Symbol, Amulet)"),
            item("holy-symbol-emblem", "Holy Symbol, Emblem)"),
            item("druidic-focus-sprig", "Druidic Focus, Sprig of Mistletoe"),
            item("lute", "Musical Instrument, Lute"),
        ])
    }

    #[test]
    fn canonical_ignores_pdf_artifacts() {
        assert_eq!(canonical("Leather Ar mor"), canonical("Leather Armor"));
        assert_eq!(slugify("Rage Damage"), "rage-damage");
    }

    #[test]
    fn markdown_table_rows() {
        let table = "|||\n|---|---|\n|Hit Point Die|D10 per Fighter level|\n|Armor Training|Light|";
        let rows = markdown_table(table);

        assert_eq!(rows["Hit Point Die"], "D10 per Fighter level");
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn skill_choices() {
        let c =
            parse_skill_choice("Choose 2: Animal Handling, Arcana, Na ture, or Survival").unwrap();
        assert_eq!(c.count, 2);
        assert_eq!(c.from, ["Animal Handling", "Arcana", "Nature", "Survival"]);

        let any = parse_skill_choice("Choose any 3 skills").unwrap();
        assert_eq!((any.count, any.from.len()), (3, 18));

        let fixed = parse_skill_choice("Sleight of Hand and Stealth").unwrap();
        assert_eq!((fixed.count, fixed.from.len()), (2, 2));
        assert!(parse_skill_choice("Choose 2: Cooking").is_err());
    }

    #[test]
    fn equipment_options_and_gold() {
        let text = "Choose A, B, or C: (A) Chain Mail, 8 Javelins, 4 Handaxes, and 4 GP; \
                    (B) Leather Ar mor, 20 Ar rows, and 11 GP; or (C) 155 GP";
        let options = parse_equipment(text, &index());

        assert_eq!(options.len(), 3);
        assert_eq!(options[0].gold, 4);
        assert_eq!(options[0].items[1].item_slug.as_deref(), Some("javelin"));
        assert_eq!(options[0].items[1].quantity, 8);
        assert_eq!(options[0].items[2].item_slug.as_deref(), Some("handaxe"));
        assert_eq!(
            options[1].items[0].item_slug.as_deref(),
            Some("leather-armor")
        );
        assert_eq!(options[1].items[1].item_slug.as_deref(), Some("arrows-20"));
        assert_eq!(
            options[1].items[1].quantity, 1,
            "20 Arrows = 1 bundle of 20"
        );
        assert!(options[2].items.is_empty());
        assert_eq!(options[2].gold, 155);
    }

    #[test]
    fn background_equipment_with_parentheses() {
        let text = "*Choose A or B:* (A) Book (prayers), Holy Symbol, Parchment (10 sheets), \
                    2 Pouches, Traveler's Clothes, 8 GP; or (B) 50 GP";
        let options = parse_equipment(text, &index());
        let a = &options[0].items;

        assert_eq!(a[0].item_slug.as_deref(), Some("book"));
        assert_eq!(a[1].item_slug, None);
        assert_eq!(a[1].choices.len(), 2);
        assert_eq!(
            (a[2].item_slug.as_deref(), a[2].quantity),
            (Some("parchment"), 10)
        );
        assert_eq!(
            (a[3].item_slug.as_deref(), a[3].quantity),
            (Some("pouch"), 2)
        );
        assert_eq!(a[4].item_slug.as_deref(), Some("clothes-travelers"));
        assert_eq!((options[0].gold, options[1].gold), (8, 50));
    }

    #[test]
    fn focus_and_generic_choices() {
        let idx = index();

        let focus = idx.resolve("Druidic Focus (sprig of mistletoe)");
        assert_eq!(focus.item_slug.as_deref(), Some("druidic-focus-sprig"));

        let instrument = idx.resolve("Musical Instrument of your choice");
        assert_eq!(instrument.choices, ["lute"]);

        let unknown = idx.resolve("Spellbook");
        assert!(unknown.item_slug.is_none() && unknown.choices.is_empty());
    }
}
