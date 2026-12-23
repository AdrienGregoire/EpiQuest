/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** state.rs
 */

use crate::creation::{Character, modifier};
use crate::stats::{ArmorStats, Currency, Equipment};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub hit_point_maximum: i32,
    pub hit_die: u8,
    pub level: u8,
    pub constitution_modifier: i32,
    pub spell_slots: Vec<u8>,
    pub pact_magic: bool,
}

impl Limits {
    pub fn for_character(
        character: &Character,
        hit_die: u8,
        spell_slots: &[u8],
        pact_magic: bool,
    ) -> Limits {
        let mut slots = spell_slots.to_vec();

        slots.resize(9, 0);
        Limits {
            hit_point_maximum: character.max_hp,
            hit_die,
            level: character.level,
            constitution_modifier: i32::from(modifier(character.ability_scores.constitution)),
            spell_slots: slots,
            pact_magic,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InventoryItem {
    #[serde(default)]
    pub item_id: Option<String>,
    pub name: String,
    pub quantity: u32,
    #[serde(default)]
    pub weight_lb: f64,
    #[serde(default)]
    pub equipped: bool,
    #[serde(default)]
    pub armor: Option<ArmorStats>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Note {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Unharmed,
    Wounded,
    Bloodied,
    Unconscious,
    Dead,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterState {
    pub hit_points: i32,
    #[serde(default)]
    pub temporary_hit_points: i32,
    #[serde(default)]
    pub dead: bool,
    #[serde(default)]
    pub hit_dice_spent: u8,
    #[serde(default)]
    pub spell_slots_expended: Vec<u8>,
    #[serde(default)]
    pub inventory: Vec<InventoryItem>,
    #[serde(default)]
    pub currency: Currency,
    #[serde(default)]
    pub notes: Vec<Note>,
}

impl CharacterState {
    pub fn new(limits: &Limits) -> CharacterState {
        CharacterState {
            hit_points: limits.hit_point_maximum,
            temporary_hit_points: 0,
            dead: false,
            hit_dice_spent: 0,
            spell_slots_expended: vec![0; 9],
            inventory: Vec::new(),
            currency: Currency::default(),
            notes: Vec::new(),
        }
    }

    pub fn status(&self, limits: &Limits) -> HealthStatus {
        match self.hit_points {
            _ if self.dead => HealthStatus::Dead,
            0 => HealthStatus::Unconscious,
            hp if hp >= limits.hit_point_maximum => HealthStatus::Unharmed,
            hp if hp * 2 <= limits.hit_point_maximum => HealthStatus::Bloodied,
            _ => HealthStatus::Wounded,
        }
    }

    pub fn hit_dice_available(&self, limits: &Limits) -> u8 {
        limits.level.saturating_sub(self.hit_dice_spent)
    }

    pub fn spell_slots_available(&self, limits: &Limits) -> Vec<u8> {
        (0..9)
            .map(|i| {
                let max = limits.spell_slots.get(i).copied().unwrap_or(0);
                let used = self.spell_slots_expended.get(i).copied().unwrap_or(0);
                max.saturating_sub(used)
            })
            .collect()
    }

    pub fn equipment(&self) -> Vec<Equipment> {
        self.inventory
            .iter()
            .map(|i| Equipment {
                name: i.name.clone(),
                quantity: i.quantity,
                weight_lb: i.weight_lb,
                equipped: i.equipped,
                armor: i.armor.clone(),
            })
            .collect()
    }

    pub fn clamp(&mut self, limits: &Limits) {
        self.hit_points = self.hit_points.clamp(0, limits.hit_point_maximum.max(0));
        self.hit_dice_spent = self.hit_dice_spent.min(limits.level);
        self.spell_slots_expended.resize(9, 0);
        for (used, max) in self
            .spell_slots_expended
            .iter_mut()
            .zip(&limits.spell_slots)
        {
            *used = (*used).min(*max);
        }
    }
}
