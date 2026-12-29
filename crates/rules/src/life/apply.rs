/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** apply.rs
 */

use super::command::{LifeCommand, LifeOutcome};
use super::currency::{add, pay, subtract, value_cp};
use super::error::LifeError;
use super::state::{CharacterState, InventoryItem, Limits};

pub const MAX_NOTE_TITLE: usize = 100;

fn positive(amount: u32) -> Result<i32, LifeError> {
    match amount {
        0 => Err(LifeError::InvalidAmount),
        n => Ok(i32::try_from(n).unwrap_or(i32::MAX)),
    }
}

fn alive(state: &CharacterState) -> Result<(), LifeError> {
    if state.dead {
        Err(LifeError::CharacterIsDead)
    } else {
        Ok(())
    }
}

fn take_damage(s: &mut CharacterState, limits: &Limits, amount: i32) -> String {
    let absorbed = amount.min(s.temporary_hit_points);
    let rest = amount - absorbed;
    let before = s.hit_points;
    let mut summary = format!("Took {amount} damage");

    s.temporary_hit_points -= absorbed;
    if absorbed > 0 {
        summary.push_str(&format!(" ({absorbed} absorbed by temporary hit points)"));
    }
    if rest >= s.hit_points {
        let overflow = rest - s.hit_points;
        s.hit_points = 0;
        if overflow >= limits.hit_point_maximum {
            s.dead = true;
            summary.push_str(&format!(": {before} → 0 HP, killed by massive damage"));
            return summary;
        }
        if before == 0 && rest > 0 {
            summary.push_str(": at 0 HP, one Death Saving Throw failure");
            return summary;
        }
    } else {
        s.hit_points -= rest;
    }
    summary.push_str(&format!(": {before} → {} HP", s.hit_points));
    summary
}

fn heal(s: &mut CharacterState, limits: &Limits, amount: i32) -> String {
    let before = s.hit_points;

    s.hit_points = (s.hit_points + amount).min(limits.hit_point_maximum);
    format!(
        "Healed {} of {amount} hit points: {before} → {} HP",
        s.hit_points - before,
        s.hit_points
    )
}

fn short_rest(s: &mut CharacterState, limits: &Limits, rolls: &[u8]) -> Result<String, LifeError> {
    let available = s.hit_dice_available(limits);
    let requested = u8::try_from(rolls.len()).unwrap_or(u8::MAX);

    if requested > available {
        return Err(LifeError::NotEnoughHitDice {
            available,
            requested,
        });
    }
    if let Some(roll) = rolls.iter().find(|r| !(1..=limits.hit_die).contains(r)) {
        return Err(LifeError::HitDieRollOutOfRange {
            roll: *roll,
            die: limits.hit_die,
        });
    }
    let regained: i32 = rolls
        .iter()
        .map(|r| (i32::from(*r) + limits.constitution_modifier).max(1))
        .sum();
    let before = s.hit_points;

    s.hit_dice_spent += requested;
    s.hit_points = (s.hit_points + regained).min(limits.hit_point_maximum);
    let mut summary = format!(
        "Short Rest: {requested} Hit Point Dice spent, {before} → {} HP",
        s.hit_points
    );
    if limits.pact_magic {
        s.spell_slots_expended = vec![0; 9];
        summary.push_str(", Pact Magic slots regained");
    }
    Ok(summary)
}

fn long_rest(s: &mut CharacterState, limits: &Limits) -> Result<String, LifeError> {
    if s.hit_points == 0 {
        return Err(LifeError::LongRestAtZeroHitPoints);
    }
    s.hit_points = limits.hit_point_maximum;
    s.temporary_hit_points = 0;
    s.hit_dice_spent = 0;
    s.spell_slots_expended = vec![0; 9];
    Ok(format!(
        "Long Rest: {} HP, every Hit Point Die and spell slot regained",
        s.hit_points
    ))
}

fn slot_index(level: u8) -> Result<usize, LifeError> {
    match level {
        1..=9 => Ok(usize::from(level) - 1),
        _ => Err(LifeError::SpellLevelOutOfRange(level)),
    }
}

fn item_at(s: &mut CharacterState, index: usize) -> Result<&mut InventoryItem, LifeError> {
    s.inventory
        .get_mut(index)
        .ok_or(LifeError::UnknownItem(index))
}

fn add_item(s: &mut CharacterState, item: &InventoryItem) -> Result<String, LifeError> {
    if item.name.trim().is_empty()
        || item.quantity == 0
        || !item.weight_lb.is_finite()
        || item.weight_lb < 0.0
    {
        return Err(LifeError::InvalidItem);
    }
    let same = s.inventory.iter_mut().find(|i| {
        i.item_id.is_some() && i.item_id == item.item_id && !i.equipped && !item.equipped
    });
    match same {
        Some(line) => line.quantity += item.quantity,
        None => s.inventory.push(item.clone()),
    }
    Ok(format!("Added {} × {}", item.quantity, item.name))
}

fn check_note(title: &str) -> Result<(), LifeError> {
    let length = title.trim().chars().count();

    if length == 0 || length > MAX_NOTE_TITLE {
        Err(LifeError::InvalidNote(MAX_NOTE_TITLE))
    } else {
        Ok(())
    }
}

pub fn apply(
    state: &CharacterState,
    limits: &Limits,
    command: &LifeCommand,
) -> Result<LifeOutcome, LifeError> {
    let mut s = state.clone();

    s.spell_slots_expended.resize(9, 0);
    let summary = match command {
        LifeCommand::TakeDamage { amount } => {
            alive(&s)?;
            take_damage(&mut s, limits, positive(*amount)?)
        }
        LifeCommand::Heal { amount } => {
            alive(&s)?;
            heal(&mut s, limits, positive(*amount)?)
        }
        LifeCommand::GainTemporaryHitPoints { amount } => {
            alive(&s)?;
            let new = positive(*amount)?;
            let before = s.temporary_hit_points;
            s.temporary_hit_points = before.max(new);
            format!(
                "Temporary hit points: {before} → {}",
                s.temporary_hit_points
            )
        }
        LifeCommand::SetTemporaryHitPoints { amount } => {
            alive(&s)?;
            let before = s.temporary_hit_points;
            s.temporary_hit_points = i32::try_from(*amount).unwrap_or(i32::MAX);
            format!(
                "Temporary hit points set: {before} → {}",
                s.temporary_hit_points
            )
        }
        LifeCommand::ShortRest { hit_die_rolls } => {
            alive(&s)?;
            short_rest(&mut s, limits, hit_die_rolls)?
        }
        LifeCommand::LongRest => {
            alive(&s)?;
            long_rest(&mut s, limits)?
        }
        LifeCommand::ExpendSpellSlot { level } => {
            let i = slot_index(*level)?;
            if s.spell_slots_available(limits)[i] == 0 {
                return Err(LifeError::NoSpellSlotLeft(*level));
            }
            s.spell_slots_expended[i] += 1;
            format!(
                "Level {level} spell slot expended ({} left)",
                s.spell_slots_available(limits)[i]
            )
        }
        LifeCommand::RecoverSpellSlot { level } => {
            let i = slot_index(*level)?;
            if s.spell_slots_expended[i] == 0 {
                return Err(LifeError::NoSpellSlotExpended(*level));
            }
            s.spell_slots_expended[i] -= 1;
            format!("Level {level} spell slot recovered")
        }
        LifeCommand::Revive { hit_points } => {
            if !s.dead {
                return Err(LifeError::NotDead);
            }
            s.dead = false;
            s.hit_points = positive(*hit_points)?.min(limits.hit_point_maximum);
            format!("Revived with {} HP", s.hit_points)
        }
        LifeCommand::AddItem { item } => add_item(&mut s, item)?,
        LifeCommand::RemoveItem { index, quantity } => {
            let requested = u32::try_from(positive(*quantity)?).unwrap_or(0);
            let line = item_at(&mut s, *index)?;
            if requested > line.quantity {
                return Err(LifeError::NotEnoughItems {
                    available: line.quantity,
                    requested,
                });
            }
            line.quantity -= requested;
            let name = line.name.clone();
            if line.quantity == 0 {
                s.inventory.remove(*index);
            }
            format!("Removed {requested} × {name}")
        }
        LifeCommand::SetEquipped { index, equipped } => {
            let line = item_at(&mut s, *index)?;
            line.equipped = *equipped;
            format!(
                "{} {}",
                line.name,
                if *equipped { "equipped" } else { "unequipped" }
            )
        }
        LifeCommand::GainCurrency { coins } => {
            s.currency = add(&s.currency, coins);
            format!("Gained {} cp worth of coins", value_cp(coins))
        }
        LifeCommand::SpendCurrency { coins } => {
            s.currency = subtract(&s.currency, coins).ok_or(LifeError::NotEnoughCoins)?;
            format!("Spent {} cp worth of coins", value_cp(coins))
        }
        LifeCommand::Pay { price } => {
            let price_cp = value_cp(price);
            s.currency = pay(&s.currency, price_cp).ok_or(LifeError::NotEnoughMoney {
                available_cp: value_cp(&s.currency),
                price_cp,
            })?;
            format!("Paid {price_cp} cp")
        }
        LifeCommand::AddNote { title, body } => {
            check_note(title)?;
            s.notes.push(super::state::Note {
                title: title.trim().to_string(),
                body: body.clone(),
            });
            format!("Note added: {}", title.trim())
        }
        LifeCommand::EditNote { index, title, body } => {
            check_note(title)?;
            let note = s
                .notes
                .get_mut(*index)
                .ok_or(LifeError::UnknownNote(*index))?;
            note.title = title.trim().to_string();
            note.body = body.clone();
            format!("Note edited: {}", note.title)
        }
        LifeCommand::RemoveNote { index } => {
            if *index >= s.notes.len() {
                return Err(LifeError::UnknownNote(*index));
            }
            let note = s.notes.remove(*index);
            format!("Note removed: {}", note.title)
        }
    };
    Ok(LifeOutcome { state: s, summary })
}
