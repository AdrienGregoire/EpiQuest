/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** scaling.rs
 */

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Pool {
    dice: BTreeMap<u32, i64>,
    flat: i64,
}

impl Pool {
    fn parse(formula: &str) -> Option<Pool> {
        let expr = dice::parse(formula).ok()?;
        let mut pool = Pool::default();

        for (op, term) in expr.terms {
            let sign = if op == dice::Operator::Sub { -1 } else { 1 };
            match term {
                dice::ExprTerm::Dice {
                    count,
                    sides,
                    modifier: None,
                } => *pool.dice.entry(sides).or_default() += sign * i64::from(count),
                dice::ExprTerm::Constant(c) => pool.flat += sign * c,
                dice::ExprTerm::Dice { .. } => return None,
            }
        }
        pool.dice.retain(|_, count| *count != 0);
        Some(pool)
    }

    fn combine(&self, other: &Pool, factor: i64) -> Pool {
        let mut out = self.clone();

        for (sides, count) in &other.dice {
            *out.dice.entry(*sides).or_default() += factor * count;
        }
        out.flat += factor * other.flat;
        out.dice.retain(|_, count| *count != 0);
        out
    }

    fn is_zero(&self) -> bool {
        self.dice.is_empty() && self.flat == 0
    }

    fn render(&self) -> Option<String> {
        let mut parts = Vec::new();

        for (sides, count) in &self.dice {
            if *count < 0 {
                return None;
            }
            parts.push(format!("{count}d{sides}"));
        }
        match self.flat {
            0 => {}
            f if f > 0 => parts.push(f.to_string()),
            _ => return None,
        }
        (!parts.is_empty()).then(|| parts.join(" + "))
    }
}

pub fn per_slot_increment(
    base: &str,
    spell_level: u8,
    by_slot: &[(u8, String)],
) -> Result<Option<String>, String> {
    let base_pool = Pool::parse(base).ok_or(format!("unreadable dice '{base}'"))?;
    let Some((first_slot, first)) = by_slot.iter().min_by_key(|(slot, _)| *slot) else {
        return Ok(None);
    };
    let first_pool = Pool::parse(first).ok_or(format!("unreadable dice '{first}'"))?;
    let steps = i64::from(first_slot.saturating_sub(spell_level).max(1));
    let total = first_pool.combine(&base_pool, -1);

    if total.is_zero() {
        return Ok(None);
    }
    let step = Pool {
        dice: total.dice.iter().map(|(s, c)| (*s, c / steps)).collect(),
        flat: total.flat / steps,
    };
    for (slot, formula) in by_slot {
        let pool = Pool::parse(formula).ok_or(format!("unreadable dice '{formula}'"))?;
        let expected = base_pool.combine(&step, i64::from(slot.saturating_sub(spell_level)));

        if pool != expected {
            return Err(format!(
                "irregular upcasting ('{formula}' at slot level {slot})"
            ));
        }
    }
    step.render()
        .map(Some)
        .ok_or_else(|| "upcasting is not a positive increment".to_string())
}

pub fn is_standard_cantrip_scaling(base: &str, by_level: &[(u8, String)]) -> bool {
    let Some(base_pool) = Pool::parse(base) else {
        return false;
    };
    !by_level.is_empty()
        && by_level.iter().all(|(level, formula)| {
            let factor = match level {
                5 => 2,
                11 => 3,
                17 => 4,
                _ => return false,
            };
            Pool::parse(formula).is_some_and(|pool| {
                pool.flat == base_pool.flat
                    && pool.dice
                        == base_pool
                            .dice
                            .iter()
                            .map(|(s, c)| (*s, c * factor))
                            .collect()
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slots(values: &[(u8, &str)]) -> Vec<(u8, String)> {
        values.iter().map(|(l, f)| (*l, f.to_string())).collect()
    }

    #[test]
    fn dice_increment() {
        let by_slot = slots(&[(4, "9d6"), (5, "10d6"), (9, "14d6")]);

        assert_eq!(
            per_slot_increment("8d6", 3, &by_slot),
            Ok(Some("1d6".into()))
        );
    }

    #[test]
    fn flat_increment() {
        let by_slot = slots(&[(2, "2d4 + 9"), (3, "2d4 + 14")]);

        assert_eq!(
            per_slot_increment("2d4 + 4", 1, &by_slot),
            Ok(Some("5".into()))
        );
    }

    #[test]
    fn no_change_and_irregular() {
        assert_eq!(
            per_slot_increment("1d4", 1, &slots(&[(2, "1d4")])),
            Ok(None)
        );
        assert!(per_slot_increment("2d8", 1, &slots(&[(2, "4d8"), (3, "5d8")])).is_err());
    }

    #[test]
    fn cantrip_progression() {
        let by_level = slots(&[(5, "2d10"), (11, "3d10"), (17, "4d10")]);

        assert!(is_standard_cantrip_scaling("1d10", &by_level));
        assert!(!is_standard_cantrip_scaling("1d10", &slots(&[(5, "1d12")])));
    }
}
