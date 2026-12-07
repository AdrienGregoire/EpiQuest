/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** weapons.rs
 */


use super::{Draft, text};
use crate::model::{Item, MappedAction};
use regex::Regex;
use rules::effect::{
    Action, Activation, AttackKind, Duration, EFFECT_FORMAT_VERSION, Effect, Formula, Range,
    Resolution, Source, SourceKind, Targeting,
};
use serde_json::Value;
use std::sync::LazyLock;

static RANGE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Range (\d+)/(\d+)").unwrap());

const MODELLED: [&str; 5] = ["finesse", "thrown", "ammunition", "reach", "versatile"];

struct Weapon<'a> {
    item: &'a Item,
    dice: String,
    damage_type: rules::effect::DamageType,
    properties: Vec<(String, Option<String>)>,
}

impl Weapon<'_> {
    fn property(&self, name: &str) -> Option<Option<&str>> {
        self.properties
            .iter()
            .find(|(p, _)| p == name)
            .map(|(_, detail)| detail.as_deref())
    }

    fn range_of(&self, property: &str) -> Option<Range> {
        let detail = self.property(property)??;
        let c = RANGE.captures(detail)?;

        Some(Range::Feet {
            normal: c[1].parse().ok()?,
            long: c[2].parse().ok(),
        })
    }

    fn attack(
        &self,
        name: String,
        kind: AttackKind,
        ability: &str,
        dice: &str,
        range: Range,
    ) -> Action {
        let damage = if dice.contains('d') || dice.parse::<i64>().is_ok() {
            format!("{dice} + @{ability}")
        } else {
            format!("@{ability}")
        };

        Action {
            format_version: EFFECT_FORMAT_VERSION,
            name,
            source: Source {
                kind: SourceKind::Weapon,
                slug: Some(self.item.slug.clone()),
                spell_level: None,
            },
            activation: Activation::Action,
            cost: vec![],
            range,
            targeting: Targeting::Single {
                filter: Default::default(),
            },
            resolution: Resolution::Attack {
                attack: kind,
                bonus: Formula::new(format!("@prof + @{ability}")),
                on_hit: vec![Effect::Damage {
                    formula: Formula::new(damage),
                    damage_type: self.damage_type,
                    per_slot_level: None,
                    cantrip_scaling: false,
                }],
                on_miss: vec![],
            },
            duration: Duration::Instantaneous,
            concentration: false,
            description: String::new(),
        }
    }
}

fn read(item: &Item) -> Option<Weapon<'_>> {
    let weapon = item.data.get("weapon").filter(|w| w.is_object())?;
    let properties = weapon
        .get("properties")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter_map(|p| {
            let name = p.get("property")?.get("name")?.as_str()?.to_lowercase();
            let detail = p.get("detail").and_then(Value::as_str).map(str::to_string);
            Some((name, detail))
        })
        .collect();

    Some(Weapon {
        item,
        dice: weapon.get("damage_dice")?.as_str()?.trim().to_string(),
        damage_type: text::damage_type(weapon.get("damage_type")?.get("name")?.as_str()?)?,
        properties,
    })
}

pub fn map_weapon(item: &Item) -> Vec<MappedAction> {
    let Some(weapon) = read(item) else {
        return vec![];
    };
    let finesse = weapon.property("finesse").is_some();
    let melee_ability = if finesse { "finesse" } else { "str" };
    let base_slug = format!("weapon:{}", item.slug);
    let other_properties: Vec<&str> = weapon
        .properties
        .iter()
        .map(|(p, _)| p.as_str())
        .filter(|p| !MODELLED.contains(p))
        .collect();
    let info = (!other_properties.is_empty()).then(|| {
        format!(
            "properties not modelled by the attack: {}",
            other_properties.join(", ")
        )
    });
    let mut out = Vec::new();
    let mut push = |slug: String, action: Action| {
        let mut draft = Draft::default();
        if let Some(info) = &info {
            draft.note(info.clone());
        }
        out.push(draft.finish(
            slug,
            SourceKind::Weapon,
            &item.slug,
            &action.name.clone(),
            Some(action),
        ));
    };

    if let Some(range) = weapon.range_of("ammunition") {
        let action = weapon.attack(
            item.name.clone(),
            AttackKind::RangedWeapon,
            "dex",
            &weapon.dice,
            range,
        );
        push(base_slug.clone(), action);
    } else {
        let reach = if weapon.property("reach").is_some() {
            10
        } else {
            5
        };
        let melee = Range::Feet {
            normal: reach,
            long: None,
        };
        let action = weapon.attack(
            item.name.clone(),
            AttackKind::MeleeWeapon,
            melee_ability,
            &weapon.dice,
            melee.clone(),
        );
        push(base_slug.clone(), action);
        if let Some(range) = weapon.range_of("thrown") {
            let name = format!("{} (thrown)", item.name);
            let action = weapon.attack(
                name,
                AttackKind::RangedWeapon,
                melee_ability,
                &weapon.dice,
                range,
            );
            push(format!("{base_slug}:thrown"), action);
        }
        if let Some(Some(dice)) = weapon.property("versatile") {
            let name = format!("{} (two-handed)", item.name);
            let action = weapon.attack(name, AttackKind::MeleeWeapon, melee_ability, dice, melee);
            push(format!("{base_slug}:two-handed"), action);
        }
    }
    out
}
