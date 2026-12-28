/*
 ** EPITECH PROJECT, 2026
 ** EpiQuest
 ** File description:
 ** minimal dependency-free PDF 1.4 writer (A4, WinAnsiEncoding)
 */

use std::fmt::Write as _;

use super::PdfError;

pub const A4_WIDTH: f32 = 595.28;
pub const A4_HEIGHT: f32 = 841.89;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Font {
    Regular,
    Bold,
    Display,
    Italic,
}

impl Font {
    fn resource_name(self) -> &'static str {
        match self {
            Font::Regular => "/F1",
            Font::Bold => "/F2",
            Font::Display => "/F3",
            Font::Italic => "/F4",
        }
    }

    fn base_font(self) -> &'static str {
        match self {
            Font::Regular => "/Helvetica",
            Font::Bold => "/Helvetica-Bold",
            Font::Display => "/Times-Bold",
            Font::Italic => "/Helvetica-Oblique",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }
}

pub struct PdfDocument {
    title: String,
    creator: String,
    pages: Vec<String>,
}

impl PdfDocument {
    pub fn new(title: impl Into<String>, creator: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            creator: creator.into(),
            pages: Vec::new(),
        }
    }

    pub fn add_page(&mut self) -> usize {
        self.pages.push(String::with_capacity(4096));
        self.pages.len() - 1
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    pub fn page_mut(&mut self, index: usize) -> &mut String {
        &mut self.pages[index]
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_line(
        &mut self,
        page: usize,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        width: f32,
        color: Color,
    ) {
        let s = self.page_mut(page);
        let _ = writeln!(
            s,
            "q {w:.2} w {r:.3} {g:.3} {b:.3} RG {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S Q",
            w = width,
            r = color.r,
            g = color.g,
            b = color.b,
        );
    }

    pub fn fill_rect(&mut self, page: usize, x: f32, y: f32, w: f32, h: f32, fill: Color) {
        let s = self.page_mut(page);
        let _ = writeln!(
            s,
            "q {r:.3} {g:.3} {b:.3} rg {x:.2} {y:.2} {w:.2} {h:.2} re f Q",
            r = fill.r,
            g = fill.g,
            b = fill.b,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_rect(
        &mut self,
        page: usize,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        line_width: f32,
        stroke: Color,
    ) {
        let s = self.page_mut(page);
        let _ = writeln!(
            s,
            "q {lw:.2} w {r:.3} {g:.3} {b:.3} RG {x:.2} {y:.2} {w:.2} {h:.2} re S Q",
            lw = line_width,
            r = stroke.r,
            g = stroke.g,
            b = stroke.b,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fill_stroke_rect(
        &mut self,
        page: usize,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        line_width: f32,
        fill: Color,
        stroke: Color,
    ) {
        let s = self.page_mut(page);
        let _ = writeln!(
            s,
            "q {lw:.2} w {fr:.3} {fg:.3} {fb:.3} rg {sr:.3} {sg:.3} {sb:.3} RG {x:.2} {y:.2} {w:.2} {h:.2} re B Q",
            lw = line_width,
            fr = fill.r,
            fg = fill.g,
            fb = fill.b,
            sr = stroke.r,
            sg = stroke.g,
            sb = stroke.b,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_circle(
        &mut self,
        page: usize,
        cx: f32,
        cy: f32,
        radius: f32,
        fill: Option<Color>,
        stroke: Color,
        line_width: f32,
    ) {
        let k = radius * 0.552_284_8;
        let s = self.page_mut(page);
        let _ = write!(s, "q {line_width:.2} w ");
        let _ = write!(s, "{:.3} {:.3} {:.3} RG ", stroke.r, stroke.g, stroke.b);
        if let Some(f) = fill {
            let _ = write!(s, "{:.3} {:.3} {:.3} rg ", f.r, f.g, f.b);
        }
        let _ = write!(
            s,
            "{:.2} {:.2} m \
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c \
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c \
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c \
             {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c ",
            cx + radius,
            cy,
            cx + radius,
            cy + k,
            cx + k,
            cy + radius,
            cx,
            cy + radius,
            cx - k,
            cy + radius,
            cx - radius,
            cy + k,
            cx - radius,
            cy,
            cx - radius,
            cy - k,
            cx - k,
            cy - radius,
            cx,
            cy - radius,
            cx + k,
            cy - radius,
            cx + radius,
            cy - k,
            cx + radius,
            cy,
        );
        let op = if fill.is_some() { "B" } else { "S" };
        let _ = writeln!(s, "{op} Q");
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &mut self,
        page: usize,
        font: Font,
        size: f32,
        x: f32,
        y: f32,
        color: Color,
        text: &str,
    ) {
        let encoded = encode_pdf_string(text);
        let s = self.page_mut(page);
        let _ = writeln!(
            s,
            "q {r:.3} {g:.3} {b:.3} rg BT {font} {size:.2} Tf 1 0 0 1 {x:.2} {y:.2} Tm ({encoded}) Tj ET Q",
            r = color.r,
            g = color.g,
            b = color.b,
            font = font.resource_name(),
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_right(
        &mut self,
        page: usize,
        font: Font,
        size: f32,
        right_x: f32,
        y: f32,
        color: Color,
        text: &str,
    ) {
        let width = estimate_text_width(text, font, size);
        self.draw_text(page, font, size, right_x - width, y, color, text);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text_center(
        &mut self,
        page: usize,
        font: Font,
        size: f32,
        center_x: f32,
        y: f32,
        color: Color,
        text: &str,
    ) {
        let width = estimate_text_width(text, font, size);
        self.draw_text(page, font, size, center_x - width / 2.0, y, color, text);
    }

    pub fn finish(self) -> Result<Vec<u8>, PdfError> {
        if self.pages.is_empty() {
            return Err(PdfError::EmptyDocument);
        }

        let mut buf: Vec<u8> = Vec::with_capacity(16_384);
        buf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

        let page_obj_start = 8usize;
        let total_objects = 7 + self.pages.len() * 2;
        let mut offsets = vec![0usize; total_objects + 1];

        let mut write_obj = |id: usize, body: &[u8]| {
            offsets[id] = buf.len();
            let header = format!("{id} 0 obj\n");
            buf.extend_from_slice(header.as_bytes());
            buf.extend_from_slice(body);
            buf.extend_from_slice(b"\nendobj\n");
        };

        write_obj(1, b"<< /Type /Catalog /Pages 2 0 R >>");

        let kids: Vec<String> = (0..self.pages.len())
            .map(|i| format!("{} 0 R", page_obj_start + i * 2))
            .collect();
        let pages_dict = format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            self.pages.len()
        );
        write_obj(2, pages_dict.as_bytes());

        for (idx, font) in [Font::Regular, Font::Bold, Font::Display, Font::Italic]
            .into_iter()
            .enumerate()
        {
            let font_dict = format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont {} /Encoding /WinAnsiEncoding >>",
                font.base_font()
            );
            write_obj(3 + idx, font_dict.as_bytes());
        }

        let info_dict = format!(
            "<< /Title ({}) /Creator ({}) /Producer ({}) >>",
            encode_pdf_string(&self.title),
            encode_pdf_string(&self.creator),
            encode_pdf_string(&self.creator),
        );
        write_obj(7, info_dict.as_bytes());

        for (i, content) in self.pages.iter().enumerate() {
            let page_id = page_obj_start + i * 2;
            let content_id = page_id + 1;
            let page_dict = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {A4_WIDTH:.2} {A4_HEIGHT:.2}] \
                 /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R /F4 6 0 R >> >> \
                 /Contents {content_id} 0 R >>"
            );
            write_obj(page_id, page_dict.as_bytes());

            let stream_bytes = content.as_bytes();
            let mut stream_obj = Vec::with_capacity(stream_bytes.len() + 64);
            let stream_header = format!("<< /Length {} >>\nstream\n", stream_bytes.len());
            stream_obj.extend_from_slice(stream_header.as_bytes());
            stream_obj.extend_from_slice(stream_bytes);
            stream_obj.extend_from_slice(b"endstream");
            write_obj(content_id, &stream_obj);
        }

        let xref_offset = buf.len();
        let xref_header = format!("xref\n0 {}\n0000000000 65535 f \n", total_objects + 1);
        buf.extend_from_slice(xref_header.as_bytes());
        for offset in &offsets[1..] {
            let entry = format!("{offset:010} 00000 n \n");
            buf.extend_from_slice(entry.as_bytes());
        }

        let trailer = format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 7 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            total_objects + 1
        );
        buf.extend_from_slice(trailer.as_bytes());

        Ok(buf)
    }
}

pub fn estimate_text_width(text: &str, font: Font, size: f32) -> f32 {
    let bold_factor = match font {
        Font::Bold => 1.07,
        Font::Display => 1.02,
        Font::Regular | Font::Italic => 1.0,
    };

    let units: f32 = text
        .chars()
        .map(|ch| match ch {
            'i' | 'l' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' | '`' => 0.27,
            'I' | 'j' | 'f' | 'r' | 't' | '(' | ')' | '[' | ']' | '-' => 0.34,
            ' ' => 0.28,
            'm' | 'w' => 0.80,
            'M' | 'W' => 0.86,
            'A'..='Z' | 'À'..='Ö' | 'Ø'..='Þ' => 0.67,
            '0'..='9' | '+' | '=' => 0.56,
            '—' | '–' => 0.85,
            _ => 0.52,
        })
        .sum();

    units * size * bold_factor
}

pub fn wrap_text(text: &str, font: Font, size: f32, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let max_width = max_width.max(size);

    for paragraph in text.replace("\r\n", "\n").split('\n') {
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        if words.is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut current = String::new();
        for word in words {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };

            if estimate_text_width(&candidate, font, size) <= max_width {
                current = candidate;
            } else {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }
                if estimate_text_width(word, font, size) <= max_width {
                    current = word.to_string();
                } else {
                    for chunk in break_long_word(word, font, size, max_width) {
                        if !current.is_empty() {
                            lines.push(std::mem::take(&mut current));
                        }
                        current = chunk;
                    }
                }
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }

    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn break_long_word(word: &str, font: Font, size: f32, max_width: f32) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();

    for ch in word.chars() {
        let next = format!("{current}{ch}");
        if !current.is_empty() && estimate_text_width(&next, font, size) > max_width {
            parts.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

pub fn encode_pdf_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());

    for ch in input.chars() {
        let normalized = match ch {
            '\n' | '\r' | '\t' => ' ',
            other => other,
        };
        let byte = char_to_win_ansi(normalized).unwrap_or(b'?');

        match byte {
            b'(' => out.push_str("\\("),
            b')' => out.push_str("\\)"),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7E => out.push(byte as char),
            _ => {
                let _ = write!(out, "\\{byte:03o}");
            }
        }
    }
    out
}

fn char_to_win_ansi(ch: char) -> Option<u8> {
    let code = ch as u32;
    if (0x20..=0x7E).contains(&code) || (0xA0..=0xFF).contains(&code) {
        return u8::try_from(code).ok();
    }

    match ch {
        '€' => Some(0x80),
        '‚' => Some(0x82),
        'ƒ' => Some(0x83),
        '„' => Some(0x84),
        '…' => Some(0x85),
        '†' => Some(0x86),
        '‡' => Some(0x87),
        'ˆ' => Some(0x88),
        '‰' => Some(0x89),
        'Š' => Some(0x8A),
        '‹' => Some(0x8B),
        'Œ' => Some(0x8C),
        'Ž' => Some(0x8E),
        '‘' => Some(0x91),
        '’' => Some(0x92),
        '“' => Some(0x93),
        '”' => Some(0x94),
        '•' => Some(0x95),
        '–' => Some(0x96),
        '—' => Some(0x97),
        '˜' => Some(0x98),
        '™' => Some(0x99),
        'š' => Some(0x9A),
        '›' => Some(0x9B),
        'œ' => Some(0x9C),
        'ž' => Some(0x9E),
        'Ÿ' => Some(0x9F),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_french_accents_and_escapes_delimiters() {
        let encoded = encode_pdf_string("Épée (d'acier) \\ cœur");
        assert!(encoded.contains("\\("));
        assert!(encoded.contains("\\)"));
        assert!(encoded.contains("\\\\"));
        assert!(encoded.contains("\\311"));
        assert!(encoded.contains("\\351"));
        assert!(encoded.contains("\\234"));
    }

    #[test]
    fn wraps_long_text_without_losing_words() {
        let lines = wrap_text(
            "An extraordinarily long character description with many words",
            Font::Regular,
            10.0,
            110.0,
        );
        assert!(lines.len() >= 3);
        assert_eq!(
            lines.join(" "),
            "An extraordinarily long character description with many words"
        );
    }

    #[test]
    fn produces_valid_pdf_header_and_xref() {
        let mut doc = PdfDocument::new("Test", "Iron & Spell");
        let p = doc.add_page();
        doc.draw_text(
            p,
            Font::Bold,
            12.0,
            40.0,
            800.0,
            Color::rgb(0, 0, 0),
            "Hello",
        );
        let bytes = doc.finish().unwrap();
        let text = String::from_utf8_lossy(&bytes);

        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(text.contains("/Count 1"));
        assert!(text.contains("xref\n"));
        assert!(text.ends_with("%%EOF\n"));
    }
}
