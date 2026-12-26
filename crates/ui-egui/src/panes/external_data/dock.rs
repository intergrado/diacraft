//! The External Data window below the drawing: across the drawing area's width, under its page tabs and a ShapeSheet docked below, over the status bar, with its
//! title running up its left edge and, at the top of that strip, its Close button and its menu. The person drags its top edge to make it taller or shorter.

use diacraft_i18n::{context_text, tl};
use egui::{Frame, Panel, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::{DataDock, HEADINGS_H, LINE_H, TITLE, tabs};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::Pane;
use crate::panes::title::tip_when_cut;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

/// The width of the strip that holds the title and the menu.
const STRIP_W: f32 = 24.0;
/// How many lines of the list the window shows when it opens, and the fewest it is dragged to.
const OPEN_LINES: f32 = 8.0;
const LEAST_LINES: f32 = 3.0;

/// The size of the two buttons of the strip and the step from one to the next, in points.
const BUTTON: f32 = 20.0;
const BUTTON_STEP: f32 = 22.0;

impl DiacraftApp {
    /// The window below the drawing, when it is open and docks there. Drawn as a panel at the bottom of what is left of the window, so the order in which the window
    /// draws its panels says what is over it (`app.rs`).
    pub(crate) fn external_data_below(&mut self, ui: &mut Ui, t: Tokens) {
        if !(self.external_data_shown() && self.external_data_dock() == DataDock::Bottom) {
            return;
        }
        let (first, least, most) = below_sizes(ui.available_height());
        let panel = Panel::bottom("external_data_below")
            .resizable(true)
            .default_size(first)
            .size_range(least..=most)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                ui.set_min_size(rect.size());
                let strip = Rect::from_min_size(rect.min, vec2(STRIP_W, rect.height()));
                self.external_data_content(ui, &t, Rect::from_min_max(pos2(strip.right(), rect.top()), rect.max));
                self.external_data_strip(ui, &t, strip);
            });
        // i18n: The name of the handle at the top edge of the External Data window, which makes the window taller or shorter.
        widgets::name_resize_handle(ui, "external_data_below", tl!("Resize the External Data window"));
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.separator));
        self.note("externaldata", rect, true);
    }

    /// The strip at the left: the Close button, the menu button, and the title running up under them.
    fn external_data_strip(&mut self, ui: &Ui, t: &Tokens, strip: Rect) {
        ui.painter().rect_filled(strip, 0.0, t.panel_header_fill);
        ui.painter().vline(strip.right() - 0.5, strip.y_range(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(strip.center().x, strip.top() + 13.0), vec2(BUTTON, BUTTON));
        let menu = close.translate(vec2(0.0, BUTTON_STEP));
        // Close: an X drawn in code, as the panes at the right draw theirs, and it does what the menu's Close does.
        let resp = ui.interact(close, ui.scope_id().with("external_data_close"), Sense::click());
        let words = Pane::ExternalData.close_words();
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, close, &resp, true, false, t, 3);
        let (c, r) = (close.center(), 4.5);
        let stroke = Stroke::new(1.3, t.text);
        ui.painter().line_segment([c + vec2(-r, -r), c + vec2(r, r)], stroke);
        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
        self.note("externaldata.close", close, true);
        if resp.screen_tip(words).clicked() {
            self.execute_or_say("window.externalData", &json!({ "shown": false }));
        }
        let resp = ui.interact(menu, ui.scope_id().with("external_data_menu"), Sense::click());
        let words = Pane::ExternalData.options_words();
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, menu, &resp, true, false, t, 3);
        for dx in [-4.5, 0.0, 4.5] {
            ui.painter().circle_filled(menu.center() + vec2(dx, 0.0), 1.4, t.text_dim);
        }
        self.note("externaldata.menu", menu, true);
        self.external_data_header_menu(&resp.screen_tip(words));
        // The title, turned a quarter to the left about the corner it starts at, so that it runs up the middle of what the buttons leave of the strip. A window too short for the whole
        // of it shows it cut short with an ellipsis.
        let room = Rect::from_min_max(pos2(strip.left(), menu.bottom() + 2.0), strip.max);
        let title = context_text("ribbon", TITLE);
        let galley = title_fitting(ui, t, title, room.height() - 4.0);
        let shown = galley.text().to_owned();
        let text = galley.size();
        let start = pos2(room.center().x - text.y / 2.0, (room.center().y + text.x / 2.0).min(room.bottom()));
        let turned = egui::epaint::TextShape::new(start, galley, t.text).with_angle(-std::f32::consts::FRAC_PI_2);
        ui.painter().with_clip_rect(room).add(egui::Shape::Text(turned));
        // The title takes the keyboard when a key opened the window, and is no stop of Tab at any other time.
        let id = ui.scope_id().with("external_data_title");
        let takes_keyboard = self.ui.panes.news.asks_for(Pane::ExternalData) || ui.memory(|m| m.has_focus(id));
        let resp = ui.interact(room, id, if takes_keyboard { Sense::focusable_noninteractive() } else { Sense::hover() });
        self.title_heading(ui, t, Pane::ExternalData, &resp, title);
        self.note("externaldata.title", room, true);
        tip_when_cut(resp, &shown, title);
    }
}

/// The heights the window has below the drawing in a middle band `band` points tall: the one it opens at (eight lines), the least (three lines) and the most (half the
/// band, and never less than the least). The headings are over the lines and the tabs under them.
fn below_sizes(band: f32) -> (f32, f32, f32) {
    let band = if band.is_finite() { band.max(0.0) } else { 0.0 };
    let around = HEADINGS_H + tabs::TABS_H;
    let least = around + LEAST_LINES * LINE_H;
    let most = (band * 0.5).max(least);
    ((around + OPEN_LINES * LINE_H).min(most), least, most)
}

/// The title `title` of a window below the drawing laid out in one line no longer than `room` points: whole when it fits, else the most of its first letters that do with an
/// ellipsis after them, and nothing when not even one does.
pub(crate) fn title_fitting(ui: &Ui, t: &Tokens, title: &str, room: f32) -> std::sync::Arc<egui::Galley> {
    let laid = |text: String| ui.painter().layout_no_wrap(text, theme::font(size::LABEL), t.text);
    let whole = laid(title.to_owned());
    if whole.size().x <= room {
        return whole;
    }
    let letters: Vec<char> = title.chars().collect();
    for take in (1..letters.len()).rev() {
        let shortened: String = letters[..take].iter().collect::<String>().trim_end().to_owned() + "\u{2026}";
        let galley = laid(shortened);
        if galley.size().x <= room {
            return galley;
        }
    }
    laid(String::new())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/external_data/dock/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/external_data/dock/kani_proofs.rs"]
mod kani_proofs;
