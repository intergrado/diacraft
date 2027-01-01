//! The menu of a pane's title: Float Window or Dock Window, AutoHide, AutoFit, the rows that belong to the pane, the sides it docks at, the spaces it shares, and Close.

mod menu_row;

use menu_row::{Mark, MenuRow};

use diacraft_i18n::{tc, tl};
use egui::{Align2, Response, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use super::{fitted, tip_when_cut};
use crate::app::DiacraftApp;
use crate::panes::external_data::DataDock;
use crate::panes::{Pane, Side};
use crate::window::inner_window::Window;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::menu_scroll::tall_menu;
use crate::window::widgets::{self, label_colour, paint_button_bg, text_width};

/// The narrowest the menu is, and what it is wider than its longest words, in points.
const LEAST_W: f32 = 210.0;
const ROUND_WORDS: f32 = 32.0;
/// Where the words of a row begin, without a place for a check mark before them and with one.
const PLAIN_AT: f32 = 12.0;
const MARKED_AT: f32 = 24.0;

impl DiacraftApp {
    /// The menu of a pane's header under its button `resp`.
    pub(in crate::panes) fn pane_menu(&mut self, resp: &Response, pane: Pane) {
        let t = Tokens::get(&resp.ctx);
        let mut chosen = None;
        egui::Popup::menu(resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            let groups = self.menu_of_pane(pane);
            let font = theme::font(size::LABEL);
            let widest = groups.iter().flatten().map(|row| text_width(ui, &row.words, &font)).fold(0.0, f32::max);
            let room = (ui.ctx().content_rect().width() - 32.0).max(120.0);
            tall_menu(ui, &t, (widest + ROUND_WORDS).max(LEAST_W).min(room), |ui| {
                for (at, group) in groups.into_iter().enumerate() {
                    if at > 0 {
                        ui.separator();
                    }
                    for row in group {
                        if self.marked_row(ui, &t, &row) {
                            chosen = Some(row.runs);
                        }
                    }
                }
            });
        });
        if let Some((id, params)) = chosen {
            self.execute_or_say(id, &params);
        }
    }

    /// A right click on `title`, the title of `pane` as `ui` draws it, opens the menu of its button.
    pub(super) fn menu_of_title(&self, ui: &Ui, title: &Response, pane: Pane) {
        if title.secondary_clicked() {
            egui::Popup::open_id(ui.ctx(), ui.scope_id().with(("pane_menu", pane.word())).with("popup"));
            ui.ctx().request_repaint();
        }
    }

    /// The rows of the menu of `pane`, in groups with a line between them.
    fn menu_of_pane(&self, pane: Pane) -> Vec<Vec<MenuRow>> {
        let groups =
            [self.float_and_hide_rows(pane), self.rows_of_the_pane(pane), self.side_rows(pane), self.space_rows(pane), vec![self.close_row(pane)]];
        groups.into_iter().filter(|group| !group.is_empty()).collect()
    }

    /// Float Window, with Dock Window in its place for a pane that floats, AutoHide, which belongs to a docked pane, and AutoFit of the two panes that have it.
    fn float_and_hide_rows(&self, pane: Pane) -> Vec<MenuRow> {
        let window = Window::Pane(pane);
        let floating = self.ui.panes.floats.is_floating(window);
        let mut rows = Vec::new();
        if window.can_float() {
            let (part, words) = if floating { ("dock", tl!("Dock Window")) } else { ("float", tl!("Float Window")) };
            let runs = ("window.paneFloat", json!({ "pane": pane.word(), "floating": !floating }));
            rows.push(MenuRow::new(self.menu_part(pane, part), words, Mark::Room, runs));
        }
        if floating && self.can_leave(window) {
            let out = !self.ui.panes.floats.is_outside(window);
            // i18n: Two rows of the menu of a pane that floats: the first gives it a window of its own beside the program's window, the second puts it back into it.
            let words = if out { tl!("Move Out of the Window") } else { tl!("Move Back Into the Window") };
            let runs = ("window.paneFloat", json!({ "pane": pane.word(), "outside": out }));
            rows.push(MenuRow::new("pane.menu.outside".to_owned(), words, Mark::Room, runs));
        }
        let hides = self.hides_by_itself(window);
        // i18n: A row of a pane's menu with a check mark: the docked pane folds to a strip with its title, and comes back while the pointer is on it.
        let words = tl!("AutoHide");
        let runs = ("window.paneAutoHide", json!({ "pane": pane.word(), "on": !hides }));
        rows.push(MenuRow { enabled: !floating, ..MenuRow::new(self.menu_part(pane, "autohide"), words, Mark::Check(hides), runs) });
        if pane.first_fit().is_some() {
            let fits = self.fits_its_rows(pane);
            let runs = ("window.paneAutoFit", json!({ "pane": pane.word(), "on": !fits }));
            // i18n: A row of the menu of the Shape Data and the Size & Position window with a check mark: while the window floats it is as high as its rows.
            rows.push(MenuRow::new(self.menu_part(pane, "autofit"), tl!("AutoFit"), Mark::Check(fits), runs));
        }
        rows
    }

    /// The rows that belong to `pane` alone: those of the Shape Data window.
    fn rows_of_the_pane(&self, pane: Pane) -> Vec<MenuRow> {
        if pane != Pane::ShapeData {
            return Vec::new();
        }
        let selected = !self.selection().is_empty();
        let row =
            |part: &str, words: &str, enabled: bool, runs| MenuRow { enabled, ..MenuRow::new(format!("pane.menu.{part}"), words, Mark::Room, runs) };
        vec![
            // i18n: A row of the menu of the Shape Data window, which opens Custom Import.
            row("link", tl!("Link Data to Shapes..."), self.command_enabled("window.dataSelector").is_ok(), ("window.dataSelector", json!({}))),
            row(
                "define",
                tc!("ribbon", "Define Shape Data..."),
                selected && self.command_enabled("window.defineShapeData").is_ok(),
                ("window.defineShapeData", json!({})),
            ),
            row(
                "sets",
                tl!("Shape Data Sets..."),
                self.command_enabled("window.pane").is_ok(),
                ("window.pane", json!({ "pane": Pane::ShapeDataSets.word(), "shown": true })),
            ),
        ]
    }

    /// The four sides, with a check mark at the one the pane is docked at.
    fn side_rows(&self, pane: Pane) -> Vec<MenuRow> {
        let at = self.ui.panes.side_of(Window::Pane(pane));
        let row = |side: Side| {
            let words = match side {
                // i18n: A row of a pane's menu, which puts the pane at the left of the drawing.
                Side::Left => tl!("Dock at Left"),
                Side::Right => tl!("Dock at Right"),
                // i18n: A row of a pane's menu, which puts the pane above the drawing.
                Side::Top => tl!("Dock at Top"),
                Side::Bottom => tl!("Dock at Bottom"),
            };
            // The window's own command keeps the place with the person's settings.
            let runs = if pane == Pane::ExternalData && DataDock::of(side).is_some() {
                ("window.externalData", json!({ "dock": side.word() }))
            } else {
                ("window.paneDock", json!({ "pane": pane.word(), "side": side.word() }))
            };
            let name = if pane == Pane::ExternalData { format!("externaldata.menu.{}", side.word()) } else { format!("pane.menu.{}", side.word()) };
            MenuRow::new(name, words, Mark::Check(at == Some(side)), runs)
        };
        Side::ALL.into_iter().map(row).collect()
    }

    /// The spaces of other panes that it can share, a space of its own, and the moves of its space in its dock.
    fn space_rows(&self, pane: Pane) -> Vec<MenuRow> {
        let docked = |other: &Pane| *other != pane && self.ui.panes.is_docked(*other);
        let share = |other: Pane| {
            // i18n: A row of a pane's menu. {pane}: the title of another pane.
            let words = tl!("Share a space with {pane}").replace("{pane}", other.shown_title());
            let runs = ("window.paneDock", json!({ "pane": pane.word(), "with": other.word() }));
            MenuRow::new(format!("pane.menu.share.{}", other.word()), &words, Mark::Room, runs)
        };
        let mut rows: Vec<MenuRow> = Pane::ALL.into_iter().filter(docked).map(share).collect();
        let space = self.ui.panes.space_of(pane);
        let shared = space.is_some_and(|s| s.panes.len() > 1);
        let own = ("window.paneDock", json!({ "pane": pane.word() }));
        rows.push(MenuRow { enabled: shared, ..MenuRow::new("pane.menu.own".to_owned(), tl!("Take a space of its own"), Mark::Room, own) });
        let level = space.is_some_and(|s| !s.side.is_upright());
        for up in [true, false] {
            let words = match (level, up) {
                (false, true) => tl!("Move the space up"),
                (false, false) => tl!("Move the space down"),
                // i18n: A row of the menu of a pane that is docked above or below the drawing, where the panes stand side by side.
                (true, true) => tl!("Move the space left"),
                // i18n: A row of the menu of a pane that is docked above or below the drawing, where the panes stand side by side.
                (true, false) => tl!("Move the space right"),
            };
            let name = if up { "pane.menu.up" } else { "pane.menu.down" };
            let runs = ("window.paneMove", json!({ "pane": pane.word(), "up": up }));
            let enabled = self.ui.panes.neighbours(pane, up).is_some();
            rows.push(MenuRow { enabled, ..MenuRow::new(name.to_owned(), words, Mark::Room, runs) });
        }
        rows
    }

    /// Close, the last row.
    fn close_row(&self, pane: Pane) -> MenuRow {
        let (name, runs) = if pane == Pane::ExternalData {
            ("externaldata.menu.close", ("window.externalData", json!({ "shown": false })))
        } else {
            ("pane.menu.close", ("window.pane", json!({ "pane": pane.word(), "shown": false })))
        };
        MenuRow::new(name.to_owned(), tl!("Close"), Mark::Room, runs)
    }

    /// The name of a row of the menu of `pane`. The External Data window below the drawing has names of its own, and Float Window is `float` there.
    fn menu_part(&self, pane: Pane, part: &str) -> String {
        if self.is_data_window_below(pane) { format!("externaldata.menu.{part}") } else { format!("pane.menu.{part}") }
    }

    /// One row of a pane's menu, whose `label` is in the window's language. → whether it was pressed.
    pub(in crate::panes) fn pane_menu_row(&mut self, ui: &mut Ui, t: &Tokens, name: &str, label: &str, enabled: bool) -> bool {
        let row = MenuRow { enabled, ..MenuRow::new(name.to_owned(), label, Mark::None, ("", json!({}))) };
        self.marked_row(ui, t, &row)
    }

    /// One row of a menu, with its check mark. → whether it was pressed.
    fn marked_row(&mut self, ui: &mut Ui, t: &Tokens, row: &MenuRow) -> bool {
        let enabled = row.enabled;
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
        match row.mark {
            Mark::Check(on) => widgets::name_toggle(&resp, enabled, on, &row.words),
            Mark::None | Mark::Room => widgets::name_button(&resp, enabled, &row.words),
        }
        if enabled && std::mem::take(&mut self.ui.panes.focus_menu) {
            resp.request_focus();
        }
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let ink = label_colour(t, enabled);
        if row.mark == Mark::Check(true) {
            widgets::paint_tick(ui.painter(), pos2(rect.left() + 11.0, rect.center().y), 1.0, Stroke::new(1.6, ink));
        }
        let at = if row.mark == Mark::None { PLAIN_AT } else { MARKED_AT };
        let font = theme::font(size::LABEL);
        let shown = fitted(ui, &row.words, &font, rect.width() - at - 4.0);
        ui.painter().text(pos2(rect.left() + at, rect.center().y), Align2::LEFT_CENTER, &shown, font, ink);
        self.note(row.name.clone(), rect, enabled);
        tip_when_cut(resp, &shown, &row.words).clicked() && enabled
    }
}
