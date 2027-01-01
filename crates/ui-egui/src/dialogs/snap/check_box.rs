//! The check box of the Snap & Glue dialog, drawn as the Text dialog's boxes are. A box that does not work is gray, keeps its tick and takes no press.

use egui::{CornerRadius, Sense, Stroke, StrokeKind, Ui, vec2};

use diacraft_i18n::text;

use super::{ROW_H, Row, SnapDialog};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{BoxMark, paint_check_box};

/// What a box shows: the option it stands for and its caption, whether it is ticked, whether it works, the name assistive technology hears (it says which list
/// the box is in) and how wide it is.
pub(super) struct Shown<'a> {
    pub row: Row,
    pub on: bool,
    pub works: bool,
    pub accessible: &'a str,
    pub width: f32,
}

/// Draws the box. → whether a press turned it, which only a box that works can be.
pub(super) fn check_box(ui: &mut Ui, t: &Tokens, shown: Shown<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let Shown { row: (name, caption), on, works, accessible, width } = shown;
    let (rect, resp) = ui.allocate_exact_size(vec2(width.max(40.0), ROW_H), if works { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, works, on, accessible));
    let painter = ui.painter_at(rect);
    if works && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let (fill, edge) = if works { (if on { t.accent } else { t.input_fill }, t.input_border) } else { (t.input_fill, t.text_disabled) };
    let mark = if on { BoxMark::Tick(if works { t.accent_text } else { t.text_disabled }) } else { BoxMark::Clear };
    paint_check_box(&painter, b, fill, edge, mark);
    let colour = if works { t.text } else { t.text_disabled };
    painter.text(egui::pos2(rect.left() + 26.0, rect.center().y), egui::Align2::LEFT_CENTER, text(caption), theme::font(size::LABEL), colour);
    seen.push((format!("snapglue.option.{name}"), rect, works));
    works && resp.clicked()
}

/// The box of one option of the dialog's draft: a press turns it the other way.
pub(super) fn option_box(ui: &mut Ui, t: &Tokens, d: &mut SnapDialog, shown: Shown<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let name = shown.row.0;
    if check_box(ui, t, shown, seen) {
        d.toggle(name);
    }
}
