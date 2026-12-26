//! The menu of a pane's header, which shares a space, takes one of its own, floats or docks the pane and moves its space, and the row of a pane's menus.

use diacraft_i18n::tl;
use egui::{Align2, Sense, Ui, pos2, vec2};
use serde_json::Value;

use super::{fitted, tip_when_cut};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::inner_window::Window;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// What a press in a pane's menu chose.
enum Choice {
    Share(Pane),
    Own,
    /// Float Window (true) or Dock Window (false).
    Float(bool),
    Up,
    Down,
}

impl DiacraftApp {
    /// The menu of a pane's header: share a space with another pane, take a space of its own, move the space up or down.
    pub(in crate::panes) fn pane_menu(&mut self, resp: &egui::Response, pane: Pane) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen: Option<Choice> = None;
        // The External Data window's own rows (`external_data/menu.rs`), over the rows of every pane and, for Close, under them.
        let mut data: Option<Value> = None;
        egui::Popup::menu(resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            ui.set_width(210.0);
            if pane == Pane::ExternalData {
                data = self.external_data_dock_rows(ui, &t);
                ui.separator();
            }
            let layout = self.ui.panes.spaces.clone();
            let shared = layout.iter().find(|s| s.panes.contains(&pane)).is_some_and(|s| s.panes.len() > 1);
            let floating = self.ui.panes.floats.is_floating(Window::Pane(pane));
            // Float Window, or Dock Window for a pane that floats (`inner_window.rs`).
            if Window::Pane(pane).can_float() {
                let (name, words) = if floating { ("pane.menu.dock", tl!("Dock Window")) } else { ("pane.menu.float", tl!("Float Window")) };
                if self.pane_menu_row(ui, &t, name, words, true) {
                    chosen = Some(Choice::Float(!floating));
                }
                ui.separator();
            }
            let others: Vec<Pane> = Pane::ALL.into_iter().filter(|p| *p != pane && self.ui.panes.is_docked(*p)).collect();
            for other in others {
                // i18n: A row of a pane's menu. {pane}: the title of another pane.
                let words = tl!("Share a space with {pane}").replace("{pane}", other.shown_title());
                if self.pane_menu_row(ui, &t, &format!("pane.menu.share.{}", other.word()), &words, true) {
                    chosen = Some(Choice::Share(other));
                }
            }
            if self.pane_menu_row(ui, &t, "pane.menu.own", tl!("Take a space of its own"), shared) {
                chosen = Some(Choice::Own);
            }
            let at = layout.iter().position(|s| s.panes.contains(&pane));
            if self.pane_menu_row(ui, &t, "pane.menu.up", tl!("Move the space up"), at.is_some_and(|at| at > 0)) {
                chosen = Some(Choice::Up);
            }
            if self.pane_menu_row(ui, &t, "pane.menu.down", tl!("Move the space down"), at.is_some_and(|at| at + 1 < layout.len())) {
                chosen = Some(Choice::Down);
            }
            if pane == Pane::ExternalData {
                ui.separator();
                let close = self.external_data_close_row(ui, &t);
                data = data.take().or(close);
            }
        });
        if let Some(params) = data {
            // The rows of the menu send what the command takes.
            self.execute_or_say("window.externalData", &params);
        }
        let sent = match chosen {
            Some(Choice::Share(other)) => Some(("window.paneDock", serde_json::json!({ "pane": pane.word(), "with": other.word() }))),
            Some(Choice::Own) => Some(("window.paneDock", serde_json::json!({ "pane": pane.word() }))),
            Some(Choice::Float(on)) => Some(("window.paneFloat", serde_json::json!({ "pane": pane.word(), "floating": on }))),
            Some(Choice::Up) => Some(("window.paneMove", serde_json::json!({ "pane": pane.word(), "up": true }))),
            Some(Choice::Down) => Some(("window.paneMove", serde_json::json!({ "pane": pane.word(), "up": false }))),
            None => None,
        };
        if let Some((id, args)) = sent {
            self.execute_or_say(id, &args);
        }
    }

    /// One row of a pane's menu, whose `label` is in the window's language. → whether it was pressed.
    pub(in crate::panes) fn pane_menu_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str, label: &str, enabled: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        widgets::name_button(&resp, enabled, label);
        if enabled && std::mem::take(&mut self.ui.panes.focus_menu) {
            resp.request_focus();
        }
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let font = theme::font(size::LABEL);
        let shown = fitted(ui, label, &font, rect.width() - 16.0);
        ui.painter().text(pos2(rect.left() + 12.0, rect.center().y), Align2::LEFT_CENTER, &shown, font, label_colour(t, enabled));
        self.note(name.to_owned(), rect, enabled);
        tip_when_cut(resp, &shown, label).clicked() && enabled
    }
}
