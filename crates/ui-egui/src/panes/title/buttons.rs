//! The two buttons of a pane's header: the menu of the pane and its Close.

use egui::{Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::Pane;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets::{self, paint_button_bg};

impl DiacraftApp {
    /// The name of a part of the header of `pane`. The External Data window below the drawing has names of its own.
    pub(super) fn head_part(&self, pane: Pane, part: &str) -> String {
        if self.is_data_window_below(pane) { format!("externaldata.{part}") } else { format!("pane.{}.{part}", pane.word()) }
    }

    /// The button with three dots in `place`, which opens the menu of `pane`. It takes the keyboard when F6 opened the pane from its strip.
    pub(in crate::panes) fn menu_button(&mut self, ui: &Ui, t: &Tokens, pane: Pane, place: Rect) {
        let resp = ui.interact(place, ui.scope_id().with(("pane_menu", pane.word())), Sense::click());
        let words = pane.options_words();
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, place, &resp, true, false, t, 3);
        for dx in [-4.5, 0.0, 4.5] {
            ui.painter().circle_filled(place.center() + vec2(dx, 0.0), 1.4, t.text_dim);
        }
        self.note(self.head_part(pane, "menu"), place, true);
        self.ui.panes.buttons.push((pane, resp.id));
        if self.ui.panes.docks.takes_keyboard.take_if(|window| *window == Window::Pane(pane)).is_some() {
            resp.request_focus();
        }
        self.pane_menu(&resp.screen_tip(words), pane);
    }

    /// The close button of `pane` in `place`, an X drawn in code.
    pub(in crate::panes) fn close_button(&mut self, ui: &Ui, t: &Tokens, pane: Pane, place: Rect) {
        let resp = ui.interact(place, ui.scope_id().with(("pane_close", pane.word())), Sense::click());
        let words = pane.close_words();
        widgets::name_button(&resp, true, &words);
        paint_button_bg(ui, place, &resp, true, false, t, 3);
        let (c, r) = (place.center(), 4.5);
        let stroke = Stroke::new(1.3, t.text);
        ui.painter().line_segment([c + vec2(-r, -r), c + vec2(r, r)], stroke);
        ui.painter().line_segment([c + vec2(-r, r), c + vec2(r, -r)], stroke);
        self.note(self.head_part(pane, "close"), place, true);
        if resp.screen_tip(words).clicked() {
            self.close_pane(pane);
        }
    }

    /// Closes `pane` as its button and the row of its menu do.
    pub(super) fn close_pane(&mut self, pane: Pane) {
        if pane == Pane::ExternalData {
            self.execute_or_say("window.externalData", &json!({ "shown": false }));
        } else {
            self.execute_or_say("window.pane", &json!({ "pane": pane.word(), "shown": false }));
        }
    }
}
