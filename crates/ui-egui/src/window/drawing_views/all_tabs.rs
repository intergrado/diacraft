//! The All tabs button at the right end of a row that scrolls: the list of Switch Windows, drawn under it.

use diacraft_i18n::{n_, text};
use egui::{EventFilter, Id, PopupCloseBehavior, Rect, Sense, Ui};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons;
use crate::window::theme::Tokens;
use crate::window::widgets::{self, paint_button_bg};

/// The words of the button, its tip and its name for assistive technology.
const LABEL: &str = n_!("All tabs");

impl DiacraftApp {
    /// Draws the button at `rect` and, when it is open, the list of every window in the order of the row.
    pub(super) fn all_tabs_button(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect) {
        let resp = ui.interact(rect, button_id(), Sense::click());
        widgets::name_button(&resp, true, text(LABEL));
        paint_button_bg(ui, rect, &resp, true, false, t, 4);
        icons::chevron(ui.painter(), rect.center(), 3.5, t.text);
        if resp.has_focus() {
            ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, EventFilter { horizontal_arrows: true, ..EventFilter::default() }));
        }
        self.note("drawing-tabs.all", rect, true);
        egui::Popup::menu(&resp.screen_tip(text(LABEL))).close_behavior(PopupCloseBehavior::CloseOnClick).show(|ui| {
            self.window_list(ui, t, |id, _| format!("drawing-tabs.all.window.{id}"), |_, _| {});
        });
    }
}

/// The id of the button, which the keys of the row reach.
pub(super) fn button_id() -> Id {
    Id::unique("view_tabs_all")
}
