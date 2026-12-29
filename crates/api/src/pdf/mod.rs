/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** PDF export module entry point
 */

pub mod render;
pub mod view_model;
pub mod writer;

use thiserror::Error;

pub use render::render_character_sheet_pdf;
pub use view_model::{
    AbilityEntry, CharacterSheetView, CurrencyView, InventoryEntry, NoteEntry, SpellEntry,
    SpellSlotEntry, SpellcastingView, safe_pdf_filename,
};

#[derive(Debug, Error)]
pub enum PdfError {
    #[error("PDF document has no pages")]
    EmptyDocument,
}
