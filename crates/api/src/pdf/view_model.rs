/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** character sheet view model for PDF export
 */

use rules::{
    Ability,
    creation::Character,
    life::{CharacterState, HealthStatus, Limits},
    stats::{Currency, DerivedStats},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbilityEntry {
    pub code: String,
    pub name: String,
    pub score: u8,
    pub modifier: i32,
    pub saving_throw: i32,
    pub saving_throw_proficient: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellSlotEntry {
    pub level: u8,
    pub available: u8,
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellcastingView {
    pub ability: String,
    pub save_dc: i32,
    pub attack_bonus: i32,
    pub pact_magic: bool,
    pub slots: Vec<SpellSlotEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellEntry {
    pub name: String,
    pub level: u8,
    pub school: String,
    pub casting_time: String,
    pub range: String,
    pub duration: String,
    pub prepared: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryEntry {
    pub name: String,
    pub quantity: u32,
    pub weight_lb: f64,
    pub equipped: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrencyView {
    pub cp: u32,
    pub sp: u32,
    pub ep: u32,
    pub gp: u32,
    pub pp: u32,
}

impl From<Currency> for CurrencyView {
    fn from(value: Currency) -> Self {
        Self {
            cp: value.cp,
            sp: value.sp,
            ep: value.ep,
            gp: value.gp,
            pp: value.pp,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteEntry {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterSheetView {
    pub name: String,
    pub campaign_name: Option<String>,
    pub class_name: String,
    pub subclass_name: Option<String>,
    pub species_name: String,
    pub background_name: Option<String>,
    pub level: u8,
    pub proficiency_bonus: i32,
    pub armor_class: i32,
    pub initiative: i32,
    pub speed_ft: i32,
    pub speed_penalty_ft: i32,
    pub stealth_disadvantage: bool,
    pub hp_current: i32,
    pub hp_max: i32,
    pub hp_temp: i32,
    pub hit_die: u8,
    pub hit_dice_available: u8,
    pub health_status: String,
    pub abilities: Vec<AbilityEntry>,
    pub skills: Vec<String>,
    pub warnings: Vec<String>,
    pub feats: Vec<String>,
    pub spellcasting: Option<SpellcastingView>,
    pub spells: Vec<SpellEntry>,
    pub inventory: Vec<InventoryEntry>,
    pub carried_weight_lb: f64,
    pub carrying_capacity_lb: Option<f64>,
    pub push_drag_lift_lb: Option<f64>,
    pub over_capacity: bool,
    pub currency: CurrencyView,
    pub notes: Vec<NoteEntry>,
}

pub struct SheetDisplayLabels<'a> {
    pub campaign_name: Option<&'a str>,
    pub class_name: &'a str,
    pub subclass_name: Option<&'a str>,
    pub species_name: &'a str,
    pub background_name: Option<&'a str>,
}

impl CharacterSheetView {
    pub fn from_rules(
        character: &Character,
        derived: &DerivedStats,
        state: &CharacterState,
        limits: &Limits,
        labels: SheetDisplayLabels<'_>,
        spells: Vec<SpellEntry>,
    ) -> Self {
        let abilities = Ability::ALL
            .into_iter()
            .map(|ability| {
                let stats = derived.ability(ability);
                AbilityEntry {
                    code: ability_code(ability).to_string(),
                    name: ability.name().to_string(),
                    score: stats.score,
                    modifier: stats.modifier,
                    saving_throw: stats.saving_throw.total,
                    saving_throw_proficient: stats.saving_throw_proficient,
                }
            })
            .collect();

        let spellcasting = derived.spellcasting.as_ref().map(|sc| {
            let available = state.spell_slots_available(limits);
            let slots = sc
                .slots
                .iter()
                .enumerate()
                .map(|(idx, max)| SpellSlotEntry {
                    level: u8::try_from(idx + 1).unwrap_or(9),
                    available: available.get(idx).copied().unwrap_or(0),
                    max: *max,
                })
                .filter(|slot| slot.max > 0)
                .collect();

            SpellcastingView {
                ability: sc.ability.name().to_string(),
                save_dc: sc.save_dc,
                attack_bonus: sc.attack_bonus,
                pact_magic: limits.pact_magic,
                slots,
            }
        });

        let inventory = state
            .inventory
            .iter()
            .map(|item| InventoryEntry {
                name: item.name.clone(),
                quantity: item.quantity,
                weight_lb: item.weight_lb,
                equipped: item.equipped,
            })
            .collect();

        let notes = state
            .notes
            .iter()
            .map(|note| NoteEntry {
                title: note.title.clone(),
                body: note.body.clone(),
            })
            .collect();

        let speed_ft = (i32::from(character.speed) - derived.speed_penalty_ft).max(0);

        Self {
            name: character.name.clone(),
            campaign_name: labels.campaign_name.map(str::to_string),
            class_name: labels.class_name.to_string(),
            subclass_name: labels.subclass_name.map(str::to_string),
            species_name: labels.species_name.to_string(),
            background_name: labels.background_name.map(str::to_string),
            level: character.level,
            proficiency_bonus: derived.proficiency_bonus,
            armor_class: derived.armor_class.total,
            initiative: derived.initiative.total,
            speed_ft,
            speed_penalty_ft: derived.speed_penalty_ft,
            stealth_disadvantage: derived.stealth_disadvantage,
            hp_current: state.hit_points,
            hp_max: limits.hit_point_maximum,
            hp_temp: state.temporary_hit_points,
            hit_die: limits.hit_die,
            hit_dice_available: state.hit_dice_available(limits),
            health_status: health_status_label(state.status(limits)).to_string(),
            abilities,
            skills: character.skills.clone(),
            warnings: derived.warnings.clone(),
            feats: character.feats.clone(),
            spellcasting,
            spells,
            inventory,
            carried_weight_lb: derived.carrying.weight_lb,
            carrying_capacity_lb: Some(derived.carrying.capacity_lb),
            push_drag_lift_lb: Some(derived.carrying.push_drag_lift_lb),
            over_capacity: derived.carrying.over_capacity,
            currency: state.currency.into(),
            notes,
        }
    }
}

pub fn ability_code(ability: Ability) -> &'static str {
    match ability {
        Ability::Str => "STR",
        Ability::Dex => "DEX",
        Ability::Con => "CON",
        Ability::Int => "INT",
        Ability::Wis => "WIS",
        Ability::Cha => "CHA",
    }
}

pub fn format_modifier(value: i32) -> String {
    if value >= 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

pub fn health_status_label(status: HealthStatus) -> &'static str {
    match status {
        HealthStatus::Unharmed => "Unharmed",
        HealthStatus::Wounded => "Wounded",
        HealthStatus::Bloodied => "Bloodied",
        HealthStatus::Unconscious => "Unconscious",
        HealthStatus::Dead => "Dead",
    }
}

pub fn safe_pdf_filename(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;

    for ch in name.chars() {
        let mapped = match ch {
            'a'..='z' | '0'..='9' => Some(ch),
            'A'..='Z' => Some(ch.to_ascii_lowercase()),
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' | 'À' | 'Â' | 'Ä' | 'Á' | 'Ã' | 'Å' => {
                Some('a')
            }
            'ç' | 'Ç' => Some('c'),
            'è' | 'é' | 'ê' | 'ë' | 'È' | 'É' | 'Ê' | 'Ë' => Some('e'),
            'ì' | 'í' | 'î' | 'ï' | 'Ì' | 'Í' | 'Î' | 'Ï' => Some('i'),
            'ñ' | 'Ñ' => Some('n'),
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' | 'Ò' | 'Ó' | 'Ô' | 'Ö' | 'Õ' => Some('o'),
            'ù' | 'ú' | 'û' | 'ü' | 'Ù' | 'Ú' | 'Û' | 'Ü' => Some('u'),
            'ý' | 'ÿ' | 'Ý' | 'Ÿ' => Some('y'),
            _ => None,
        };

        if let Some(c) = mapped {
            if slug.len() >= 64 {
                break;
            }
            slug.push(c);
            prev_dash = false;
        } else if !slug.is_empty() && !prev_dash && slug.len() < 64 {
            slug.push('-');
            prev_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "character-sheet.pdf".to_string()
    } else {
        format!("{trimmed}.pdf")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_modifiers_with_explicit_sign() {
        assert_eq!(format_modifier(3), "+3");
        assert_eq!(format_modifier(0), "+0");
        assert_eq!(format_modifier(-2), "-2");
    }

    #[test]
    fn sanitizes_pdf_filenames() {
        assert_eq!(safe_pdf_filename("Lyra Étoile"), "lyra-etoile.pdf");
        assert_eq!(
            safe_pdf_filename("../evil\"\r\nname.pdf"),
            "evil-name-pdf.pdf"
        );
        assert_eq!(safe_pdf_filename("   ***   "), "character-sheet.pdf");
        assert!(safe_pdf_filename(&"a".repeat(120)).len() <= 68);
    }
}
