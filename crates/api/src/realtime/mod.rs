/*
 ** EPITECH PROJECT, 2026
 ** mod.rs
 ** File description:
 ** real-time layer: one room per campaign
 */

pub mod hub;
pub mod message;

pub use hub::{Hub, HubError, Subscription};
pub use message::{Audience, PresenceUser, ServerEvent};
