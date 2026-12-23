/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** error.rs
 */

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LifeError {
    #[error("the amount must be greater than 0")]
    InvalidAmount,
    #[error("the character is dead: revive it first")]
    CharacterIsDead,
    #[error("the character is not dead")]
    NotDead,
    #[error("a Long Rest needs at least 1 hit point")]
    LongRestAtZeroHitPoints,
    #[error("{requested} Hit Point Dice requested, {available} available")]
    NotEnoughHitDice { available: u8, requested: u8 },
    #[error("{roll} is not a d{die} result")]
    HitDieRollOutOfRange { roll: u8, die: u8 },
    #[error("spell level {0} is not between 1 and 9")]
    SpellLevelOutOfRange(u8),
    #[error("no level {0} spell slot left")]
    NoSpellSlotLeft(u8),
    #[error("no expended level {0} spell slot to recover")]
    NoSpellSlotExpended(u8),
    #[error("no item at position {0}")]
    UnknownItem(usize),
    #[error("{requested} requested, only {available} carried")]
    NotEnoughItems { available: u32, requested: u32 },
    #[error("an item needs a name and a quantity of at least 1")]
    InvalidItem,
    #[error("not enough of these coins")]
    NotEnoughCoins,
    #[error("the purse is worth {available_cp} cp, the price is {price_cp} cp")]
    NotEnoughMoney { available_cp: u64, price_cp: u64 },
    #[error("no note at position {0}")]
    UnknownNote(usize),
    #[error("a note needs a title of 1 to {0} characters")]
    InvalidNote(usize),
}
