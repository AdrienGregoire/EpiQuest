/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** lib.rs
 */

pub mod ability;
pub mod effect;
pub mod stats;

pub use ability::Ability;
pub use effect::{
    Action, EFFECT_FORMAT_VERSION, Effect, EffectError, ValidationError, validate_manual_effect,
};
pub use stats::{CharacterInput, DerivedStats, compute};
