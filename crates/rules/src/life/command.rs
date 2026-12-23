/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** command.rs
 */

use super::state::{CharacterState, InventoryItem};
use crate::stats::Currency;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum LifeCommand {
    TakeDamage {
        amount: u32,
    },
    Heal {
        amount: u32,
    },
    GainTemporaryHitPoints {
        amount: u32,
    },
    SetTemporaryHitPoints {
        amount: u32,
    },
    ShortRest {
        #[serde(default)]
        hit_die_rolls: Vec<u8>,
    },
    LongRest,
    ExpendSpellSlot {
        level: u8,
    },
    RecoverSpellSlot {
        level: u8,
    },
    Revive {
        hit_points: u32,
    },
    AddItem {
        item: InventoryItem,
    },
    RemoveItem {
        index: usize,
        quantity: u32,
    },
    SetEquipped {
        index: usize,
        equipped: bool,
    },
    GainCurrency {
        coins: Currency,
    },
    SpendCurrency {
        coins: Currency,
    },
    Pay {
        price: Currency,
    },
    AddNote {
        title: String,
        #[serde(default)]
        body: String,
    },
    EditNote {
        index: usize,
        title: String,
        #[serde(default)]
        body: String,
    },
    RemoveNote {
        index: usize,
    },
}

>#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LifeOutcome {
    pub state: CharacterState,
    pub summary: String,
}
