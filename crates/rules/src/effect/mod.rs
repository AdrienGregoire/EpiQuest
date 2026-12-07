/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

pub mod action;
pub mod duration;
pub mod formula;
pub mod kinds;
pub mod targeting;
pub mod validate;

pub use action::{
    Action, Activation, AttackKind, Cost, EFFECT_FORMAT_VERSION, Resolution, Source, SourceKind,
};
pub use duration::{Duration, Rest, TurnTiming};
pub use formula::{Formula, FormulaInfo, VARIABLES};
pub use kinds::{
    CONDITIONS, DamageType, Effect, MAX_EXHAUSTION_LEVEL, ModifierTarget, ModifierValue, Trigger,
};
pub use targeting::{AreaOrigin, AreaShape, Range, TargetFilter, Targeting};
pub use validate::{EffectError, ValidationError, validate_manual_effect};
