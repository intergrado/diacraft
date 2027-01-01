//! The menus of the Shapes window: **More Shapes**, the stencil title's right-click menu,
//! the master's and the menu of the pane that Alt+Spacebar or a right click on its heading opens.
//!
//! **A command DiaCraft does not have yet is drawn disabled, in its place** (and -21). The menus' items answer what the person
//! chose, and the window does it after the menu is drawn.

mod changing;
mod editing;
mod my_shapes;

use diacraft_i18n::{context_text, reason, tc, tl};
use egui::{CornerRadius, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::Side;
use crate::state::StripList;
use crate::stencils::shapes_window::DOCUMENT_STENCIL;
use crate::stencils::tree::{self, Folder, Offered};
use crate::stencils::{AvailableStencil, Kind, MasterInfo, StencilInfo};
use crate::window::inner_window::{FloatAsk, Window};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::menu_scroll::{self, Keys};
use crate::window::widgets::{self, label_colour, paint_button_bg};
pub(crate) use my_shapes::MyShapesState;
use my_shapes::{AddTo, MineChoice};

/// The rounding of a row of the window's lists.
pub(super) const ROUND: CornerRadius = CornerRadius::same(6);
/// How wide a menu of the window is, in points.
pub(super) const MENU_WIDTH: f32 = 220.0;
/// The height of a row.
const ROW: f32 = 24.0;
/// The room at a row's left for a check mark.
const MARK: f32 = 26.0;
/// The radius of the dot of a folder that holds an open stencil.
const HOLDS_DOT: f32 = 3.0;

/// What a person chose in the menu of a master's tile, or of the empty part of a gallery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MasterChoice {
    Copy,
    Cut,
    Paste,
    /// Add to Quick Shapes (`true`) or Remove from Quick Shapes.
    Quick(bool),
    /// New Master..., an empty master.
    New,
    Delete,
    Rename,
    /// Edit Master: the master window, the master's properties and its icon.
    EditShape,
    Properties,
    EditIcon,
    /// The Help pane on stencils and masters.
    Help,
    /// Add to My Shapes, into the stencil chosen.
    AddTo(AddTo),
}

/// What a row of a menu shows besides its words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// A place for a check mark, and whether it is there (the stencil is open, or on view): a row with one is a check box to a screen reader.
    pub checked: Option<bool>,
    /// A chevron: the row opens a menu.
    pub opens: bool,
    /// A dot where a check mark goes: a stencil in the folder, at any depth, is open. The row's name says so.
    pub holds: bool,
    /// The one who draws the row says why it is greyed: the row adds no words of its own.
    pub told: bool,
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
    /// Show Document Stencil: show the drawing's masters, or hide them.
    Document,
    /// New Stencil in these units (`stencil.new`).
    New(&'static str),
    /// A stencil of My Shapes, opened or closed (`menus/my_shapes.rs`).
    MyShapes(MineChoice),
}

/// What a title's menu was asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleChoice {
    /// Turn Edit Stencil on or off.
    Edit(bool),
    Save,
    SaveAs,
    /// Move the stencil by so many places (negative: up).
    Move(i64),
    Reset,
    Float,
    Close,
}

/// What the menu of the whole pane was asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaneChoice {
    Float,
    Dock,
    /// Send it out of the program's window (true) or bring it back (false).
    Outside(bool),
    /// Dock at a side.
    DockAt(Side),
    /// Turn AutoHide on or off.
    AutoHide(bool),
}

/// A row that changes a stencil: its words, its name in `ui.elements` and the command it runs.
pub(super) type Change<'a> = (&'a str, &'a str, &'a str);

/// The stencil a row changes: its id, and whether the row stands in a list that gathers masters of several stencils.
pub(super) type Changed<'a> = (&'a str, bool);

impl MoreChoice {
    /// Whether the menu stays open after the choice: a stencil's row opens or closes it and leaves More Shapes and its submenus open; Open Stencil, which asks
    /// for a file, and a title row of the strip's menu, which shows a stencil, close it.
    pub(super) fn keeps_menu(&self) -> bool {
        matches!(self, MoreChoice::Open(_) | MoreChoice::Close(_) | MoreChoice::MyShapes(_))
    }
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
            let resp = kept_row(ui, t, s.name, Marks { checked: Some(s.open), ..Marks::default() }, ("stencil", s.id));
            let r = resp.rect;
            self.note(format!("shapes.more.{}", s.name), r, true);
            if s.open {
                self.note(format!("shapes.open.{}", s.name), egui::Rect::from_center_size(mark_centre(r), vec2(12.0, 12.0)), true);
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
            let resp = kept_row(
                ui,
                t,
                context_text("template", folder.name),
                Marks { opens: true, holds: folder.holds_open, ..Marks::default() },
                ("folder", folder.id),
            );
            self.note(format!("shapes.category.{}", folder.name), resp.rect, true);
            if folder.holds_open {
                self.note(format!("shapes.holdsOpen.{}", folder.name), egui::Rect::from_center_size(mark_centre(resp.rect), vec2(12.0, 12.0)), true);
            }
            let inner = egui::containers::menu::SubMenu::new().show(ui, &resp, |ui| {
                let width = menu_width(ui);
                let list = menu_scroll::tall_menu(ui, t, width, |ui| {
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
        menu_scroll::tall_menu(ui, t, width, |ui| chosen = self.more_rows(ui, t, stencils, available));
        chosen
    }

    /// The rows of More Shapes.
    fn more_rows(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo], available: &[AvailableStencil]) -> Option<MoreChoice> {
        let mut chosen = self.my_shapes_row(ui, t).map(MoreChoice::MyShapes);
        // While the menu stays open after a choice, its rows keep the places they had when it opened: the order is taken then, and let go when it closes.
        let tree = tree::build_kept(stencils, available, self.ui.stencils.more_order.as_deref());
        if self.ui.stencils.more_order.is_none() {
            self.ui.stencils.more_order = Some(tree.order.iter().map(|id| (*id).to_owned()).collect());
        }
        // A list that names no folder (a list the app was given) shows its stencils here, in a list of its own.
        if !tree.unfiled.is_empty() {
            let most = (ui.ctx().content_rect().height() * 0.55).clamp(44.0, 440.0);
            let area = egui::ScrollArea::vertical().id_salt("stencil_choices").min_scrolled_height(0.0).max_height(most);
            let list = menu_scroll::list(ui, "stencil_choices", Keys::Menu, area, |ui| self.stencil_rows(ui, t, &tree.unfiled));
            self.note("shapes.catalogue", list.inner_rect, true);
            chosen = list.inner.or(chosen);
        }
        chosen = self.folder_rows(ui, t, &tree.categories, 1).or(chosen);
        line(ui, t);
        let can = self.can_pick_stencil();
        let open = row(ui, t, tl!("Open Stencil"), can, Marks::default());
        self.note("shapes.more.open", open.rect, can);
        if can && open.clicked() {
            chosen = Some(MoreChoice::OpenFile);
        }
        let can_make = self.command_enabled("stencil.new");
        for (label, name, units) in [
            (tc!("ribbon", "New Stencil (Metric)"), "shapes.moreMenu.newMetric", "metric"),
            (tc!("ribbon", "New Stencil (US Units)"), "shapes.moreMenu.newUs", "us"),
        ] {
            let resp = row(ui, t, label, can_make.is_ok(), Marks { told: can_make.is_err(), ..Marks::default() });
            self.note(name, resp.rect, can_make.is_ok());
            match &can_make {
                Ok(()) if resp.clicked() => chosen = Some(MoreChoice::New(units)),
                Ok(()) => {}
                Err(why) => {
                    resp.menu_tip(format!("{label} ({})", reason(why)));
                }
            }
        }
        let can = self.session.document().is_some();
        let shown = row(ui, t, tl!("Show Document Stencil"), can, Marks { checked: Some(self.document_stencil_shown()), ..Marks::default() });
        self.note("shapes.moreMenu.documentStencil", shown.rect, can);
        if can && shown.clicked() {
            chosen = Some(MoreChoice::Document);
        }
        chosen
    }

    /// The strip's menu behind its More Shapes icon: the open stencils, then
    /// More Shapes.
    pub(super) fn strip_menu(&mut self, ui: &mut Ui, t: &Tokens, stencils: &[StencilInfo], available: &[AvailableStencil]) -> Option<MoreChoice> {
        let width = menu_width(ui);
        let mut chosen = None;
        menu_scroll::tall_menu(ui, t, width, |ui| {
            let current = self.current_stencil();
            let rows: Vec<&StencilInfo> = crate::stencils::stack::rows(stencils).collect();
            let ids: Vec<String> = rows.iter().map(|s| s.id.clone()).collect();
            let most = (ui.ctx().content_rect().height() * 0.4).clamp(44.0, 320.0);
            let mut list = egui::ScrollArea::vertical().id_salt("strip_stencils").max_height(most);
            // The list is as tall as its rows when the menu opens. While the menu stays open after a choice it keeps that height, whatever its rows become, so the rows under it do
            // not move: a list that shrinks leaves its room empty, and one that grows past it scrolls to the row that is new.
            let kept = self.ui.stencils.strip_list.as_ref().map(|kept| kept.height.min(most));
            if let Some(kept) = kept {
                list = list.max_height(kept).min_scrolled_height(kept).auto_shrink([true, false]);
            }
            let seen = self.ui.stencils.strip_list.as_ref().map(|kept| kept.rows.clone());
            let shown = menu_scroll::followed(ui, "strip_stencils", list, |ui| {
                for s in rows {
                    let on = current.as_deref() == Some(s.id.as_str());
                    let resp = row(ui, t, s.shown_name(), true, Marks { checked: Some(on), ..Marks::default() });
                    self.note(format!("shapes.stripMenu.{}", s.name), resp.rect, true);
                    if resp.clicked() {
                        chosen = Some(MoreChoice::Show(s.id.clone()));
                    }
                    // A stencil opened while the menu is open has its row where the list ends, out of view when the list is full: scroll just far enough to show it, at once.
                    if seen.as_ref().is_some_and(|seen| !seen.contains(&s.id)) {
                        resp.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
                    }
                }
            });
            match &mut self.ui.stencils.strip_list {
                Some(kept) => kept.rows = ids,
                none => *none = Some(StripList { height: shown.content_size.y, rows: ids }),
            }
            line(ui, t);
            chosen = self.more_rows(ui, t, stencils, available).or(chosen.take());
        });
        chosen
    }

    /// After More Shapes or the strip's menu is drawn (`shown`: it is open): a stencil's row leaves the menu open and its rows where they are, another choice
    /// closes it, and a menu that is closed lets go of the order of its rows.
    pub(super) fn after_more_menu(&mut self, ctx: &egui::Context, shown: bool, chosen: Option<MoreChoice>) {
        if !shown {
            self.ui.stencils.more_order = None;
            self.ui.stencils.strip_list = None;
        }
        if let Some(choice) = chosen {
            if !choice.keeps_menu() {
                egui::Popup::close_all(ctx);
                self.ui.stencils.more_order = None;
                self.ui.stencils.strip_list = None;
            }
            self.do_more_choice(ctx, choice);
        }
    }

    /// What the More Shapes menu chose.
    pub(super) fn do_more_choice(&mut self, ctx: &egui::Context, choice: MoreChoice) {
        let result = match choice {
            MoreChoice::Show(id) => self.execute("window.stencil", &serde_json::json!({ "stencil": id })),
            MoreChoice::Open(id) => self
                .execute("stencil.open", &serde_json::json!({ "id": id }))
                .and_then(|_| self.execute("window.stencil", &serde_json::json!({ "stencil": id }))),
            MoreChoice::Close(id) => self.execute("stencil.close", &serde_json::json!({ "id": id })),
            MoreChoice::OpenFile => self.execute("shapes.openStencil", &serde_json::json!({})),
            MoreChoice::Document => self.execute("window.documentStencil", &serde_json::json!({})),
            MoreChoice::New(units) => self.execute("stencil.new", &serde_json::json!({ "units": units })),
            MoreChoice::MyShapes(choice) => self.choose_my_stencil(ctx, choice).map(|()| serde_json::Value::Null),
        };
        if let Err(e) = result {
            self.say_failure(&e);
        }
    }

    /// The menu of the title row of `stencil`. `place` is its place among the stencils that move, and how many there are.
    /// DiaCraft has one view of masters, so there is no View item.
    pub(super) fn title_menu(&mut self, ui: &mut Ui, t: &Tokens, stencil: &StencilInfo, place: Option<(usize, usize)>) -> Option<TitleChoice> {
        ui.set_width(MENU_WIDTH);
        let mut chosen = self.editing_rows(ui, t, stencil);
        self.quiet_row(ui, t, tl!("Properties..."), "shapes.titleMenu.properties", Marks::default());
        line(ui, t);
        // i18n: the submenu of a stencil's title that moves it up or down the list of titles.
        let order = row(ui, t, tl!("Order"), place.is_some(), Marks { opens: true, ..Marks::default() });
        self.note("shapes.titleMenu.order", order.rect, place.is_some());
        if let Some((at, count)) = place {
            let inner = egui::containers::menu::SubMenu::new().show(ui, &order, |ui| {
                ui.set_width(MENU_WIDTH / 1.5);
                let mut chosen = None;
                for (label, name, enabled, by) in
                    [(tl!("Move Up"), "shapes.orderMenu.moveUp", at > 0, -1), (tl!("Move Down"), "shapes.orderMenu.moveDown", at + 1 < count, 1)]
                {
                    let resp = row(ui, t, label, enabled, Marks::default());
                    self.note(name, resp.rect, enabled);
                    if enabled && resp.clicked() {
                        chosen = Some(TitleChoice::Move(by));
                    }
                }
                chosen
            });
            chosen = inner.and_then(|i| i.inner).or(chosen);
        }
        let real = stencil.kind == Kind::Normal;
        // The Document Stencil has no Quick Shapes of its own to take back.
        let reset = real && stencil.id != DOCUMENT_STENCIL && self.session.document().is_some();
        let rows = [
            (tl!("Reset Stencil"), "shapes.titleMenu.reset", reset, TitleChoice::Reset),
            (tl!("Float Window"), "shapes.titleMenu.float", !self.ui.panes.floats.is_floating(Window::Shapes), TitleChoice::Float),
            (tl!("Close"), "shapes.titleMenu.close", real, TitleChoice::Close),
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

    /// The menu of the title row of a stencil file that is being read: **Close** stops waiting for it. → whether it was chosen.
    pub(super) fn reading_menu(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        ui.set_width(MENU_WIDTH);
        let resp = row(ui, t, tl!("Close"), true, Marks::default());
        self.note("shapes.titleMenu.close", resp.rect, true);
        resp.clicked()
    }

    /// The menu of a master's tile: `in_group` says whether it is one of the Quick Shapes of the stencil, `shown` is the stencil on view. → what the person
    /// chose.
    pub(super) fn master_menu(&mut self, ui: &mut Ui, t: &Tokens, in_group: bool, master: &MasterInfo, shown: &str) -> Option<MasterChoice> {
        ui.set_width(MENU_WIDTH);
        let of: Changed<'_> = (master.home.as_ref().map_or(shown, |h| h.id.as_str()), master.home.is_some());
        let first = self.clipboard_rows(ui, t, of);
        line(ui, t);
        let add_to = self.add_to_row(ui, t).map(MasterChoice::AddTo);
        let (label, name, command, add) = if in_group {
            (tl!("Remove from Quick Shapes"), "shapes.tileMenu.remove", "stencil.remove_quick", false)
        } else {
            (tl!("Add to Quick Shapes"), "shapes.tileMenu.add", "stencil.add_quick", true)
        };
        let verdict = self.command_enabled(command);
        let resp = row(ui, t, label, verdict.is_ok(), Marks::default());
        self.note(name, resp.rect, verdict.is_ok());
        if let Err(why) = &verdict {
            resp.clone().menu_tip(format!("{label} ({})", reason(why)));
        }
        let quick = (verdict.is_ok() && resp.clicked()).then_some(MasterChoice::Quick(add));
        line(ui, t);
        let changed = self.master_rows(ui, t, of);
        line(ui, t);
        // The topic on stencils and masters in the Help pane.
        let help = row(ui, t, tc!("ribbon", "Help"), true, Marks::default());
        self.note("shapes.tileMenu.help", help.rect, true);
        let help = help.clicked().then_some(MasterChoice::Help);
        first.or(add_to).or(quick).or(changed).or(help)
    }

    /// Cut, Copy, Paste and Paste Shortcut.
    fn clipboard_rows(&mut self, ui: &mut Ui, t: &Tokens, of: Changed<'_>) -> Option<MasterChoice> {
        let cut = (tc!("ribbon", "Cut"), "shapes.tileMenu.cut", "master.cut");
        let cut = self.change_row(ui, t, cut, of, Marks::default()).chosen.then_some(MasterChoice::Cut);
        let can_copy = self.command_enabled("stencil.copy");
        let words = tc!("ribbon", "Copy");
        let copy = row(ui, t, words, can_copy.is_ok(), Marks::default());
        self.note("shapes.tileMenu.copy", copy.rect, can_copy.is_ok());
        if let Err(why) = &can_copy {
            copy.clone().menu_tip(format!("{words} ({})", reason(why)));
        }
        let copy = (can_copy.is_ok() && copy.clicked()).then_some(MasterChoice::Copy);
        let paste = (tc!("ribbon", "Paste"), "shapes.tileMenu.paste", "master.paste");
        let paste = self.change_row(ui, t, paste, of, Marks::default()).chosen.then_some(MasterChoice::Paste);
        self.quiet_row(ui, t, tl!("Paste Shortcut"), "shapes.tileMenu.pasteShortcut", Marks::default());
        cut.or(copy).or(paste)
    }

    /// Whether the master `master` is one of the Quick Shapes the window lists for the stencil `stencil`.
    pub(super) fn is_quick_shape(&self, stencil: &str, master: &str) -> bool {
        self.ui
            .stencils
            .list
            .as_ref()
            .and_then(|list| list.iter().find(|s| s.id == stencil && !s.is_gathered()))
            .is_some_and(|s| s.masters.iter().take(s.quick).any(|m| m.id == master))
    }

    /// The menu of the whole pane, on its heading or the arrow of its minimised strip: Alt+Space or a right click opens it.
    pub(super) fn shapes_pane_menu(&mut self, anchor: &Response, t: &Tokens) {
        let mut chosen = None;
        egui::Popup::from_response(anchor)
            .id(super::keys::pane_menu_id())
            .kind(egui::PopupKind::Menu)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .open_memory(anchor.secondary_clicked().then_some(egui::SetOpenCommand::Bool(true)))
            .show(|ui| chosen = self.pane_menu_rows(ui, t));
        let Some(chosen) = chosen else { return };
        egui::Popup::close_all(&anchor.ctx);
        match chosen {
            PaneChoice::Float => self.float_window(Window::Shapes, FloatAsk::default()),
            PaneChoice::Dock => self.dock_window(Window::Shapes),
            PaneChoice::Outside(true) => self.leave_window(Window::Shapes, FloatAsk::default()),
            PaneChoice::Outside(false) => self.ui.panes.floats.come_in(Window::Shapes),
            PaneChoice::DockAt(side) => self.dock_window_at(Window::Shapes, side),
            PaneChoice::AutoHide(on) => {
                if let Err(e) = self.pane_auto_hide_command(Window::Shapes.word(), Some(on)) {
                    self.say_failure(&e);
                }
            }
        }
    }

    /// The rows of the pane's own menu: Float Window, and for a floating pane Dock Window and the row that sends it out of the program's window or brings it back, AutoHide for a docked one, and the four sides. → what was chosen.
    fn pane_menu_rows(&mut self, ui: &mut Ui, t: &Tokens) -> Option<PaneChoice> {
        ui.set_width(MENU_WIDTH);
        let floating = self.ui.panes.floats.is_floating(Window::Shapes);
        let hides = self.hides_by_itself(Window::Shapes);
        let at = self.ui.panes.side_of(Window::Shapes);
        let checked = |on: bool| Marks { checked: Some(on), ..Marks::default() };
        let mut rows = vec![
            (tl!("Float Window"), "shapes.paneMenu.float", !floating, Marks::default(), PaneChoice::Float),
            (tl!("Dock Window"), "shapes.paneMenu.dock", floating, Marks::default(), PaneChoice::Dock),
            (tl!("AutoHide"), "shapes.dockMenu.autohide", !floating, checked(hides), PaneChoice::AutoHide(!hides)),
        ];
        if floating && self.can_leave(Window::Shapes) {
            let out = !self.ui.panes.floats.is_outside(Window::Shapes);
            let words = if out { tl!("Move Out of the Window") } else { tl!("Move Back Into the Window") };
            rows.insert(2, (words, "shapes.paneMenu.outside", true, Marks::default(), PaneChoice::Outside(out)));
        }
        for side in Side::ALL {
            let (words, name) = match side {
                Side::Left => (tl!("Dock at Left"), "shapes.dockMenu.left"),
                Side::Right => (tl!("Dock at Right"), "shapes.dockMenu.right"),
                Side::Top => (tl!("Dock at Top"), "shapes.dockMenu.top"),
                Side::Bottom => (tl!("Dock at Bottom"), "shapes.dockMenu.bottom"),
            };
            rows.push((words, name, true, checked(at == Some(side)), PaneChoice::DockAt(side)));
        }
        let mut chosen = None;
        for (label, name, enabled, marks, choice) in rows {
            let resp = row(ui, t, label, enabled, marks);
            self.note(name, resp.rect, enabled);
            if enabled && std::mem::take(&mut self.ui.stencils.pane.focus_pane_menu) {
                resp.request_focus();
            }
            if enabled && resp.clicked() {
                chosen = Some(choice);
            }
        }
        chosen
    }
}

/// The middle of the room for a row's mark.
fn mark_centre(row: Rect) -> Pos2 {
    pos2(row.left() + MARK / 2.0, row.center().y)
}

/// A row of a menu, `label`, usable or not.
pub(super) fn row(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, marks: Marks) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), if enabled { Sense::click() } else { Sense::hover() });
    // A row that is cut says its words whole in a tip. A disabled row's tip says them already.
    if paint_row(ui, t, label, enabled, marks, rect, &resp) && enabled {
        resp.clone().menu_tip(label);
    }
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

/// A row's look and its name: the ring of the keyboard, the check mark, the words and the chevron. → whether the words were cut.
fn paint_row(ui: &Ui, t: &Tokens, label: &str, enabled: bool, marks: Marks, rect: Rect, resp: &Response) -> bool {
    match marks.checked {
        Some(checked) => widgets::name_check(resp, enabled, checked, label),
        None if marks.holds => widgets::name_button(resp, enabled, &tl!("{name}, has open stencils").replace("{name}", label)),
        None => widgets::name_button(resp, enabled, label),
    }
    paint_button_bg(ui, rect, resp, enabled, false, t, 3);
    let c = mark_centre(rect);
    if marks.checked == Some(true) {
        widgets::paint_tick(ui.painter(), c, 1.0, Stroke::new(1.5, t.accent));
    } else if marks.holds {
        ui.painter().circle_filled(c, HOLDS_DOT, t.accent);
    }
    let text = rect.with_min_x(rect.left() + MARK).with_max_x(rect.right() - if marks.opens { 20.0 } else { 6.0 });
    let cut = super::single_line(ui, text, label, theme::font(size::LABEL), label_colour(t, enabled));
    if marks.opens {
        chevron_right(ui.painter(), pos2(rect.right() - 10.0, rect.center().y), 3.0, label_colour(t, enabled));
    }
    if !enabled && !marks.told {
        resp.clone().menu_tip(tl!("{name} (not available yet)").replace("{name}", label));
    }
    cut
}

/// How wide a menu is: [`MENU_WIDTH`], or what a narrow window leaves.
fn menu_width(ui: &Ui) -> f32 {
    MENU_WIDTH.min((ui.ctx().content_rect().width() - 32.0).max(120.0))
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
