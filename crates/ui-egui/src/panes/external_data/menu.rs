//! The header menu of the External Data window: the two places it docks, the one it has checked, and Close. The window below the drawing has it on its title
//! strip; the pane at the right has the same rows in its header's menu, with the rows by which a pane shares a space (`panes.rs`).

use diacraft_i18n::{n_, text};
use egui::{Align2, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::DataDock;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

/// The words of the menu's rows.
const DOCK_BOTTOM: &str = n_!("Dock at Bottom");
const DOCK_RIGHT: &str = n_!("Dock at Right");

// i18n: a row of the External Data window's menu, which takes the window out of its dock
const FLOAT: &str = n_!("Float Window");
const CLOSE: &str = n_!("Close");

impl DiacraftApp {
    /// The menu of the title strip.
    pub(super) fn external_data_header_menu(&mut self, resp: &egui::Response) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen = None;
        let mut float = false;
        egui::Popup::menu(resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            // A row longer than the menu's width in English makes the menu wider.
            let font = theme::font(size::LABEL);
            let widest = [DOCK_BOTTOM, DOCK_RIGHT, FLOAT, CLOSE].map(|words| widgets::text_width(ui, text(words), &font));
            ui.set_width(widest.into_iter().fold(180.0, |wide, row| f32::max(wide, row + 32.0)));
            let place = self.external_data_dock_rows(ui, &t);
            float = self.external_data_menu_row(ui, &t, "externaldata.menu.float", text(FLOAT), None);
            let close = self.external_data_close_row(ui, &t);
            chosen = place.or(close);
        });
        if float {
            self.execute_or_say("window.paneFloat", &json!({ "pane": "external_data", "floating": true }));
        }
        if let Some(params) = chosen {
            // The rows of the menu send what the command takes.
            self.execute_or_say("window.externalData", &params);
        }
    }

    /// Dock at Bottom and Dock at Right, the place the window has checked. Gives the parameters of `window.externalData` of the row pressed.
    pub(crate) fn external_data_dock_rows(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Value> {
        let at = self.external_data_dock();
        let mut chosen = None;
        for (name, label, to) in
            [("externaldata.menu.bottom", DOCK_BOTTOM, DataDock::Bottom), ("externaldata.menu.right", DOCK_RIGHT, DataDock::Right)]
        {
            if self.external_data_menu_row(ui, t, name, text(label), Some(at == to)) {
                chosen = Some(json!({ "dock": to.word() }));
            }
        }
        chosen
    }

    /// Close. Gives the parameters of `window.externalData` when it is pressed.
    pub(crate) fn external_data_close_row(&mut self, ui: &mut Ui, t: &Tokens) -> Option<Value> {
        self.external_data_menu_row(ui, t, "externaldata.menu.close", text(CLOSE), None).then(|| json!({ "shown": false }))
    }

    /// One row of the menu: with `checked`, a row that says whether it is the choice made, with a tick drawn in code.
    fn external_data_menu_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str, label: &str, checked: Option<bool>) -> bool {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        match checked {
            Some(on) => widgets::name_toggle(&resp, true, on, label),
            None => widgets::name_button(&resp, true, label),
        }
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        if checked == Some(true) {
            widgets::paint_tick(ui.painter(), pos2(rect.left() + 11.0, rect.center().y), 1.0, Stroke::new(1.6, t.text));
        }
        ui.painter().text(pos2(rect.left() + 24.0, rect.center().y), Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
        self.note(name.to_owned(), rect, true);
        resp.clicked()
    }
}
