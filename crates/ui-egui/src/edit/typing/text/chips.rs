//! The fields of the shape under its characters, one chip each: what each shows, which is never typed over.

use diacraft_engine::draw::TextField;
use diacraft_engine::shown;
use diacraft_i18n::{filled, tl};
use egui::{CornerRadius, Frame, Margin, Rect, RichText, Sense, Stroke, Ui, vec2};

use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The most characters of a field's result a chip shows.
const FIELD_CHARS: usize = 40;

/// The fields of the shape under its characters: one chip each, with what it shows. They are labels that sense nothing but the pointer's
/// rest, so the box's keys and clicks never reach them; each says in its hover text that it is not typed over. → where each was drawn.
pub(super) fn field_chips(ui: &mut Ui, t: &Tokens, fields: &[TextField]) -> Vec<Rect> {
    if fields.is_empty() {
        return Vec::new();
    }
    let mut drawn = Vec::with_capacity(fields.len());
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
        // i18n: Before the chips of the fields under the box of a shape's text.
        ui.label(RichText::new(tl!("Fields:")).font(theme::font(size::LABEL - 1.0)).color(t.text_dim));
        for field in fields {
            let result = shown(&field.text, FIELD_CHARS);
            let words = if result.is_empty() {
                tl!("A field. It shows nothing, and is not typed over.").to_owned()
            } else {
                // i18n: The tip of a field's chip. {result}: what the field shows.
                filled(tl!("A field. It shows {result}, and is not typed over."), &[("result", &result)])
            };
            let chip = Frame::new()
                .fill(t.accent_soft)
                .stroke(Stroke::new(1.0, t.input_border))
                .corner_radius(CornerRadius::same(3))
                .inner_margin(Margin::symmetric(5, 1))
                .show(ui, |ui| {
                    // i18n: On the chip of a field that shows nothing.
                    let text = if result.is_empty() { tl!("(empty)").to_owned() } else { result.clone() };
                    ui.add(egui::Label::new(RichText::new(text).font(theme::font(size::LABEL)).color(t.text)).selectable(false).sense(Sense::hover()))
                });
            // i18n: What a screen reader says of a field's chip. {result}: what the field shows.
            let name = filled(tl!("Field {result}"), &[("result", &result)]);
            chip.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
            drawn.push(chip.response.rect);
            chip.response.screen_tip(words);
        }
    });
    drawn
}
