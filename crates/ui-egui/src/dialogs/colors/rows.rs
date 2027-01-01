//! The rows under the colour fields of the Colors dialog: a number of the colour model, the Hex box, and the New and Current swatches.

use diacraft_engine::formatting::Rgb;
use diacraft_i18n::{tc, tl};
use egui::{CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use super::{ColorsDialog, hex_text};
use crate::panes::measure::drag_value;
use crate::window::theme::{self, Tokens, size};

/// A number box of the colour model: its label, element name, value, range and step.
pub(super) struct NumberRow<'a> {
    pub(super) label: &'a str,
    pub(super) key: &'a str,
    pub(super) value: &'a mut f64,
    pub(super) range: std::ops::RangeInclusive<f64>,
    pub(super) speed: f64,
}

/// A labelled number box: a drag value with its arrows. → whether the person changed it.
pub(super) fn number_row(ui: &mut Ui, t: &Tokens, row: NumberRow<'_>, seen: &mut Vec<(String, Rect, bool)>) -> bool {
    let NumberRow { label, key, value, range, speed } = row;
    let (before, mut held, shown) = (*value, (*value).clamp(*range.start(), *range.end()), (*value).round().clamp(*range.start(), *range.end()));
    ui.horizontal(|ui| {
        ui.add_sized([70.0, 22.0], egui::Label::new(RichText::new(label).font(theme::font(size::LABEL)).color(t.text)));
        let r = ui.add(drag_value(egui::DragValue::new(&mut held).range(range).clamp_existing_to_range(false).speed(speed).max_decimals(0)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, label));
        seen.push((key.to_owned(), r.rect, true));
        *value = if r.changed() && (held != shown || r.dragged()) { held } else { *value };
    });
    *value != before
}

/// The Hex box: a colour as `#rrggbb`, taken when the box loses the keyboard or Enter is pressed. What is not a colour is told in words.
pub(super) fn hex_row(ui: &mut Ui, t: &Tokens, dialog: &mut ColorsDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal(|ui| {
        ui.add_sized([70.0, 22.0], egui::Label::new(RichText::new(tl!("Hex")).font(theme::font(size::LABEL)).color(t.text)));
        let mut out = egui::TextEdit::singleline(&mut dialog.hex).desired_width(86.0).char_limit(9).font(theme::font(size::LABEL)).show(ui);
        // The box takes the keyboard with its text selected, so that typing a colour replaces the one shown.
        if out.response.gained_focus() {
            let end = egui::text::CCursor::new(dialog.hex.chars().count());
            out.state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), end)));
            out.state.store(ui.ctx(), out.response.id);
        }
        let edit = out.response;
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Hex")));
        seen.push(("colors.hex".to_owned(), edit.rect, true));
        if edit.lost_focus() {
            hex_text::take(dialog);
        }
    });
}

/// The New and the Current swatch side by side.
pub(super) fn swatches(ui: &mut Ui, t: &Tokens, dialog: &ColorsDialog, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal(|ui| {
        for (label, key, colour) in
            [(tc!("dialog.colors", "New"), "colors.new", Some(dialog.new)), (tl!("Current"), "colors.current", dialog.current)]
        {
            ui.label(RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
            let (rect, resp) = ui.allocate_exact_size(vec2(44.0, 22.0), Sense::hover());
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Label,
                    true,
                    format!("{label} {}", colour.map_or_else(|| tc!("dialog.colors", "none").to_owned(), Rgb::hex)),
                )
            });
            match colour {
                Some(Rgb(r, g, b)) => {
                    ui.painter().rect_filled(rect, CornerRadius::same(2), theme::document_colour(r, g, b));
                }
                None => {
                    ui.painter().line_segment([rect.left_bottom(), rect.right_top()], Stroke::new(1.25, t.text_dim));
                }
            }
            ui.painter().rect_stroke(rect, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            seen.push((key.to_owned(), rect, true));
            ui.add_space(8.0);
        }
    });
}
