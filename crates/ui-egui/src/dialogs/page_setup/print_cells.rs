//! The boxes of Page Setup that stand inside a sentence: the print zoom and margins that the page's cells hold, and the custom drawing scale. Each sentence is one row of
//! the catalog, drawn in pieces around its boxes in the order of the translation.

use diacraft_i18n::tl;
use diacraft_render::print::PrintSetup;
use egui::{RichText, Ui};

use super::draft::Draft;
use super::{SCALE_INDENT, field, heading, number_text, unit_choice};
use crate::window::i18n::around;
use crate::window::theme::{self, Tokens, size};

/// A box that shows a number the page's cells hold and takes none: the engine has no command that writes it.
fn quiet_box(ui: &mut Ui, text: &str, words: &str) -> egui::Response {
    let mut shown = text.to_owned();
    let response = ui.add(egui::TextEdit::singleline(&mut shown).desired_width(44.0).font(theme::font(size::LABEL)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, false, words));
    response
}

/// The words of a sentence between two boxes: nothing where the translation has none there.
fn between(ui: &mut Ui, words: &str) {
    if !words.is_empty() {
        ui.label(words);
    }
}

/// The zoom of the print: a radio button with the first words of its sentence, then its boxes and the words after each.
fn zoom_row(ui: &mut Ui, on: bool, sentence: &str, boxes: &[(&str, String, &str)], name: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let places: Vec<&str> = boxes.iter().map(|(place, ..)| *place).collect();
    let (lead, rest) = around(sentence, &places);
    ui.horizontal_wrapped(|ui| {
        let r = ui.radio(on, lead.as_str());
        seen.push((name.to_owned(), r.rect, false));
        for (n, after) in rest {
            if let Some((_, value, words)) = boxes.get(n) {
                quiet_box(ui, value, words);
            }
            between(ui, &after);
        }
    });
}

/// The margins that the page's cells hold, each in a box inside one sentence.
fn margins_row(ui: &mut Ui, margins: [f64; 4], seen: &mut Vec<(String, egui::Rect, bool)>) {
    let words = [tl!("Left margin"), tl!("Right margin"), tl!("Top margin"), tl!("Bottom margin")];
    // i18n: The margins of a printed page, each in a box: left, right, top and bottom.
    let sentence = tl!("Margins in inches: left {left} right {right} top {top} bottom {bottom}");
    let (lead, rest) = around(sentence, &["left", "right", "top", "bottom"]);
    let row = ui.horizontal_wrapped(|ui| {
        between(ui, &lead);
        for (n, after) in rest {
            if let (Some(value), Some(words)) = (margins.get(n), words.get(n)) {
                quiet_box(ui, &number_text(*value), words);
            }
            between(ui, &after);
        }
    });
    seen.push(("pagesetup.print.margins".to_owned(), row.response.rect, false));
}

/// What the page's cells say about printing, drawn quiet: the engine has no command that writes them yet.
pub(super) fn print_cells(ui: &mut Ui, t: &Tokens, print: Option<PrintSetup>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, tl!("Print zoom, margins and centering: the page's own cells, which no command changes yet"));
    ui.add_enabled_ui(false, |ui| {
        let zoom = [("box", number_text(print.map_or(100.0, |p| p.scale_x * 100.0)), tl!("Print zoom in percent"))];
        let on = print.is_some_and(|p| !p.fit);
        zoom_row(ui, on, tl!("Adjust to {box}% of normal size"), &zoom, "pagesetup.print.zoom", seen);
        let sheets = [
            ("across", print.map_or(1, |p| p.pages_x).to_string(), tl!("Sheets across")),
            ("down", print.map_or(1, |p| p.pages_y).to_string(), tl!("Sheets down")),
        ];
        // i18n: Two boxes: how many sheets of paper wide and how many tall the printed page is.
        let fit = tl!("Fit to {across} sheets across by {down} down");
        zoom_row(ui, print.is_some_and(|p| p.fit), fit, &sheets, "pagesetup.print.fit", seen);
        margins_row(ui, print.map_or([0.25; 4], |p| [p.left, p.right, p.top, p.bottom]), seen);
        ui.horizontal_wrapped(|ui| {
            for (name, words, on) in [
                ("centre_x", tl!("Center horizontally"), print.is_some_and(|p| p.centre_x)),
                ("centre_y", tl!("Center vertically"), print.is_some_and(|p| p.centre_y)),
                ("grid", tl!("Print grid lines"), print.is_some_and(|p| p.print_grid)),
            ] {
                let mut on = on;
                let r = ui.checkbox(&mut on, words);
                seen.push((format!("pagesetup.print.{name}"), r.rect, false));
            }
        });
    });
}

/// The custom scale: a length of the paper and a length in the drawing, each a box with its unit, in one sentence.
pub(super) fn custom_scale_row(ui: &mut Ui, t: &Tokens, d: &mut Draft, custom: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let colour = if custom { t.text } else { t.text_disabled };
    // i18n: The custom scale of a drawing: a length on paper and the length it stands for in the drawing, as "1 in on paper = 4 ft in the drawing".
    let (lead, rest) = around(tl!("{paper} on paper = {drawing} in the drawing"), &["paper", "drawing"]);
    let words = |ui: &mut Ui, said: &str| {
        if !said.is_empty() {
            ui.label(RichText::new(said).font(theme::font(size::LABEL)).color(colour));
        }
    };
    // (A row that wraps in a narrow window keeps its second line under the first, indented.)
    ui.horizontal(|ui| {
        ui.add_space(SCALE_INDENT);
        ui.horizontal_wrapped(|ui| {
            words(ui, &lead);
            for (n, after) in rest {
                if n == 0 {
                    field(ui, &mut d.scale_paper, "pagesetup.scale.paper", custom, seen);
                    unit_choice(ui, &mut d.scale_paper_unit, "pagesetup.scale.paper_unit", custom, seen);
                } else {
                    field(ui, &mut d.scale_drawing, "pagesetup.scale.drawing", custom, seen);
                    unit_choice(ui, &mut d.scale_drawing_unit, "pagesetup.scale.drawing_unit", custom, seen);
                }
                words(ui, &after);
            }
        });
    });
}
