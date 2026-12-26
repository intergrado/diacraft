//! Pin Pos: the grid of the nine places of a shape's pin on the box around it, and what a screen reader calls each.

use diacraft_i18n::{n_, reason, text, tl};
use egui::{Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::{PIN_PLACES, Selected, pin_place};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::help::ScreenTips as _;
use crate::panes::fields::label_column;
use crate::window::theme::Tokens;
use crate::window::widgets::{self, paint_button_bg};

/// What each place of the grid is called, in the order of [`PIN_PLACES`].
const SAID: [&str; 9] = [
    // i18n: A place of a shape's pin, on the box around the shape: the top left corner.
    n_!("Pin at top-left"),
    // i18n: A place of a shape's pin: the middle of the top side of the box.
    n_!("Pin at top-center"),
    // i18n: A place of a shape's pin: the top right corner of the box.
    n_!("Pin at top-right"),
    // i18n: A place of a shape's pin: the middle of the left side of the box.
    n_!("Pin at middle-left"),
    // i18n: A place of a shape's pin: the middle of the box.
    n_!("Pin at center"),
    // i18n: A place of a shape's pin: the middle of the right side of the box.
    n_!("Pin at middle-right"),
    // i18n: A place of a shape's pin: the bottom left corner of the box.
    n_!("Pin at bottom-left"),
    // i18n: A place of a shape's pin: the middle of the bottom side of the box.
    n_!("Pin at bottom-center"),
    // i18n: A place of a shape's pin: the bottom right corner of the box.
    n_!("Pin at bottom-right"),
];

impl DiacraftApp {
    /// The nine places of the pin on the box. The one the pin is at (the answer's `pin_at`) is marked, none when the pin is at a point of its own or the
    /// shapes differ; a press sends `shape.pin` for every shape selected. A line has no pin of its own, so the grid is quiet for it.
    pub(super) fn pin_grid(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected) {
        let enabled = self.can("shape.pin") && sel.read.shapes.iter().all(|p| !p.one_d);
        let here = sel.read.shapes.iter().map(pin_place).reduce(|a, b| if a == b { a } else { None }).flatten();
        ui.horizontal(|ui| {
            // i18n: The label of the grid that sets where a shape's pin is.
            label_column(ui, t, tl!("Pin Pos"), enabled);
            let (rect, _) = ui.allocate_exact_size(vec2(66.0, 66.0), Sense::hover());
            ui.painter().rect_stroke(rect, 2.0, egui::Stroke::new(1.0, t.input_border), egui::StrokeKind::Inside);
            self.note("pane.size.pin", rect, enabled);
            let mut pressed: Option<&'static str> = None;
            for (n, ((word, fx, fy), said)) in PIN_PLACES.iter().zip(SAID).enumerate() {
                let c = pos2(rect.left() + 11.0 + *fx as f32 * 44.0, rect.top() + 11.0 + (1.0 - *fy as f32) * 44.0);
                let r = egui::Rect::from_center_size(c, vec2(18.0, 18.0));
                let resp = ui.interact(r, ui.scope_id().with(("pin_place", n)), if enabled { Sense::click() } else { Sense::hover() });
                widgets::name_toggle(&resp, enabled, here == Some(n), text(said));
                paint_button_bg(ui, r, &resp, enabled, here == Some(n), t, 9);
                let ink = if enabled { t.text } else { t.text_disabled };
                ui.painter().circle_stroke(c, 4.0, egui::Stroke::new(1.2, ink));
                if here == Some(n) {
                    ui.painter().circle_filled(c, 2.4, ink);
                }
                self.note(format!("pane.size.pin.{word}"), r, enabled);
                let resp = if enabled { resp } else { resp.screen_tip(tl!("A line has no pin of its own: its ends are where it is")) };
                if resp.clicked() && enabled {
                    pressed = Some(*word);
                }
            }
            if let Some(word) = pressed
                && here != PIN_PLACES.iter().position(|(w, _, _)| *w == word)
            {
                let params = json!({"ids": sel.ids, "at": word, "page": sel.page});
                // A shape its move locks held: the engine's words, told under the grid as a refusal is.
                let says = |answer: Value| answer.get("says").and_then(Value::as_str).map(|says| reason(says).into_owned());
                let done = self.execute("shape.pin", &params).map(says).map_err(|e| refusal_words(&e));
                self.finish_commit(sel, "pane.size.pin", done);
            }
        });
    }
}
