//! The menus of the Shapes window: **More Shapes**, the stencil title's right-click menu
//! The master's and the menu of the pane that Alt+Spacebar opens.
//!
//! **A command DiaCraft does not have yet is drawn disabled, in its place** (and -21). The menus' items answer what the person
//! chose, and the window does it after the menu is drawn.

use egui::containers::menu::MenuConfig;
use egui::{Context, CornerRadius, Painter, Popup, PopupCloseBehavior, Pos2, Rect, Response, Sense, Stroke, Ui, UiKind, UiStackInfo, pos2, vec2};

use crate::app::DiacraftApp;
use crate::stencils::tree::{self, Folder, Offered};
use crate::stencils::{AvailableStencil, Kind, StencilInfo};
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The rounding of a row of the window's lists.
pub(super) const ROUND: CornerRadius = CornerRadius::same(6);
/// How wide a menu of the window is, in points.
pub(super) const MENU_WIDTH: f32 = 220.0;
/// The height of a row.
const ROW: f32 = 24.0;
/// The room at a row's left for a check mark.
const MARK: f32 = 26.0;

/// What a row of a menu shows besides its words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// A check mark: the stencil is open.
    pub checked: bool,
    /// A chevron: the row opens a menu.
    pub opens: bool,
}

/// A row of a menu, `label`, usable or not.
pub(super) fn row(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, marks: Marks) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), if enabled { Sense::click() } else { Sense::hover() });
    paint_row(ui, t, label, enabled, marks, rect, &resp);
    resp
}

/// A row that is the same one whatever its name and its place among the rows: `key`, a folder's or a stencil's id, is what the keyboard's focus and an open submenu stay with, so that a
/// change of names, or a stencil that moves up its menu as it opens, takes neither from them.
fn kept_row(ui: &mut Ui, t: &Tokens, label: &str, marks: Marks, key: (&str, &str)) -> Response {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), ROW));
    let resp = ui.interact(rect, ui.scope_id().with(key), Sense::click());
    paint_row(ui, t, label, true, marks, rect, &resp);
    resp
}

/// A row's look and its name: the ring of the keyboard, the check mark, the words and the chevron.
fn paint_row(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, marks: Marks, rect: Rect, resp: &Response) {
    widgets::name_button(resp, enabled, label);
    paint_button_bg(ui, rect, resp, enabled, false, t, 3);
    if marks.checked {
        let c = pos2(rect.left() + MARK / 2.0, rect.center().y);
        ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0)], Stroke::new(1.5, t.accent));
        ui.painter().line_segment([c + vec2(-1.0, 3.0), c + vec2(5.0, -4.0)], Stroke::new(1.5, t.accent));
    }
    let text = rect.with_min_x(rect.left() + MARK).with_max_x(rect.right() - if marks.opens { 20.0 } else { 6.0 });
    super::single_line(ui, text, label, theme::font(size::LABEL), label_colour(t, enabled));
    if marks.opens {
        chevron_right(ui.painter(), pos2(rect.right() - 10.0, rect.center().y), 3.0, label_colour(t, enabled));
    }
    if !enabled {
        resp.clone().on_hover_text(widgets::tip(label, false));
    }
}

/// How wide a menu is: [`MENU_WIDTH`], or what a narrow window leaves.
fn menu_width(ui: &Ui) -> f32 {
    MENU_WIDTH.min((ui.ctx().content_rect().width() - 32.0).max(120.0))
}

/// The list of a submenu: as wide as a menu, no taller than a menu may be, scrolling past that and following the keyboard's focus.
fn menu_list<R>(ui: &mut Ui, rows: impl FnOnce(&mut Ui) -> R) -> egui::scroll_area::ScrollAreaOutput<R> {
    ui.set_width(menu_width(ui));
    let most = crate::ribbon::controls::submenu_height(ui.ctx().content_rect().height());
    egui::ScrollArea::vertical().max_height(most).show(ui, |ui| {
        let out = rows(ui);
        widgets::menu_scroll::follow_focus(ui);
        out
    })
}

/// A chevron pointing right with its middle at `c`, `s` points high on each side.
pub(super) fn chevron_right(painter: &Painter, c: Pos2, s: f32, colour: egui::Color32) {
    painter.line_segment([c + vec2(-s * 0.5, -s), c + vec2(s * 0.5, 0.0)], Stroke::new(1.2, colour));
    painter.line_segment([c + vec2(s * 0.5, 0.0), c + vec2(-s * 0.5, s)], Stroke::new(1.2, colour));
}

/// A thin line between groups of rows.
fn line(ui: &mut Ui, t: &Tokens) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    ui.painter().hline(r.left() + 6.0..=r.right() - 6.0, r.center().y, Stroke::new(1.0, t.separator));
}

/// Set the close behavior on the popup and on the menu config its descendant submenus inherit.
pub(super) fn more_popup(response: &Response) -> Popup<'_> {
    let behavior = PopupCloseBehavior::CloseOnClickOutside;
    let config = MenuConfig::new().close_behavior(behavior);
    Popup::menu(response).close_behavior(behavior).info(UiStackInfo::new(UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, config))
}

/// What More Shapes was asked to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MoreChoice {
    /// Show an open stencil from the minimised strip's title list.
    Show(String),
    /// Open a built-in stencil and show it.
    Open(String),
    /// Close an open built-in stencil.
    Close(String),
    /// Open Stencil: a file.
    OpenFile,
}

impl DiacraftApp {
    /// A row that does nothing yet, noted as `name`.
    fn quiet_row(&mut self, ui: &mut Ui, t: &Tokens, label: &str, name: &str, marks: Marks) {
        let resp = row(ui, t, label, false, marks);
        self.note(name, resp.rect, false);
    }

    /// Each row opens or closes its stencil, with a check mark for an open stencil.
    fn stencil_rows(&mut self, ui: &mut Ui, t: &Tokens, listed: &[Offered<'_>]) -> Option<MoreChoice> {
        let mut chosen = None;
        for s in listed {
            let resp = kept_row(ui, t, s.name, Marks { checked: s.open, opens: false }, ("stencil", s.id));
            let r = resp.rect;
            self.note(format!("shapes.more.{}", s.name), r, true);
            if s.open {
                let c = pos2(r.left() + MARK / 2.0, r.center().y);
                self.note(format!("shapes.open.{}", s.name), egui::Rect::from_center_size(c, vec2(12.0, 12.0)), true);
            }
            if resp.clicked() {
                chosen = Some(if s.open { MoreChoice::Close(s.id.to_owned()) } else { MoreChoice::Open(s.id.to_owned()) });
            }
        }
        chosen
    }

    /// The rows of the folders `folders`, each a menu of the folders inside it and then of its stencils; `depth` is how many folders down they are, which the tree keeps to
    /// [`tree::MAX_DEPTH`].
    fn folder_rows(&mut self, ui: &mut Ui, t: &Tokens, folders: &[Folder<'_>], depth: usize) -> Option<MoreChoice> {
        let mut chosen = None;
        for folder in folders {
            let resp = kept_row(ui, t, folder.name, Marks { checked: folder.has_open, opens: true }, ("folder", folder.id));
            self.note(format!("shapes.category.{}", folder.name), resp.rect, true);
            if folder.has_open {
                let mark = pos2(resp.rect.left() + MARK / 2.0, resp.rect.center().y);
                self.note(format!("shapes.categoryOpen.{}", folder.name), Rect::from_center_size(mark, vec2(12.0, 12.0)), true);
            }
            let inner = egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
                let list = menu_list(ui, |ui| {
                    let inside = if depth < tree::MAX_DEPTH { self.folder_rows(ui, t, &folder.folders, depth + 1) } else { None };
                    self.stencil_rows(ui, t, &folder.stencils).or(inside)
                });
                self.note("shapes.submenu", list.inner_rect, true);
                self.note(format!("shapes.submenuOf.{}", folder.name), list.inner_rect, true);
                list.inner
            });
            chosen = inner.and_then(|i| i.inner).or(chosen);
        }
        chosen
    }

    /// The More Shapes menu: My Shapes, the categories of DiaCraft's stencils in alphabetical order (the ones marked last after them), each a menu of its folders and
    /// stencils, then the stencil commands. It lists no stencil file and no Reset Stencil. A menu taller than the window scrolls.
    pub(super) fn more_menu(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo], available: &[AvailableStencil]) -> Option<MoreChoice> {
        let width = menu_width(ui);
        let mut chosen = None;
        widgets::menu_scroll::tall_menu(ui, t, width, |ui| chosen = self.more_rows(ui, t, stencils, available));
        chosen
    }

    /// The rows of More Shapes.
    fn more_rows(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo], available: &[AvailableStencil]) -> Option<MoreChoice> {
        let mut chosen = None;
        self.quiet_row(ui, t, "My Shapes", "shapes.moreMenu.myShapes", Marks { checked: false, opens: true });
        let tree = tree::build(stencils, available);
        // A list that names no folder (a list the app was given) shows its stencils here, in a list of its own.
        if !tree.unfiled.is_empty() {
            let most = (ui.ctx().content_rect().height() * 0.55).clamp(44.0, 440.0);
            let list = egui::ScrollArea::vertical().id_salt("stencil_choices").min_scrolled_height(0.0).max_height(most).show(ui, |ui| {
                let chosen = self.stencil_rows(ui, t, &tree.unfiled);
                widgets::menu_scroll::follow_focus(ui);
                chosen
            });
            self.note("shapes.catalogue", list.inner_rect, true);
            chosen = list.inner;
        }
        chosen = self.folder_rows(ui, t, &tree.categories, 1).or(chosen);
        line(ui, t);
        let can = self.can_pick_stencil();
        let open = row(ui, t, "Open Stencil", can, Marks::default());
        self.note("shapes.more.open", open.rect, can);
        if can && open.clicked() {
            chosen = Some(MoreChoice::OpenFile);
        }
        for (label, name) in [
            ("New Stencil (Metric)", "shapes.moreMenu.newMetric"),
            ("New Stencil (US Units)", "shapes.moreMenu.newUs"),
            ("Show Document Stencil", "shapes.moreMenu.documentStencil"),
        ] {
            self.quiet_row(ui, t, label, name, Marks::default());
        }
        chosen
    }

    /// The strip's menu behind its More Shapes icon: the open stencils, then
    /// More Shapes.
    pub(super) fn strip_menu(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo], available: &[AvailableStencil]) -> Option<MoreChoice> {
        let width = menu_width(ui);
        let mut chosen = None;
        widgets::menu_scroll::tall_menu(ui, t, width, |ui| {
            let current = self.current_stencil();
            let rows: Vec<&StencilInfo> = crate::stencils::stack::rows(stencils).collect();
            let most = (ui.ctx().content_rect().height() * 0.4).clamp(44.0, 320.0);
            egui::ScrollArea::vertical().id_salt("strip_stencils").max_height(most).show(ui, |ui| {
                for s in rows {
                    let on = current.as_deref() == Some(s.id.as_str());
                    let resp = row(ui, t, &s.name, true, Marks { checked: on, opens: false });
                    self.note(format!("shapes.stripMenu.{}", s.name), resp.rect, true);
                    if resp.clicked() {
                        chosen = Some(MoreChoice::Show(s.id.clone()));
                    }
                }
                widgets::menu_scroll::follow_focus(ui);
            });
            line(ui, t);
            chosen = self.more_rows(ui, t, stencils, available).or(chosen.take());
        });
        chosen
    }

    /// What the More Shapes menu chose.
    pub(super) fn do_more_choice(&mut self, ctx: &Context, choice: MoreChoice) {
        if matches!(choice, MoreChoice::Show(_) | MoreChoice::OpenFile) {
            Popup::close_all(ctx);
        }
        let result = match choice {
            MoreChoice::Show(id) => self.execute("window.stencil", &serde_json::json!({ "stencil": id })),
            MoreChoice::Open(id) => self
                .execute("stencil.open", &serde_json::json!({ "id": id }))
                .and_then(|_| self.execute("window.stencil", &serde_json::json!({ "stencil": id }))),
            MoreChoice::Close(id) => self.execute("stencil.close", &serde_json::json!({ "id": id })),
            MoreChoice::OpenFile => self.execute("shapes.openStencil", &serde_json::json!({})),
        };
        if let Err(e) = result {
            Popup::close_all(ctx);
            self.set_notice(&e.to_string());
        }
    }

    /// The menu of the title row of `stencil`. `place` is its place among the stencils that move, and how many there are.
    /// DiaCraft has one view of masters, so there is no View item.
    pub(super) fn title_menu(&mut self, ui: &mut Ui, t: &Tokens, stencil: &StencilInfo, place: Option<(usize, usize)>) -> Option<TitleChoice> {
        ui.set_width(MENU_WIDTH);
        let mut chosen = None;
        for (label, name) in [
            ("Edit Stencil", "shapes.titleMenu.edit"),
            ("Save", "shapes.titleMenu.save"),
            ("Save As...", "shapes.titleMenu.saveAs"),
            ("Properties...", "shapes.titleMenu.properties"),
        ] {
            self.quiet_row(ui, t, label, name, Marks::default());
        }
        line(ui, t);
        let order = row(ui, t, "Order", place.is_some(), Marks { checked: false, opens: true });
        self.note("shapes.titleMenu.order", order.rect, place.is_some());
        if let Some((at, count)) = place {
            let inner = egui::containers::menu::SubMenu::new().show(ui, &order, |ui| {
                ui.set_width(MENU_WIDTH / 1.5);
                let mut chosen = None;
                for (label, name, enabled, by) in
                    [("Move Up", "shapes.orderMenu.moveUp", at > 0, -1), ("Move Down", "shapes.orderMenu.moveDown", at + 1 < count, 1)]
                {
                    let resp = row(ui, t, label, enabled, Marks::default());
                    self.note(name, resp.rect, enabled);
                    if enabled && resp.clicked() {
                        chosen = Some(TitleChoice::Move(by));
                    }
                }
                chosen
            });
            chosen = inner.and_then(|i| i.inner);
        }
        let real = stencil.kind == Kind::Normal;
        let rows = [
            ("Reset Stencil", "shapes.titleMenu.reset", real && self.session.document().is_some(), TitleChoice::Reset),
            ("Float Window", "shapes.titleMenu.float", self.ui.stencils.pane.floating.is_none(), TitleChoice::Float),
            ("Close", "shapes.titleMenu.close", real || stencil.kind == Kind::Search, TitleChoice::Close),
        ];
        for (label, name, enabled, choice) in rows {
            let resp = row(ui, t, label, enabled, Marks::default());
            self.note(name, resp.rect, enabled);
            if enabled && resp.clicked() {
                chosen = Some(choice);
            }
        }
        chosen
    }

    /// The menu of a master's tile: `in_group` says whether it is one of the Quick Shapes of the stencil `stencil`. → `Some(true)`
    /// for Add to Quick Shapes, `Some(false)` for Remove from Quick Shapes.
    pub(super) fn master_menu(&mut self, ui: &mut Ui, t: &Tokens, in_group: bool) -> Option<bool> {
        ui.set_width(MENU_WIDTH);
        for (label, name) in [
            ("Cut", "shapes.tileMenu.cut"),
            ("Copy", "shapes.tileMenu.copy"),
            ("Paste", "shapes.tileMenu.paste"),
            ("Paste Shortcut", "shapes.tileMenu.pasteShortcut"),
        ] {
            self.quiet_row(ui, t, label, name, Marks::default());
        }
        line(ui, t);
        self.quiet_row(ui, t, "Add to My Shapes", "shapes.tileMenu.addToMyShapes", Marks { checked: false, opens: true });
        let (label, name, command, add) = if in_group {
            ("Remove from Quick Shapes", "shapes.tileMenu.remove", "stencil.remove_quick", false)
        } else {
            ("Add to Quick Shapes", "shapes.tileMenu.add", "stencil.add_quick", true)
        };
        let verdict = self.command_enabled(command);
        let resp = row(ui, t, label, verdict.is_ok(), Marks::default());
        self.note(name, resp.rect, verdict.is_ok());
        if let Err(why) = &verdict {
            resp.clone().on_hover_text(format!("{label} ({why})"));
        }
        let chosen = (verdict.is_ok() && resp.clicked()).then_some(add);
        line(ui, t);
        for (label, name, opens) in [
            ("New Master...", "shapes.tileMenu.newMaster", false),
            ("Delete Master", "shapes.tileMenu.deleteMaster", false),
            ("Rename Master", "shapes.tileMenu.renameMaster", false),
            ("Edit Master", "shapes.tileMenu.editMaster", true),
        ] {
            self.quiet_row(ui, t, label, name, Marks { checked: false, opens });
        }
        line(ui, t);
        self.quiet_row(ui, t, "Help", "shapes.tileMenu.help", Marks::default());
        chosen
    }

    /// The pane's own menu (Alt+Spacebar): Float Window, and Dock Window for a floating pane. → whether to float it.
    pub(super) fn pane_menu_rows(&mut self, ui: &mut Ui, t: &Tokens) -> Option<bool> {
        ui.set_width(MENU_WIDTH);
        let floating = self.ui.stencils.pane.floating.is_some();
        let mut chosen = None;
        for (label, name, enabled, float) in
            [("Float Window", "shapes.paneMenu.float", !floating, true), ("Dock Window", "shapes.paneMenu.dock", floating, false)]
        {
            let resp = row(ui, t, label, enabled, Marks::default());
            self.note(name, resp.rect, enabled);
            if enabled && std::mem::take(&mut self.ui.stencils.pane.focus_pane_menu) {
                resp.request_focus();
            }
            if enabled && resp.clicked() {
                chosen = Some(float);
            }
        }
        chosen
    }
}

/// What a title's menu was asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleChoice {
    /// Move the stencil by so many places (negative: up).
    Move(i64),
    Reset,
    Float,
    Close,
}
