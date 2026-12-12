//! Print-only labels, laid out with the same fonts and glyph rendering as drawing text.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_doc::print_header_footer::PrintHeaderFooter;
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run, style};
use kurbo::{Affine, Rect, Shape};

use super::{JobPlan, Sheet};
use crate::frame::Frame;
use crate::read::Cx;
use crate::skips::{SkipKind, Skips};
use crate::target::{Target, TextSource};
use crate::{Renderer, eval_ctx};

const MAX_EXPANDED_CHARS: usize = 2_048;

/// A snapshot of the source file and the time of this print. The engine is responsible for clock and path access.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PrintFields {
    pub file_stem: String,
    /// Includes the leading dot, so the adjacent stem and extension fields give the whole file name.
    pub file_extension: String,
    pub short_date: String,
    pub long_date: String,
    pub time: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Labels {
    pub(super) settings: PrintHeaderFooter,
    sheets: String,
    fields: PrintFields,
}

/// Leave enough physical room for a line wherever this document prints text, without changing its page cells.
pub(super) fn gutters(doc: &Document) -> [f64; 2] {
    let settings = doc.print_header_footer();
    let line = f64::from(settings.font_points) / 72.0 * 1.5;
    let [header, footer] = settings.text;
    let [top, bottom] = settings.margins;
    let needed = |row: [String; 3], margin| {
        if row.iter().any(|text| !text.trim().is_empty()) { margin + line } else { 0.0 }
    };
    [needed(header, top), needed(footer, bottom)]
}

impl JobPlan {
    /// Attaches one shared snapshot after the print scope, sheet count and order are final.
    pub fn prepare_header_footer(&mut self, doc: &Document, fields: PrintFields) {
        let settings = doc.print_header_footer();
        let labels = settings
            .text
            .iter()
            .flatten()
            .any(|text| !text.is_empty())
            .then(|| Arc::new(Labels { settings, sheets: self.sheet_count().to_string(), fields }));
        for sheet in self.pages.iter_mut().flat_map(|page| &mut page.sheets) {
            sheet.labels.clone_from(&labels);
        }
    }
}

fn expand(raw: &str, number: &str, page: &str, labels: &Labels) -> String {
    let mut chars = raw.chars();
    let mut out = String::new();
    let mut count = 0;
    while let Some(c) = chars.next() {
        let mut literal = [0; 4];
        let value = if c != '&' {
            c.encode_utf8(&mut literal)
        } else {
            match chars.next() {
                Some('&') | None => "&",
                Some('p') => number,
                Some('P') => &labels.sheets,
                Some('n') => page,
                Some('f') => &labels.fields.file_stem,
                Some('e') => &labels.fields.file_extension,
                Some('d') => &labels.fields.short_date,
                Some('D') => &labels.fields.long_date,
                Some('t' | 'T') => &labels.fields.time,
                Some(other) => {
                    out.push('&');
                    count += 1;
                    other.encode_utf8(&mut literal)
                }
            }
        };
        for character in value.chars().take(MAX_EXPANDED_CHARS.saturating_sub(count)) {
            out.push(character);
            count += 1;
        }
        if count >= MAX_EXPANDED_CHARS {
            break;
        }
    }
    out
}

impl Renderer {
    /// Paints after the drawing clip has been removed. The slots are in physical sheet inches, not drawing/page coordinates.
    pub(crate) fn paint_sheet_labels<T: Target>(&mut self, doc: &Document, sheet: &Sheet, canvas: &mut T) -> Skips {
        let Some(labels) = &sheet.labels else { return Skips::default() };
        let Some(page) = doc.page(sheet.page) else { return Skips::default() };
        let Some(back) = sheet.sheet_to_page() else { return Skips::default() };
        let number = sheet.number.saturating_add(1).to_string();
        let mut eval = eval_ctx();
        let cx = Cx::new(doc, &mut eval);
        let mut frame = Frame::new(&cx, canvas, &self.fonts, &mut self.caches, self.limits);
        frame.clock = self.clock.clone();
        frame.start = frame.clock.now();
        frame.cancel = self.cancel.clone();
        frame.print = true;
        let settings = &labels.settings;
        let char_fmt = Arc::new(CharFormat {
            font: settings.font_family.clone(),
            size: f64::from(settings.font_points) / 72.0,
            color: settings.color,
            style: (u8::from(settings.bold) * style::BOLD) | (u8::from(settings.italic) * style::ITALIC),
            ..CharFormat::default()
        });
        let width = sheet.printable.width() / 3.0;
        for (row, (slots, padding)) in settings.text.iter().zip(settings.margins).enumerate() {
            let (top, bottom) = if row == 0 { (padding, sheet.printable.y0) } else { (sheet.printable.y1, sheet.height - padding) };
            if bottom <= top {
                continue;
            }
            let block = BlockFormat {
                left_margin: 0.0,
                right_margin: 0.0,
                top_margin: 0.0,
                bottom_margin: 0.0,
                height: Some(bottom - top),
                vertical_align: if row == 0 { 0 } else { 2 },
                ..BlockFormat::default()
            };
            for ((x, raw), halign) in [0.0, width, width * 2.0].into_iter().zip(slots).zip([0, 1, 2]) {
                let text = expand(raw, &number, &page.name, labels);
                if text.trim().is_empty() {
                    continue;
                }
                let x = sheet.printable.x0 + x;
                let runs = [Run::new(&text, Arc::clone(&char_fmt), Arc::new(ParaFormat { halign, ..ParaFormat::default() }))];
                let byte_at: Vec<_> = text.char_indices().map(|(i, _)| i).chain(std::iter::once(text.len())).collect();
                let chars = byte_at.len().saturating_sub(1);
                let who = || "print header or footer".to_owned();
                let Some(laid) = frame.lay_out_label(&runs, &block, width, chars) else {
                    let kind = if frame.label_chars.saturating_add(chars) > frame.limits.max_label_chars {
                        SkipKind::TextCharBudget
                    } else {
                        SkipKind::TextBudget
                    };
                    cx.note(kind, who);
                    continue;
                };
                let source = frame.canvas.wants_text().then_some(TextSource { text: &text, byte_at: &byte_at });
                frame.note_text(&laid, &who);
                let clip = back * Rect::new(x, top, x + width, bottom).to_path(0.1);
                let mark = frame.canvas.mark();
                frame.canvas.push_clip(&clip);
                let place = back * Affine::translate((x, bottom)) * Affine::scale_non_uniform(1.0, -1.0);
                frame.paint_laid(&laid, place, source, &who);
                frame.canvas.rewind(mark);
            }
        }
        cx.take_skips()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printed_fields_are_case_sensitive_literal_and_bounded() {
        let labels = Labels {
            settings: PrintHeaderFooter::default(),
            sheets: "7".to_owned(),
            fields: PrintFields {
                file_stem: "Meter".to_owned(),
                file_extension: ".diacraft".to_owned(),
                short_date: "2026-02-04".to_owned(),
                long_date: "Wednesday, February 04, 2026".to_owned(),
                time: "15:00:00".to_owned(),
            },
        };
        assert_eq!(
            expand("&& &p/&P &n &f&e &d &D &t &T &x &", "3", "Overview", &labels),
            "& 3/7 Overview Meter.diacraft 2026-02-04 Wednesday, February 04, 2026 15:00:00 15:00:00 &x &"
        );
        assert_eq!(expand(&"&n".repeat(64), "3", &"ç".repeat(128), &labels).chars().count(), MAX_EXPANDED_CHARS);
    }
}
