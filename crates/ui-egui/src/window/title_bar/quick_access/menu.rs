//! The menus of the Quick Access Toolbar: the ribbon's, for the control right-clicked, the toolbar's, and the one
//! under the arrow after it.

use egui::{Align, Context, Id, LayerId, Layout, Popup, PopupAnchor, PopupCloseBehavior, PopupKind, Pos2, Rect, Response, SetOpenCommand, Ui};
use serde_json::json;

use super::entry::control;
use super::{entry_of, keys};
use crate::app::DiacraftApp;
use crate::ribbon::controls::{self, Cx};
use crate::ribbon::spec::{self, Ctl, Kind};
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The parts of the ribbon that are named like controls and are not.
const NOT_CONTROLS: [&str; 6] = ["group", "caption", "fold", "changeShape", "expand", "collapse"];

/// The menu a right click opened, and what it is about.
#[derive(Clone, Copy)]
pub(super) struct MenuOn {
    /// The toolbar's menu, not the ribbon's.
    toolbar: bool,
    /// The id of the control or button right-clicked; none where the right click met neither.
    target: Option<&'static str>,
}

impl DiacraftApp {
    /// Opens the ribbon's menu or the toolbar's for a right click of this frame, and draws the one that is open. `ribbon` is where the ribbon's panel is.
    pub(crate) fn quick_access_menus(&mut self, ui: &mut Ui, ribbon: Rect) {
        let clicked = ui.input(|i| i.pointer.secondary_clicked().then(|| i.pointer.interact_pos()).flatten());
        let opened = clicked.and_then(|at| self.menu_at(ui.ctx(), at, ribbon));
        if opened.is_some() {
            self.ui.quick_access.menu = opened;
        }
        let Some(menu) = self.ui.quick_access.menu else { return };
        let popup = Popup::new(Id::unique("quick_access_menu"), ui.ctx().clone(), PopupAnchor::PointerFixed, ui.layer_id())
            .kind(PopupKind::Menu)
            .layout(Layout::top_down_justified(Align::Min))
            .style(egui::containers::menu::menu_style)
            .gap(0.0)
            .close_behavior(PopupCloseBehavior::CloseOnClick)
            .open_memory(opened.map(|_| SetOpenCommand::Bool(true)));
        let rows: &[Ctl] = if menu.toolbar { spec::QUICK_ACCESS_MENU } else { spec::RIBBON_MENU };
        let t = Tokens::get(ui.ctx());
        if popup.show(|ui| self.quick_access_menu_rows(ui, t, rows)).is_none() {
            self.ui.quick_access.menu = None;
        }
    }

    /// The menu under the arrow after the toolbar, which the arrow opens and shuts by the pointer and by Space. A tick leaves it open.
    pub(super) fn quick_access_arrow_menu(&mut self, resp: &Response, t: Tokens) {
        if !Popup::is_id_open(&resp.ctx, Popup::default_response_id(resp)) {
            self.ui.quick_access.arrow_at = None;
        }
        let at = *self.ui.quick_access.arrow_at.get_or_insert(resp.rect);
        let shown = Popup::menu(resp)
            .anchor(at)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| self.quick_access_menu_rows(ui, t, spec::QUICK_ACCESS_ARROW_MENU));
        if let Some(shown) = shown {
            keys::menu_keys(&resp.ctx, resp.id, &shown.inner);
        }
    }

    /// The menu a right click at `at` opens, if it opens one of these two.
    fn menu_at(&self, ctx: &Context, at: Pos2, ribbon: Rect) -> Option<MenuOn> {
        // Over a row of an open menu the right click is the row's.
        if self.element_under("menu.", at).is_some() {
            return None;
        }
        // What lies over the toolbar (the tab a KeyTip shows over the page) has its own right click.
        let over = ctx.layer_id_at(at).is_some_and(|layer| layer.order != egui::Order::Background);
        if !over && self.ui.quick_access.area.is_some_and(|area| area.contains(at)) {
            let target = self.element_under("qat.", at).and_then(button_of);
            return Some(MenuOn { toolbar: true, target });
        }
        // Nor is what lies over the ribbon a part of it (a dialog, the list of a box): only its own card and the body a KeyTip shows are.
        let own = |layer: LayerId| layer.id == Id::unique(crate::ribbon::keytips::OVERLAY_ID) || self.open_fold_card(ctx) == Some(layer.id);
        if over && !ctx.layer_id_at(at).is_some_and(own) {
            return None;
        }
        let name = self.element_under("ribbon.", at);
        let mut parts = name.iter().flat_map(|name| name.split('.').skip(2));
        let part = parts.next();
        // A tile of a theme has a menu of its own.
        if part == Some("theme") {
            return None;
        }
        let target = part.filter(|part| !NOT_CONTROLS.contains(part)).and_then(|id| control(id).map(|(_, ctl)| ctl.id));
        // Outside the panel only a control of a folded group's card, or of the body a KeyTip shows, has the menu.
        let in_panel = ribbon.contains(at) && ctx.layer_id_at(at).is_none_or(|layer| layer.order == egui::Order::Background);
        (in_panel || target.is_some()).then_some(MenuOn { toolbar: false, target })
    }

    /// Draws the rows of a menu. → the ids of those that can be chosen, from the top.
    fn quick_access_menu_rows(&mut self, ui: &mut Ui, t: Tokens, rows: &[Ctl]) -> Vec<Id> {
        let cx = Cx { t, tab: "ribbon" };
        let width = controls::menu_width(ui, rows, false);
        let mut ids = Vec::new();
        widgets::menu_scroll::tall_menu(ui, &cx.t, width, |ui| {
            for row in rows {
                // A row takes the next id of the menu (`menu_row` makes no other widget before its own).
                let id = ui.next_auto_id();
                controls::menu_row(self, ui, cx, row);
                if !matches!(row.kind, Kind::Heading | Kind::Separator) && controls::ctl_enabled(self, &self.quick_access_row_now(row)) {
                    ids.push(id);
                }
            }
        });
        ids
    }

    /// Whether a row of the toolbar's menus can be chosen, or `None` for any other control.
    pub(crate) fn quick_access_row_verdict(&self, ctl: &Ctl) -> Option<Result<(), String>> {
        let target = self.ui.quick_access.menu.and_then(|menu| menu.target);
        self.quick_access_verdict(ctl, target)
    }

    /// Add or Remove, as chosen in the open menu.
    pub(crate) fn quick_access_from_menu(&mut self) {
        let Some(MenuOn { toolbar, target: Some(target) }) = self.ui.quick_access.menu else { return };
        let params = if toolbar { json!({"remove": target}) } else { json!({"add": target}) };
        if let Err(e) = self.execute("window.quickAccess", &params) {
            self.say_failure(&e);
        }
    }
}

/// The id of the button drawn as `name`, if it is one of the list's.
fn button_of(name: &str) -> Option<&'static str> {
    let id = match name.strip_prefix("qat.")? {
        "Save" => "file.save",
        "Undo" => "edit.undo",
        "Redo" => "edit.redo",
        other => other,
    };
    entry_of(id).map(|entry| entry.id)
}
