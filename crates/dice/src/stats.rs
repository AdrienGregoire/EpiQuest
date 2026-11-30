/*
 ** EPITECH PROJECT, 2026
 ** stats.rs
 ** File description:
 ** Exact probability distribution of a dice expression
 */

use serde::{Deserialize, Serialize};

use crate::ast::{DiceModifier, Expr, ExprTerm, Operator};
use crate::error::DiceError;
use crate::limits::MAX_ANALYSIS_COST;

const EXPLOSION_EPSILON: f64 = 1e-12;
const MAX_EXPLOSION_LEVELS: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    pub value: i64,
    pub probability: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Distribution {
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub mean: f64,
    pub outcomes: Vec<Outcome>,
}

struct Budget {
    remaining: u64,
}

impl Budget {
    fn charge(&mut self, cost: u64) -> Result<(), DiceError> {
        if cost > self.remaining {
            return Err(DiceError::TooComplex);
        }
        self.remaining -= cost;
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Pmf {
    offset: i64,
    probs: Vec<f64>,
}

impl Pmf {
    fn constant(value: i64) -> Self {
        Self {
            offset: value,
            probs: vec![1.0],
        }
    }

    fn shifted(mut self, delta: i64) -> Self {
        self.offset += delta;
        self
    }

    fn negated(self) -> Self {
        let max = self.offset + self.probs.len() as i64 - 1;
        let mut probs = self.probs;

        probs.reverse();
        Self {
            offset: -max,
            probs,
        }
    }

    fn convolve(&self, other: &Pmf, budget: &mut Budget) -> Result<Pmf, DiceError> {
        let cost = (self.probs.len() as u64).saturating_mul(other.probs.len() as u64);

        budget.charge(cost)?;
        let mut probs = vec![0.0; self.probs.len() + other.probs.len() - 1];

        for (i, a) in self.probs.iter().enumerate() {
            if *a == 0.0 {
                continue;
            }
            for (j, b) in other.probs.iter().enumerate() {
                probs[i + j] += a * b;
            }
        }
        Ok(Pmf {
            offset: self.offset + other.offset,
            probs,
        })
    }

    fn into_distribution(self, unbounded_below: bool, unbounded_above: bool) -> Distribution {
        let min = (!unbounded_below).then_some(self.offset);
        let max = (!unbounded_above).then_some(self.offset + self.probs.len() as i64 - 1);
        let outcomes: Vec<Outcome> = self
            .probs
            .iter()
            .enumerate()
            .filter(|(_, p)| **p > 0.0)
            .map(|(i, p)| Outcome {
                value: self.offset + i as i64,
                probability: *p,
            })
            .collect();
        let mean = outcomes
            .iter()
            .map(|o| o.value as f64 * o.probability)
            .sum();

        Distribution {
            min,
            max,
            mean,
            outcomes,
        }
    }
}

fn uniform_pmf(sides: u32) -> Pmf {
    Pmf {
        offset: 1,
        probs: vec![1.0 / f64::from(sides); sides as usize],
    }
}

fn reroll_pmf(sides: u32, threshold: u32) -> Pmf {
    let sf = f64::from(sides);
    let second_roll = f64::from(threshold.min(sides)) / sf / sf;
    let probs = (1..=sides)
        .map(|value| {
            let first_roll = if value > threshold { 1.0 / sf } else { 0.0 };

            first_roll + second_roll
        })
        .collect();

    Pmf { offset: 1, probs }
}

fn exploding_pmf(sides: u32) -> Pmf {
    let s = sides as usize;
    let sf = f64::from(sides);
    let mut probs: Vec<f64> = Vec::new();
    let mut weight = 1.0;
    let mut level = 0;

    loop {
        probs.resize((level + 1) * s - 1, 0.0);
        for r in 1..s {
            probs[level * s + r - 1] = weight / sf;
        }
        weight /= sf;
        level += 1;
        if weight < EXPLOSION_EPSILON || level >= MAX_EXPLOSION_LEVELS {
            break;
        }
    }
    let total: f64 = probs.iter().sum();
    for p in &mut probs {
        *p /= total;
    }
    Pmf { offset: 1, probs }
}

fn sum_of(die: &Pmf, count: u32, budget: &mut Budget) -> Result<Pmf, DiceError> {
    let mut total = Pmf::constant(0);

    for _ in 0..count {
        total = total.convolve(die, budget)?;
    }
    Ok(total)
}

fn top_sum_pmf(count: u32, sides: u32, keep: u32, budget: &mut Budget) -> Result<Pmf, DiceError> {
    let n = count as usize;
    let k = keep.min(count) as usize;

    if n == 0 || k == 0 {
        return Ok(Pmf::constant(0));
    }
    let max_sum = k * sides as usize;
    let states = (n as u64 + 1) * (n as u64 + 1) / 2 + 1;
    budget.charge(u64::from(sides) * states * (max_sum as u64 + 1))?;
    let mut binom = vec![vec![0.0_f64; n + 1]; n + 1];
    for i in 0..=n {
        binom[i][0] = 1.0;
        for j in 1..=i {
            binom[i][j] = binom[i - 1][j - 1] + binom[i - 1][j];
        }
    }
    let mut dp = vec![vec![0.0_f64; max_sum + 1]; n + 1];
    dp[0][0] = 1.0;
    for v in (1..=sides).rev() {
        let p = 1.0 / f64::from(v);
        let q = 1.0 - p;
        let mut next = vec![vec![0.0_f64; max_sum + 1]; n + 1];

        for (j, row) in dp.iter().enumerate() {
            let remaining = n - j;
            let room = k.saturating_sub(j);

            for (sum, &current) in row.iter().enumerate() {
                if current == 0.0 {
                    continue;
                }
                for c in 0..=remaining {
                    let weight =
                        binom[remaining][c] * p.powi(c as i32) * q.powi((remaining - c) as i32);

                    if weight == 0.0 {
                        continue;
                    }
                    let kept = c.min(room);

                    next[j + c][sum + v as usize * kept] += current * weight;
                }
            }
        }
        dp = next;
    }
    Ok(Pmf {
        offset: k as i64,
        probs: dp[n][k..].to_vec(),
    })
}

fn kept_sum_pmf(
    count: u32,
    sides: u32,
    keep: u32,
    highest: bool,
    budget: &mut Budget,
) -> Result<Pmf, DiceError> {
    let top = top_sum_pmf(count, sides, keep, budget)?;

    if highest {
        return Ok(top);
    }
    let k = i64::from(keep.min(count));
    Ok(top.negated().shifted(k * (i64::from(sides) + 1)))
}

fn dice_pmf(
    count: u32,
    sides: u32,
    modifier: Option<&DiceModifier>,
    budget: &mut Budget,
) -> Result<(Pmf, bool), DiceError> {
    let pmf = match modifier {
        Some(DiceModifier::KeepHighest(k)) => kept_sum_pmf(count, sides, *k, true, budget)?,
        Some(DiceModifier::KeepLowest(k)) => kept_sum_pmf(count, sides, *k, false, budget)?,
        Some(DiceModifier::DropHighest(d)) => {
            kept_sum_pmf(count, sides, count.saturating_sub(*d), false, budget)?
        }
        Some(DiceModifier::DropLowest(d)) => {
            kept_sum_pmf(count, sides, count.saturating_sub(*d), true, budget)?
        }
        Some(DiceModifier::Exploding) => {
            if sides < 2 {
                return Err(DiceError::ExplosionLimit);
            }
            sum_of(&exploding_pmf(sides), count, budget)?
        }
        Some(DiceModifier::Reroll(threshold)) => {
            sum_of(&reroll_pmf(sides, *threshold), count, budget)?
        }
        None => sum_of(&uniform_pmf(sides), count, budget)?,
    };
    let unbounded = matches!(modifier, Some(DiceModifier::Exploding)) && count > 0;

    Ok((pmf, unbounded))
}

pub fn analyze(expr: &Expr) -> Result<Distribution, DiceError> {
    let mut budget = Budget {
        remaining: MAX_ANALYSIS_COST,
    };
    let mut total = Pmf::constant(0);
    let mut unbounded_below = false;
    let mut unbounded_above = false;

    for (op, term) in &expr.terms {
        let (pmf, unbounded) = match term {
            ExprTerm::Dice {
                count,
                sides,
                modifier,
            } => dice_pmf(*count, *sides, modifier.as_ref(), &mut budget)?,
            ExprTerm::Constant(value) => (Pmf::constant(*value), false),
        };
        let pmf = match op {
            Operator::Add => {
                unbounded_above |= unbounded;
                pmf
            }
            Operator::Sub => {
                unbounded_below |= unbounded;
                pmf.negated()
            }
        };

        total = total.convolve(&pmf, &mut budget)?;
    }
    Ok(total.into_distribution(unbounded_below, unbounded_above))
}
