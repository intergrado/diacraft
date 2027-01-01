//! The menu of a tab, which a right click, a long press by touch and Shift+F10 open: Close, Close Others, New Window and Copy Path.

use diacraft_i18n::{n_, text};
use egui::{PopupCloseBehavior, Response};
use serde_json::json;

use super::documents::ONE_WINDOW;
use super::{MOST_VIEWS, too_many};
use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::opened_again;
use crate::state::drawings::Tab;
use crate::window::page_tabs::MENU_WIDTH;
use crate::window::theme::Tokens;

/// The rows by their English names, which their elements carry too: the menu looks them up.
const CLOSE: &str = n_!("Close");
const CLOSE_OTHERS: &str = n_!("Close Others");
const NEW_WINDOW: &str = n_!("New Window");
const COPY_PATH: &str = n_!("Copy Path");

impl DiacraftApp {
    /// Draws the menu of the tab `tab`, whose response is `resp`, when it is open, and does what was chosen.
    pub(super) fn tab_menu(&mut self, resp: &Response, tab: Tab) {
        let t = Tokens::get(&resp.ctx);
        let popup = egui::Popup::context_menu(resp).close_behavior(PopupCloseBehavior::CloseOnClick);
        let popup = opened_again(popup, resp, &mut self.drawings.tab_menu);
        let mut chosen = None;
        popup.show(|ui| {
            // As wide as its rows and no wider, as the page tabs' menu.
            ui.set_width(MENU_WIDTH);
            for (label, verdict) in self.tab_menu_rows(tab) {
                let element = format!("view-tab.{}.menu.{label}", tab.view);
                if self.tab_menu_row(ui, &t, element, text(label), &verdict) {
                    chosen = Some(label);
                }
            }
        });
        match chosen {
            Some(CLOSE) => self.close_window_of_person(&resp.ctx, tab.view),
            Some(CLOSE_OTHERS) => self.close_other_tabs(&resp.ctx, tab.view),
            Some(NEW_WINDOW) => self.new_window_of_tab(tab),
            Some(_) => {
                if let Some(path) = self.path_of_drawing(tab.drawing) {
                    resp.ctx.copy_text(path.to_string_lossy().into_owned());
                }
            }
            None => {}
        }
    }

    /// Each row of the menu with whether it can run, and if not why.
    fn tab_menu_rows(&self, tab: Tab) -> [(&'static str, Result<(), String>); 4] {
        let windows = self.all_tabs();
        let others = if windows.len() > 1 { Ok(()) } else { Err("there is no other tab".to_owned()) };
        let new = if self.document_of_tab(tab).is_master() {
            Err(ONE_WINDOW.to_owned())
        } else if self.windows_of_drawing(tab.drawing) < MOST_VIEWS {
            Ok(())
        } else {
            Err(too_many())
        };
        let path = if self.path_of_drawing(tab.drawing).is_some() { Ok(()) } else { Err("the drawing has no file".to_owned()) };
        [(CLOSE, Ok(())), (CLOSE_OTHERS, others), (NEW_WINDOW, new), (COPY_PATH, path)]
    }

    /// New Window of the tab's drawing: its window comes to the front first, and the new one opens like it.
    fn new_window_of_tab(&mut self, tab: Tab) {
        self.show_view_of_row(tab.view);
        if self.drawings.front() == Some(tab.drawing)
            && let Err(error) = self.execute("window.newView", &json!({}))
        {
            self.say_failure(&error);
        }
    }
}
