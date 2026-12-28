/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** mod.rs
 */

pub mod apply;
pub mod command;
pub mod currency;
pub mod error;
pub mod state;

pub use apply::{MAX_NOTE_TITLE, apply};
pub use command::{LifeCommand, LifeOutcome};
pub use error::LifeError;
pub use state::{CharacterState, HealthStatus, InventoryItem, Limits, Note};
