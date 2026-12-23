/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** currency.rs
 */


use crate::stats::Currency;

const COINS: [(Coin, u64); 5] = [
    (Coin::Cp, 1),
    (Coin::Sp, 10),
    (Coin::Ep, 50),
    (Coin::Gp, 100),
    (Coin::Pp, 1000),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Coin {
    Cp,
    Sp,
    Ep,
    Gp,
    Pp,
}

fn slot(purse: &mut Currency, coin: Coin) -> &mut u32 {
    match coin {
        Coin::Cp => &mut purse.cp,
        Coin::Sp => &mut purse.sp,
        Coin::Ep => &mut purse.ep,
        Coin::Gp => &mut purse.gp,
        Coin::Pp => &mut purse.pp,
    }
}

pub fn value_cp(purse: &Currency) -> u64 {
    let mut purse = *purse;

    COINS
        .iter()
        .map(|(coin, value)| u64::from(*slot(&mut purse, *coin)) * value)
        .sum()
}

pub fn add(a: &Currency, b: &Currency) -> Currency {
    Currency {
        cp: a.cp.saturating_add(b.cp),
        sp: a.sp.saturating_add(b.sp),
        ep: a.ep.saturating_add(b.ep),
        gp: a.gp.saturating_add(b.gp),
        pp: a.pp.saturating_add(b.pp),
    }
}

pub fn subtract(a: &Currency, b: &Currency) -> Option<Currency> {
    Some(Currency {
        cp: a.cp.checked_sub(b.cp)?,
        sp: a.sp.checked_sub(b.sp)?,
        ep: a.ep.checked_sub(b.ep)?,
        gp: a.gp.checked_sub(b.gp)?,
        pp: a.pp.checked_sub(b.pp)?,
    })
}

pub fn pay(purse: &Currency, price_cp: u64) -> Option<Currency> {
    if value_cp(purse) < price_cp {
        return None;
    }
    let mut left = *purse;
    let mut remaining = price_cp;

    for (coin, value) in COINS {
        let count = slot(&mut left, coin);
        let used = (u64::from(*count)).min(remaining / value);

        *count -= used as u32;
        remaining -= used * value;
    }
    if remaining > 0 {
        let (coin, value) = COINS
            .into_iter()
            .find(|(coin, _)| *slot(&mut left, *coin) > 0)
            .expect("the purse is worth enough");
        *slot(&mut left, coin) -= 1;
        let mut change = value - remaining;
        for (coin, value) in [(Coin::Gp, 100), (Coin::Sp, 10), (Coin::Cp, 1)] {
            *slot(&mut left, coin) += (change / value) as u32;
            change %= value;
        }
    }
    Some(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn purse(cp: u32, sp: u32, ep: u32, gp: u32, pp: u32) -> Currency {
        Currency { cp, sp, ep, gp, pp }
    }

    #[test]
    fn coin_values() {
        assert_eq!(value_cp(&purse(1, 1, 1, 1, 1)), 1 + 10 + 50 + 100 + 1000);
    }

    #[test]
    fn pay_with_exact_coins() {
        assert_eq!(pay(&purse(0, 5, 0, 2, 0), 150), Some(purse(0, 0, 0, 1, 0)));
    }

    #[test]
    fn pay_with_change() {
        assert_eq!(pay(&purse(0, 3, 0, 1, 0), 35), Some(purse(5, 9, 0, 0, 0)));
        assert_eq!(pay(&purse(0, 0, 0, 0, 1), 100), Some(purse(0, 0, 0, 9, 0)));
    }

    #[test]
    fn cannot_pay_more_than_the_purse() {
        assert_eq!(pay(&purse(0, 0, 0, 1, 0), 101), None);
    }

    #[test]
    fn value_is_kept_after_paying() {
        let before = purse(7, 3, 1, 4, 2);
        let after = pay(&before, 1234).unwrap();

        assert_eq!(value_cp(&after), value_cp(&before) - 1234);
    }
}
