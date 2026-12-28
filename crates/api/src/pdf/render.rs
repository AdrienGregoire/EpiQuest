/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** character sheet A4 layout and renderer
 */

use super::{
    PdfError,
    view_model::{CharacterSheetView, format_modifier},
    writer::{A4_HEIGHT, A4_WIDTH, Color, Font, PdfDocument, estimate_text_width, wrap_text},
};

const MARGIN_X: f32 = 36.0;
const MARGIN_TOP: f32 = 34.0;
const FOOTER_Y: f32 = 24.0;
const CONTENT_BOTTOM: f32 = 44.0;
const CONTENT_WIDTH: f32 = A4_WIDTH - MARGIN_X * 2.0;

const INK: Color = Color::rgb(13, 12, 11);
const MUTED_TEXT: Color = Color::rgb(74, 63, 52);
const PRIMARY: Color = Color::rgb(74, 10, 10);
const BORDER: Color = Color::rgb(125, 106, 76);
const ACCENT: Color = Color::rgb(189, 154, 82);
const CARD_FILL: Color = Color::rgb(214, 205, 190);
const ROW_ALT: Color = Color::rgb(245, 243, 239);
const WHITE: Color = Color::rgb(255, 255, 255);
const DANGER: Color = Color::rgb(142, 22, 18);

const BRAND_NAME: &str = "IRON & SPELL";
const BRAND_FOOTER: &str = "Iron & Spell - Compatible with the 5th edition";

pub fn render_character_sheet_pdf(sheet: &CharacterSheetView) -> Result<Vec<u8>, PdfError> {
    let mut doc = PdfDocument::new(format!("{} - Character Sheet", sheet.name), "Iron & Spell");
    let page1 = doc.add_page();

    render_page_one(&mut doc, page1, sheet);
    render_overflow_pages(&mut doc, sheet);
    render_footers(&mut doc);

    doc.finish()
}

fn render_page_one(doc: &mut PdfDocument, page: usize, sheet: &CharacterSheetView) {
    let mut y = A4_HEIGHT - MARGIN_TOP;

    let header_h = 84.0;
    let header_y = y - header_h;
    doc.fill_stroke_rect(
        page,
        MARGIN_X,
        header_y,
        CONTENT_WIDTH,
        header_h,
        1.2,
        CARD_FILL,
        BORDER,
    );
    doc.fill_rect(
        page,
        MARGIN_X,
        header_y + header_h - 4.0,
        CONTENT_WIDTH,
        4.0,
        PRIMARY,
    );

    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 12.0,
        header_y + header_h - 17.0,
        PRIMARY,
        BRAND_NAME,
    );

    if let Some(campaign) = &sheet.campaign_name {
        doc.draw_text_right(
            page,
            Font::Italic,
            8.0,
            MARGIN_X + CONTENT_WIDTH - 12.0,
            header_y + header_h - 17.0,
            MUTED_TEXT,
            campaign,
        );
    }

    let name_size = fitted_font_size(
        &sheet.name,
        Font::Display,
        21.0,
        12.0,
        CONTENT_WIDTH - 120.0,
    );
    doc.draw_text(
        page,
        Font::Display,
        name_size,
        MARGIN_X + 12.0,
        header_y + 38.0,
        INK,
        &sheet.name,
    );

    let subtitle = build_subtitle(sheet);
    let sub_lines = wrap_text(&subtitle, Font::Regular, 9.0, CONTENT_WIDTH - 120.0);
    for (i, line) in sub_lines.iter().take(2).enumerate() {
        doc.draw_text(
            page,
            Font::Regular,
            9.0,
            MARGIN_X + 12.0,
            header_y + 21.0 - (i as f32) * 11.0,
            MUTED_TEXT,
            line,
        );
    }

    let badge_w = 88.0;
    let badge_h = 46.0;
    let badge_x = MARGIN_X + CONTENT_WIDTH - badge_w - 12.0;
    let badge_y = header_y + 14.0;
    doc.fill_stroke_rect(page, badge_x, badge_y, badge_w, badge_h, 0.9, WHITE, BORDER);
    doc.draw_text_center(
        page,
        Font::Bold,
        7.0,
        badge_x + badge_w / 2.0,
        badge_y + 34.0,
        MUTED_TEXT,
        "LEVEL / PROF.",
    );
    let lvl_text = format!(
        "Lv {}  |  {}",
        sheet.level,
        format_modifier(sheet.proficiency_bonus)
    );
    doc.draw_text_center(
        page,
        Font::Bold,
        12.0,
        badge_x + badge_w / 2.0,
        badge_y + 13.0,
        PRIMARY,
        &lvl_text,
    );

    y = header_y - 12.0;

    let vitals_h = 56.0;
    let vitals_y = y - vitals_h;
    let hp_display = if sheet.hp_temp > 0 {
        format!(
            "{} / {} (+{})",
            sheet.hp_current, sheet.hp_max, sheet.hp_temp
        )
    } else {
        format!("{} / {}", sheet.hp_current, sheet.hp_max)
    };
    let hit_dice_display = format!(
        "{}/{} d{}",
        sheet.hit_dice_available, sheet.level, sheet.hit_die
    );
    let speed_display = if sheet.speed_penalty_ft > 0 {
        format!("{} ft (-{})", sheet.speed_ft, sheet.speed_penalty_ft)
    } else {
        format!("{} ft", sheet.speed_ft)
    };

    let boxes = [
        ("ARMOR CLASS", sheet.armor_class.to_string(), 76.0),
        ("INITIATIVE", format_modifier(sheet.initiative), 72.0),
        ("SPEED", speed_display, 84.0),
        ("HIT POINTS", hp_display, 126.0),
        ("HIT DICE", hit_dice_display, 82.0),
        (
            "STATUS",
            sheet.health_status.clone(),
            CONTENT_WIDTH - 440.0 - 25.0,
        ),
    ];

    let gap = 5.0;
    let mut bx = MARGIN_X;
    for (label, value, bw) in boxes {
        doc.fill_stroke_rect(page, bx, vitals_y, bw, vitals_h, 0.8, WHITE, BORDER);
        doc.fill_rect(page, bx, vitals_y + vitals_h - 15.0, bw, 15.0, CARD_FILL);
        doc.draw_text_center(
            page,
            Font::Bold,
            6.5,
            bx + bw / 2.0,
            vitals_y + vitals_h - 10.5,
            MUTED_TEXT,
            label,
        );
        let value_size = fitted_font_size(&value, Font::Bold, 14.0, 9.5, bw - 8.0);
        doc.draw_text_center(
            page,
            Font::Bold,
            value_size,
            bx + bw / 2.0,
            vitals_y + 15.0,
            INK,
            &value,
        );
        bx += bw + gap;
    }

    y = vitals_y - 16.0;

    let col_gap = 16.0;
    let left_w = 212.0;
    let right_x = MARGIN_X + left_w + col_gap;
    let right_w = CONTENT_WIDTH - left_w - col_gap;

    let left_y = draw_section_title(doc, page, MARGIN_X, y, left_w, "ABILITY SCORES");
    let card_gap = 8.0;
    let card_w = (left_w - card_gap * 2.0) / 3.0;
    let card_h = 66.0;

    let mut grid_y = left_y;
    for (idx, ability) in sheet.abilities.iter().enumerate() {
        let col = idx % 3;
        let row = idx / 3;
        let cx = MARGIN_X + (col as f32) * (card_w + card_gap);
        let cy = left_y - (row as f32) * (card_h + card_gap) - card_h;

        doc.fill_stroke_rect(page, cx, cy, card_w, card_h, 0.8, WHITE, BORDER);
        doc.fill_rect(page, cx, cy + card_h - 16.0, card_w, 16.0, CARD_FILL);
        doc.draw_text_center(
            page,
            Font::Bold,
            7.5,
            cx + card_w / 2.0,
            cy + card_h - 11.0,
            PRIMARY,
            &ability.code,
        );
        doc.draw_text_center(
            page,
            Font::Bold,
            18.0,
            cx + card_w / 2.0,
            cy + 25.0,
            INK,
            &format_modifier(ability.modifier),
        );
        doc.draw_line(
            page,
            cx + 12.0,
            cy + 18.0,
            cx + card_w - 12.0,
            cy + 18.0,
            0.5,
            BORDER,
        );
        doc.draw_text_center(
            page,
            Font::Regular,
            9.0,
            cx + card_w / 2.0,
            cy + 6.0,
            MUTED_TEXT,
            &format!("Score {}", ability.score),
        );
        grid_y = cy;
    }

    let mut ly = grid_y - 18.0;
    ly = draw_section_title(doc, page, MARGIN_X, ly, left_w, "SAVING THROWS");
    for ability in &sheet.abilities {
        let row_y = ly - 15.0;
        let fill = if ability.saving_throw_proficient {
            Some(PRIMARY)
        } else {
            None
        };
        doc.draw_circle(page, MARGIN_X + 7.0, row_y + 4.0, 3.6, fill, BORDER, 0.8);
        doc.draw_text(
            page,
            Font::Bold,
            9.5,
            MARGIN_X + 18.0,
            row_y + 1.0,
            INK,
            &format_modifier(ability.saving_throw),
        );
        let label = if ability.saving_throw_proficient {
            format!("{} (prof.)", ability.name)
        } else {
            ability.name.clone()
        };
        doc.draw_text(
            page,
            Font::Regular,
            9.0,
            MARGIN_X + 44.0,
            row_y + 1.0,
            INK,
            &label,
        );
        ly -= 17.0;
    }

    ly -= 14.0;
    ly = draw_section_title(doc, page, MARGIN_X, ly, left_w, "CURRENCY");
    let coin_w = (left_w - 16.0) / 5.0;
    let coin_h = 38.0;
    let coin_y = ly - coin_h;
    let coins = [
        ("CP", sheet.currency.cp),
        ("SP", sheet.currency.sp),
        ("EP", sheet.currency.ep),
        ("GP", sheet.currency.gp),
        ("PP", sheet.currency.pp),
    ];
    for (idx, (label, amount)) in coins.into_iter().enumerate() {
        let cx = MARGIN_X + (idx as f32) * (coin_w + 4.0);
        doc.fill_stroke_rect(page, cx, coin_y, coin_w, coin_h, 0.7, ROW_ALT, BORDER);
        doc.draw_text_center(
            page,
            Font::Bold,
            6.5,
            cx + coin_w / 2.0,
            coin_y + 27.0,
            MUTED_TEXT,
            label,
        );
        let amt = amount.to_string();
        let sz = fitted_font_size(&amt, Font::Bold, 10.0, 7.0, coin_w - 4.0);
        doc.draw_text_center(
            page,
            Font::Bold,
            sz,
            cx + coin_w / 2.0,
            coin_y + 10.0,
            INK,
            &amt,
        );
    }

    let mut ry = draw_section_title(doc, page, right_x, y, right_w, "PROFICIENT SKILLS");
    if sheet.skills.is_empty() {
        doc.draw_text(
            page,
            Font::Italic,
            9.0,
            right_x,
            ry - 12.0,
            MUTED_TEXT,
            "No proficient skills recorded.",
        );
        ry -= 22.0;
    } else {
        let skills_joined = sheet.skills.join("  |  ");
        let lines = wrap_text(&skills_joined, Font::Regular, 9.0, right_w);
        for line in lines.iter().take(6) {
            doc.draw_text(page, Font::Regular, 9.0, right_x, ry - 12.0, INK, line);
            ry -= 13.0;
        }
        ry -= 6.0;
    }

    if let Some(sc) = &sheet.spellcasting {
        ry -= 8.0;
        let title = if sc.pact_magic {
            "SPELLCASTING (PACT MAGIC)"
        } else {
            "SPELLCASTING"
        };
        ry = draw_section_title(doc, page, right_x, ry, right_w, title);
        let box_h = 44.0;
        let box_y = ry - box_h;
        doc.fill_stroke_rect(page, right_x, box_y, right_w, box_h, 0.8, ROW_ALT, BORDER);

        let third = right_w / 3.0;
        let sc_items = [
            ("ABILITY", sc.ability.clone()),
            ("SAVE DC", sc.save_dc.to_string()),
            ("ATTACK BONUS", format_modifier(sc.attack_bonus)),
        ];
        for (i, (label, val)) in sc_items.into_iter().enumerate() {
            let cx = right_x + third * (i as f32 + 0.5);
            doc.draw_text_center(page, Font::Bold, 6.5, cx, box_y + 30.0, MUTED_TEXT, label);
            let sz = fitted_font_size(&val, Font::Bold, 12.5, 9.0, third - 10.0);
            doc.draw_text_center(page, Font::Bold, sz, cx, box_y + 11.0, PRIMARY, &val);
        }
        ry = box_y - 10.0;

        if !sc.slots.is_empty() {
            let slot_summary = sc
                .slots
                .iter()
                .map(|s| format!("L{}: {}/{}", s.level, s.available, s.max))
                .collect::<Vec<_>>()
                .join("   ");
            for line in wrap_text(&slot_summary, Font::Regular, 8.5, right_w)
                .iter()
                .take(2)
            {
                doc.draw_text(page, Font::Regular, 8.5, right_x, ry - 4.0, INK, line);
                ry -= 11.5;
            }
            ry -= 4.0;
        }
    }

    ry -= 10.0;
    ry = draw_section_title(doc, page, right_x, ry, right_w, "FEATS & TRAITS");
    if sheet.feats.is_empty() {
        doc.draw_text(
            page,
            Font::Italic,
            9.0,
            right_x,
            ry - 12.0,
            MUTED_TEXT,
            "No feats recorded.",
        );
        ry -= 22.0;
    } else {
        for feat in sheet.feats.iter().take(6) {
            for line in wrap_text(&format!("- {feat}"), Font::Regular, 9.0, right_w) {
                if ry < CONTENT_BOTTOM + 70.0 {
                    break;
                }
                doc.draw_text(page, Font::Regular, 9.0, right_x, ry - 12.0, INK, &line);
                ry -= 12.5;
            }
        }
        ry -= 6.0;
    }

    ry -= 10.0;
    ry = draw_section_title(doc, page, right_x, ry, right_w, "CARRYING & RULES NOTES");
    let capacity_line = match sheet.carrying_capacity_lb {
        Some(cap) => format!(
            "Carried weight: {:.1} lb / {:.1} lb capacity",
            sheet.carried_weight_lb, cap
        ),
        None => format!("Carried weight: {:.1} lb", sheet.carried_weight_lb),
    };
    doc.draw_text(
        page,
        Font::Regular,
        9.0,
        right_x,
        ry - 12.0,
        INK,
        &capacity_line,
    );
    ry -= 14.0;

    let mut notices = sheet.warnings.clone();
    if sheet.stealth_disadvantage {
        notices.push("Worn armor imposes Disadvantage on Dexterity (Stealth) checks.".to_string());
    }
    if sheet.speed_penalty_ft > 0 {
        notices.push(format!(
            "Speed reduced by {} ft due to heavy armor Strength requirement.",
            sheet.speed_penalty_ft
        ));
    }
    if sheet.over_capacity {
        notices.push("Over carrying capacity.".to_string());
    }

    if notices.is_empty() {
        doc.draw_text(
            page,
            Font::Italic,
            8.5,
            right_x,
            ry - 12.0,
            MUTED_TEXT,
            "No active equipment penalties or warnings.",
        );
    } else {
        for notice in notices.iter().take(6) {
            for line in wrap_text(&format!("! {notice}"), Font::Regular, 8.5, right_w) {
                if ry < CONTENT_BOTTOM + 20.0 {
                    break;
                }
                doc.draw_text(page, Font::Regular, 8.5, right_x, ry - 12.0, DANGER, &line);
                ry -= 11.5;
            }
        }
    }

    let bottom_box_y = CONTENT_BOTTOM + 6.0;
    let bottom_box_h = 28.0;
    doc.fill_stroke_rect(
        page,
        MARGIN_X,
        bottom_box_y,
        CONTENT_WIDTH,
        bottom_box_h,
        0.6,
        ROW_ALT,
        BORDER,
    );
    let summary = format!(
        "Inventory: {} item(s)   |   Spells: {} known/prepared   |   Notes: {} entry(ies)",
        sheet.inventory.len(),
        sheet.spells.len(),
        sheet.notes.len()
    );
    doc.draw_text_center(
        page,
        Font::Regular,
        8.5,
        MARGIN_X + CONTENT_WIDTH / 2.0,
        bottom_box_y + 10.5,
        MUTED_TEXT,
        &summary,
    );
}

fn render_overflow_pages(doc: &mut PdfDocument, sheet: &CharacterSheetView) {
    let has_details = !sheet.inventory.is_empty()
        || !sheet.spells.is_empty()
        || !sheet.notes.is_empty()
        || sheet.spellcasting.is_some();
    if !has_details {
        return;
    }

    let mut page = doc.add_page();
    let mut y = draw_continuation_header(doc, page, sheet);

    y = ensure_space(doc, &mut page, y, 70.0, sheet);
    y = draw_section_title(
        doc,
        page,
        MARGIN_X,
        y,
        CONTENT_WIDTH,
        "EQUIPMENT & INVENTORY",
    );

    if sheet.inventory.is_empty() {
        doc.draw_text(
            page,
            Font::Italic,
            9.0,
            MARGIN_X,
            y - 12.0,
            MUTED_TEXT,
            "No items recorded in inventory.",
        );
        y -= 28.0;
    } else {
        y = draw_inventory_header(doc, page, y);
        for (idx, item) in sheet.inventory.iter().enumerate() {
            let name_lines = wrap_text(&item.name, Font::Regular, 8.8, 300.0);
            let row_h = (name_lines.len() as f32) * 11.5 + 7.0;
            if y - row_h < CONTENT_BOTTOM {
                page = doc.add_page();
                y = draw_continuation_header(doc, page, sheet);
                y = draw_section_title(
                    doc,
                    page,
                    MARGIN_X,
                    y,
                    CONTENT_WIDTH,
                    "EQUIPMENT & INVENTORY (CONT.)",
                );
                y = draw_inventory_header(doc, page, y);
            }
            let row_y = y - row_h;
            if idx % 2 == 1 {
                doc.fill_rect(page, MARGIN_X, row_y, CONTENT_WIDTH, row_h, ROW_ALT);
            }
            for (li, line) in name_lines.iter().enumerate() {
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.8,
                    MARGIN_X + 6.0,
                    y - 12.5 - (li as f32) * 11.5,
                    INK,
                    line,
                );
            }
            doc.draw_text_center(
                page,
                Font::Regular,
                8.8,
                MARGIN_X + 345.0,
                row_y + row_h / 2.0 - 3.0,
                INK,
                &item.quantity.to_string(),
            );
            doc.draw_text_right(
                page,
                Font::Regular,
                8.8,
                MARGIN_X + 432.0,
                row_y + row_h / 2.0 - 3.0,
                INK,
                &format!("{:.1} lb", item.weight_lb * f64::from(item.quantity)),
            );
            doc.draw_text_right(
                page,
                Font::Bold,
                7.8,
                MARGIN_X + CONTENT_WIDTH - 6.0,
                row_y + row_h / 2.0 - 3.0,
                if item.equipped { PRIMARY } else { MUTED_TEXT },
                if item.equipped { "EQUIPPED" } else { "CARRIED" },
            );
            doc.draw_line(
                page,
                MARGIN_X,
                row_y,
                MARGIN_X + CONTENT_WIDTH,
                row_y,
                0.35,
                BORDER,
            );
            y = row_y;
        }
        y -= 18.0;
    }

    if sheet.spellcasting.is_some() || !sheet.spells.is_empty() {
        y = ensure_space(doc, &mut page, y, 76.0, sheet);
        y = draw_section_title(doc, page, MARGIN_X, y, CONTENT_WIDTH, "SPELLS & CANTRIPS");

        if sheet.spells.is_empty() {
            doc.draw_text(
                page,
                Font::Italic,
                9.0,
                MARGIN_X,
                y - 12.0,
                MUTED_TEXT,
                "No spells recorded.",
            );
            y -= 28.0;
        } else {
            y = draw_spell_header(doc, page, y);
            for (idx, spell) in sheet.spells.iter().enumerate() {
                let row_h = 18.0;
                if y - row_h < CONTENT_BOTTOM {
                    page = doc.add_page();
                    y = draw_continuation_header(doc, page, sheet);
                    y = draw_section_title(
                        doc,
                        page,
                        MARGIN_X,
                        y,
                        CONTENT_WIDTH,
                        "SPELLS & CANTRIPS (CONT.)",
                    );
                    y = draw_spell_header(doc, page, y);
                }
                let row_y = y - row_h;
                if idx % 2 == 1 {
                    doc.fill_rect(page, MARGIN_X, row_y, CONTENT_WIDTH, row_h, ROW_ALT);
                }
                let level_label = if spell.level == 0 {
                    "Cantrip".to_string()
                } else {
                    format!("Lv {}", spell.level)
                };
                doc.draw_text(
                    page,
                    Font::Bold,
                    8.0,
                    MARGIN_X + 6.0,
                    row_y + 5.5,
                    PRIMARY,
                    &level_label,
                );
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.6,
                    MARGIN_X + 48.0,
                    row_y + 5.5,
                    INK,
                    &truncate(&spell.name, Font::Regular, 8.6, 138.0),
                );
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.0,
                    MARGIN_X + 190.0,
                    row_y + 5.5,
                    MUTED_TEXT,
                    &truncate(&spell.school, Font::Regular, 8.0, 72.0),
                );
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.0,
                    MARGIN_X + 266.0,
                    row_y + 5.5,
                    INK,
                    &truncate(&spell.casting_time, Font::Regular, 8.0, 74.0),
                );
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.0,
                    MARGIN_X + 344.0,
                    row_y + 5.5,
                    INK,
                    &truncate(&spell.range, Font::Regular, 8.0, 58.0),
                );
                doc.draw_text(
                    page,
                    Font::Regular,
                    8.0,
                    MARGIN_X + 406.0,
                    row_y + 5.5,
                    INK,
                    &truncate(&spell.duration, Font::Regular, 8.0, 66.0),
                );
                doc.draw_text_right(
                    page,
                    Font::Bold,
                    7.5,
                    MARGIN_X + CONTENT_WIDTH - 6.0,
                    row_y + 5.5,
                    if spell.prepared { PRIMARY } else { MUTED_TEXT },
                    if spell.level == 0 {
                        "AT WILL"
                    } else if spell.prepared {
                        "PREP."
                    } else {
                        "KNOWN"
                    },
                );
                doc.draw_line(
                    page,
                    MARGIN_X,
                    row_y,
                    MARGIN_X + CONTENT_WIDTH,
                    row_y,
                    0.35,
                    BORDER,
                );
                y = row_y;
            }
            y -= 18.0;
        }
    }

    if !sheet.notes.is_empty() {
        y = ensure_space(doc, &mut page, y, 60.0, sheet);
        y = draw_section_title(doc, page, MARGIN_X, y, CONTENT_WIDTH, "NOTES");

        for note in &sheet.notes {
            y = ensure_space(doc, &mut page, y, 36.0, sheet);
            doc.draw_text(
                page,
                Font::Bold,
                9.5,
                MARGIN_X,
                y - 12.0,
                PRIMARY,
                &note.title,
            );
            y -= 16.0;

            for line in wrap_text(&note.body, Font::Regular, 8.8, CONTENT_WIDTH) {
                if y - 12.0 < CONTENT_BOTTOM {
                    page = doc.add_page();
                    y = draw_continuation_header(doc, page, sheet);
                    y = draw_section_title(doc, page, MARGIN_X, y, CONTENT_WIDTH, "NOTES (CONT.)");
                }
                if !line.is_empty() {
                    doc.draw_text(page, Font::Regular, 8.8, MARGIN_X, y - 9.0, INK, &line);
                }
                y -= 12.0;
            }
            y -= 8.0;
        }
    }
}

fn draw_continuation_header(doc: &mut PdfDocument, page: usize, sheet: &CharacterSheetView) -> f32 {
    let top = A4_HEIGHT - MARGIN_TOP;
    doc.draw_text(
        page,
        Font::Bold,
        8.0,
        MARGIN_X,
        top - 10.0,
        PRIMARY,
        BRAND_NAME,
    );
    doc.draw_text_right(
        page,
        Font::Display,
        12.0,
        MARGIN_X + CONTENT_WIDTH,
        top - 11.0,
        INK,
        &truncate(&sheet.name, Font::Display, 12.0, 320.0),
    );
    doc.draw_line(
        page,
        MARGIN_X,
        top - 18.0,
        MARGIN_X + CONTENT_WIDTH,
        top - 18.0,
        1.0,
        BORDER,
    );
    top - 32.0
}

fn draw_inventory_header(doc: &mut PdfDocument, page: usize, y: f32) -> f32 {
    let h = 18.0;
    let row_y = y - h;
    doc.fill_rect(page, MARGIN_X, row_y, CONTENT_WIDTH, h, CARD_FILL);
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 6.0,
        row_y + 5.5,
        MUTED_TEXT,
        "ITEM",
    );
    doc.draw_text_center(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 345.0,
        row_y + 5.5,
        MUTED_TEXT,
        "QTY",
    );
    doc.draw_text_right(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 432.0,
        row_y + 5.5,
        MUTED_TEXT,
        "WEIGHT",
    );
    doc.draw_text_right(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + CONTENT_WIDTH - 6.0,
        row_y + 5.5,
        MUTED_TEXT,
        "STATUS",
    );
    doc.draw_line(
        page,
        MARGIN_X,
        row_y,
        MARGIN_X + CONTENT_WIDTH,
        row_y,
        0.6,
        BORDER,
    );
    row_y
}

fn draw_spell_header(doc: &mut PdfDocument, page: usize, y: f32) -> f32 {
    let h = 18.0;
    let row_y = y - h;
    doc.fill_rect(page, MARGIN_X, row_y, CONTENT_WIDTH, h, CARD_FILL);
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 6.0,
        row_y + 5.5,
        MUTED_TEXT,
        "LEVEL",
    );
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 48.0,
        row_y + 5.5,
        MUTED_TEXT,
        "NAME",
    );
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 190.0,
        row_y + 5.5,
        MUTED_TEXT,
        "SCHOOL",
    );
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 266.0,
        row_y + 5.5,
        MUTED_TEXT,
        "CASTING",
    );
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 344.0,
        row_y + 5.5,
        MUTED_TEXT,
        "RANGE",
    );
    doc.draw_text(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + 406.0,
        row_y + 5.5,
        MUTED_TEXT,
        "DURATION",
    );
    doc.draw_text_right(
        page,
        Font::Bold,
        7.5,
        MARGIN_X + CONTENT_WIDTH - 6.0,
        row_y + 5.5,
        MUTED_TEXT,
        "STATE",
    );
    doc.draw_line(
        page,
        MARGIN_X,
        row_y,
        MARGIN_X + CONTENT_WIDTH,
        row_y,
        0.6,
        BORDER,
    );
    row_y
}

fn draw_section_title(
    doc: &mut PdfDocument,
    page: usize,
    x: f32,
    y: f32,
    width: f32,
    title: &str,
) -> f32 {
    doc.draw_text(page, Font::Display, 9.5, x, y - 10.0, PRIMARY, title);
    doc.draw_line(page, x, y - 14.0, x + width, y - 14.0, 0.9, ACCENT);
    y - 20.0
}

fn ensure_space(
    doc: &mut PdfDocument,
    page: &mut usize,
    y: f32,
    needed: f32,
    sheet: &CharacterSheetView,
) -> f32 {
    if y - needed < CONTENT_BOTTOM {
        *page = doc.add_page();
        draw_continuation_header(doc, *page, sheet)
    } else {
        y
    }
}

fn render_footers(doc: &mut PdfDocument) {
    let total = doc.page_count();
    for page in 0..total {
        doc.draw_line(
            page,
            MARGIN_X,
            FOOTER_Y + 11.0,
            MARGIN_X + CONTENT_WIDTH,
            FOOTER_Y + 11.0,
            0.5,
            BORDER,
        );
        doc.draw_text(
            page,
            Font::Italic,
            7.5,
            MARGIN_X,
            FOOTER_Y,
            MUTED_TEXT,
            BRAND_FOOTER,
        );
        let label = format!("Page {} / {total}", page + 1);
        doc.draw_text_right(
            page,
            Font::Regular,
            7.5,
            MARGIN_X + CONTENT_WIDTH,
            FOOTER_Y,
            MUTED_TEXT,
            &label,
        );
    }
}

fn build_subtitle(sheet: &CharacterSheetView) -> String {
    let class_part = match &sheet.subclass_name {
        Some(sub) if !sub.is_empty() => format!("{} ({sub})", sheet.class_name),
        _ => sheet.class_name.clone(),
    };
    let mut parts = vec![sheet.species_name.clone(), class_part];
    if let Some(bg) = &sheet.background_name
        && !bg.is_empty()
    {
        parts.push(bg.clone());
    }
    parts.join("  |  ")
}

fn fitted_font_size(text: &str, font: Font, max_size: f32, min_size: f32, max_width: f32) -> f32 {
    let mut size = max_size;
    while size > min_size && estimate_text_width(text, font, size) > max_width {
        size -= 0.5;
    }
    size
}

fn truncate(text: &str, font: Font, size: f32, max_width: f32) -> String {
    if estimate_text_width(text, font, size) <= max_width {
        return text.to_string();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let candidate = format!("{out}{ch}...");
        if estimate_text_width(&candidate, font, size) > max_width {
            break;
        }
        out.push(ch);
    }
    format!("{out}...")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::view_model::{
        AbilityEntry, CurrencyView, InventoryEntry, NoteEntry, SpellEntry, SpellSlotEntry,
        SpellcastingView,
    };

    fn sample_sheet() -> CharacterSheetView {
        CharacterSheetView {
            name: "Lyra Étoile-d'Argent".to_string(),
            campaign_name: Some("Shadows of the Reach".to_string()),
            class_name: "Wizard".to_string(),
            subclass_name: Some("Evoker".to_string()),
            species_name: "High Elf".to_string(),
            background_name: Some("Sage".to_string()),
            level: 5,
            proficiency_bonus: 3,
            armor_class: 14,
            initiative: 2,
            speed_ft: 30,
            speed_penalty_ft: 0,
            stealth_disadvantage: false,
            hp_current: 28,
            hp_max: 32,
            hp_temp: 5,
            hit_die: 6,
            hit_dice_available: 4,
            health_status: "Wounded".to_string(),
            abilities: vec![
                AbilityEntry {
                    code: "STR".into(),
                    name: "Strength".into(),
                    score: 8,
                    modifier: -1,
                    saving_throw: -1,
                    saving_throw_proficient: false,
                },
                AbilityEntry {
                    code: "DEX".into(),
                    name: "Dexterity".into(),
                    score: 14,
                    modifier: 2,
                    saving_throw: 2,
                    saving_throw_proficient: false,
                },
                AbilityEntry {
                    code: "CON".into(),
                    name: "Constitution".into(),
                    score: 14,
                    modifier: 2,
                    saving_throw: 2,
                    saving_throw_proficient: false,
                },
                AbilityEntry {
                    code: "INT".into(),
                    name: "Intelligence".into(),
                    score: 18,
                    modifier: 4,
                    saving_throw: 7,
                    saving_throw_proficient: true,
                },
                AbilityEntry {
                    code: "WIS".into(),
                    name: "Wisdom".into(),
                    score: 12,
                    modifier: 1,
                    saving_throw: 4,
                    saving_throw_proficient: true,
                },
                AbilityEntry {
                    code: "CHA".into(),
                    name: "Charisma".into(),
                    score: 10,
                    modifier: 0,
                    saving_throw: 0,
                    saving_throw_proficient: false,
                },
            ],
            skills: vec![
                "Arcana".into(),
                "History".into(),
                "Investigation".into(),
                "Perception".into(),
            ],
            warnings: vec![],
            feats: vec!["Magic Initiate".into()],
            spellcasting: Some(SpellcastingView {
                ability: "Intelligence".into(),
                save_dc: 15,
                attack_bonus: 7,
                pact_magic: false,
                slots: vec![
                    SpellSlotEntry {
                        level: 1,
                        available: 3,
                        max: 4,
                    },
                    SpellSlotEntry {
                        level: 2,
                        available: 2,
                        max: 3,
                    },
                    SpellSlotEntry {
                        level: 3,
                        available: 1,
                        max: 2,
                    },
                ],
            }),
            spells: (0..28)
                .map(|i| SpellEntry {
                    name: format!("Arcane Formula {i}"),
                    level: if i < 3 { 0 } else { (i % 3 + 1) as u8 },
                    school: "Evocation".into(),
                    casting_time: "1 action".into(),
                    range: "60 ft".into(),
                    duration: "Instant".into(),
                    prepared: i % 2 == 0,
                })
                .collect(),
            inventory: (0..25)
                .map(|i| InventoryEntry {
                    name: format!("Adventuring Gear Item {i} with a descriptive label"),
                    quantity: 1 + (i % 3),
                    weight_lb: 1.5,
                    equipped: i < 2,
                })
                .collect(),
            carried_weight_lb: 55.5,
            carrying_capacity_lb: Some(120.0),
            push_drag_lift_lb: Some(240.0),
            over_capacity: false,
            currency: CurrencyView {
                cp: 12,
                sp: 34,
                ep: 0,
                gp: 150,
                pp: 2,
            },
            notes: vec![NoteEntry {
                title: "Research Notes".into(),
                body: "Lorem ipsum dolor sit amet. ".repeat(40),
            }],
        }
    }

    #[test]
    fn renders_minimal_character_as_single_page_pdf() {
        let sheet = CharacterSheetView {
            name: "Torin".into(),
            campaign_name: None,
            class_name: "Fighter".into(),
            subclass_name: None,
            species_name: "Human".into(),
            background_name: None,
            level: 1,
            proficiency_bonus: 2,
            armor_class: 16,
            initiative: 1,
            speed_ft: 30,
            speed_penalty_ft: 0,
            stealth_disadvantage: false,
            hp_current: 12,
            hp_max: 12,
            hp_temp: 0,
            hit_die: 10,
            hit_dice_available: 1,
            health_status: "Unharmed".into(),
            abilities: vec![],
            skills: vec![],
            warnings: vec![],
            feats: vec![],
            spellcasting: None,
            spells: vec![],
            inventory: vec![],
            carried_weight_lb: 0.0,
            carrying_capacity_lb: None,
            push_drag_lift_lb: None,
            over_capacity: false,
            currency: CurrencyView::default(),
            notes: vec![],
        };

        let bytes = render_character_sheet_pdf(&sheet).unwrap();
        let text = String::from_utf8_lossy(&bytes);

        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(text.contains("/Count 1"));
        assert!(text.contains("Iron & Spell"));
        assert!(!text.to_lowercase().contains("epiquest"));
        assert!(!text.to_lowercase().contains("dungeons & dragons"));
        assert!(!text.to_lowercase().contains("epitech"));
    }

    #[test]
    fn renders_rich_character_across_multiple_pages() {
        let sheet = sample_sheet();
        let bytes = render_character_sheet_pdf(&sheet).unwrap();
        let text = String::from_utf8_lossy(&bytes);

        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(text.ends_with("%%EOF\n"));
        assert!(text.contains("Page 1 / "));
        assert!(!text.contains("/Count 1 "));
        assert!(!text.to_lowercase().contains("epiquest"));
    }
}
