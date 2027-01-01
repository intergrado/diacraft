//! The Master Explorer: the shapes of the master in front as a tree, drawn with Drawing Explorer's rows. It is open only while a
//! master's window is in front: it goes when the drawing comes to the front and comes back with the next master's window. It writes nothing: a row selects its shape through
//! the window's command, and `master.parts` is read when the revision or the document of the window in front changes, never while the pane is closed.

mod tree;

use std::collections::{HashMap, HashSet};

use diacraft_engine::{EngineError, Result, said};
use diacraft_i18n::{tc, tl};
use egui::{Align2, Context, EventFilter, Id, Key, Modifiers, Rect, Response, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::rows::{self, Glyph, Look, Place, ROW_H};
use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::{MenuAgain, opened_again};
use crate::help::ScreenTips as _;
use crate::panes::Pane;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};
use tree::{Kind, Line, Tree};

/// Why the pane cannot be opened with the drawing in front, said by its check box and to a program.
const WAITS: &str = said!("Open a master in its window first.");

/// The width of a row's menu, in points.
const MENU_WIDTH: f32 = 200.0;

/// What the window remembers of the pane.
#[derive(Default)]
pub(crate) struct MasterExplorerState {
    /// Whether the person asked for the pane, so that it comes back with the next master's window.
    wanted: bool,
    /// Whether a master's window was in front in the last frame.
    in_master: bool,
    /// The folds the person made, by the `ID` of the group, `None` for the master's own row.
    folds: HashMap<Option<u32>, bool>,
    /// Counts the folds, so that the rows are laid out again after one.
    version: u64,
    tree: Option<Tree>,
    /// The shapes selected when the groups above them were last opened.
    selected: Vec<u32>,
    /// The row menu that the Menu key, or a second right click, opens again.
    again: Option<MenuAgain>,
    /// The part whose menu the last frame drew.
    menu_of: Option<u32>,
    /// The row that is to take the keyboard, by its place among the rows.
    take_keys: Option<usize>,
    /// The last pass in which a row held the keyboard.
    keys_pass: Option<u64>,
}

/// What a row was asked to do, done when every row is drawn.
#[derive(Clone, Copy)]
enum Act {
    /// Open or fold the row whose fold is by this key.
    Toggle(Option<u32>),
    Pick(u32),
    /// Open the shape's text.
    Text(u32),
    Sheet(u32),
}

/// A row as it is drawn.
struct Shown {
    words: String,
    glyph: Glyph,
    place: Place,
    marked: bool,
    /// Its name in `ui.elements`.
    element: String,
    /// The shape it stands for.
    part: Option<u32>,
    /// The key its fold has, `None` also for the last row, which has none.
    fold: Option<u32>,
}

/// Where the rows stand in the pane this frame.
#[derive(Clone, Copy)]
struct Geometry {
    top: f32,
    stride: f32,
    left: f32,
}

impl Shown {
    /// The last row of a master with more parts than are listed.
    fn left_out() -> Shown {
        Shown {
            words: tl!("More parts than 5,000: the rest are not listed.").to_owned(),
            glyph: Glyph::None,
            place: Place { depth: 1, folder: false, open: false, strong: false },
            marked: false,
            element: "masterexplorer.more".to_owned(),
            part: None,
            fold: None,
        }
    }
}

impl DiacraftApp {
    /// Refuses `command` where it would open `pane` and the pane is not to be had now: the Master Explorer waits for a master's window.
    pub(crate) fn refuse_unready_pane(&self, pane: Pane, command: &str) -> Result<()> {
        if pane != Pane::MasterExplorer || self.ui.drawing_views.shows_a_master() {
            return Ok(());
        }
        Err(EngineError::Disabled { cmd: command.to_owned(), reason: WAITS.to_owned() })
    }

    /// Why a control that runs `window.pane` with `args` cannot open the Master Explorer now.
    pub(in crate::panes) fn pane_needs(&self, args: &str) -> std::result::Result<(), String> {
        let pane = serde_json::from_str::<Value>(args).ok().and_then(|v| v.get("pane").and_then(Value::as_str).and_then(Pane::from_name));
        match pane {
            Some(Pane::MasterExplorer) if !self.ui.drawing_views.shows_a_master() => Err(WAITS.to_owned()),
            _ => Ok(()),
        }
    }

    /// `window.pane` opened or closed `pane`: the person asked for the Master Explorer, or no longer does.
    pub(in crate::panes) fn note_pane_asked(&mut self, pane: Pane, on: bool) {
        if pane == Pane::MasterExplorer {
            self.ui.panes.master.wanted = on;
        }
    }

    /// Before the panes are drawn: the pane goes when the drawing is in front, and comes back with a master's window where the person asked for it.
    pub(in crate::panes) fn follow_master_explorer(&mut self) {
        let master = self.ui.drawing_views.shows_a_master();
        let open = self.ui.panes.is_open(Pane::MasterExplorer);
        let was = std::mem::replace(&mut self.ui.panes.master.in_master, master);
        if !master {
            self.ui.panes.master.tree = None;
            if open {
                self.ui.panes.close(Pane::MasterExplorer);
            }
        } else if open {
            self.ui.panes.master.wanted = true;
        } else if !was && self.ui.panes.master.wanted {
            self.show_pane(Pane::MasterExplorer);
        }
    }

    /// The Delete key: the selection is deleted, unless a row of the pane holds the keyboard.
    pub(crate) fn delete_by_key_unless_held(&mut self, ctx: &Context) {
        let held = self.ui.panes.master.keys_pass.is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1);
        if !held {
            self.delete_selection();
        }
    }

    pub(in crate::panes) fn master_explorer_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let Some(mut tree) = self.read_master_parts() else { return };
        self.open_groups_above_selection(&tree);
        let state = &self.ui.panes.master;
        tree.lay_out(state.version, &state.folds);
        self.close_menu_of_a_gone_part(ui.ctx(), &tree);
        for act in self.master_tree_rows(ui, t, &tree) {
            self.master_act(&tree, act);
        }
        self.ui.panes.master.tree = Some(tree);
    }

    /// The tree of the last reading, or `master.parts` read again where the revision or the document in front changed. None with no master in front.
    fn read_master_parts(&mut self) -> Option<Tree> {
        if !self.ui.drawing_views.shows_a_master() {
            return None;
        }
        let views = &self.ui.drawing_views;
        let key = (self.ui.generation, views.document_of(views.active()), self.session.revision());
        if let Some(tree) = self.ui.panes.master.tree.take()
            && tree.key == key
        {
            return Some(tree);
        }
        let answer = self.session.execute("master.parts", &json!({})).ok()?;
        let name = self.session.document().and_then(|doc| doc.pages.get(0)).map(|page| page.name.to_string()).unwrap_or_default();
        Some(Tree::of(&answer, name, key))
    }

    /// Opens the groups that hold a shape that was just selected.
    fn open_groups_above_selection(&mut self, tree: &Tree) {
        let mut marked: Vec<u32> = self.explorer_marks().into_iter().collect();
        marked.sort_unstable();
        let state = &mut self.ui.panes.master;
        if state.selected == marked {
            return;
        }
        for id in &marked {
            for above in tree.above(*id) {
                state.folds.insert(above, true);
            }
        }
        state.version = state.version.wrapping_add(1);
        state.selected = marked;
    }

    /// A part that went while its menu was open takes the menu with it.
    fn close_menu_of_a_gone_part(&mut self, ctx: &Context, tree: &Tree) {
        if let Some(part) = self.ui.panes.master.menu_of.take()
            && !tree.holds(part)
        {
            egui::Popup::close_all(ctx);
            self.ui.panes.master.again = None;
        }
    }

    /// Draws the rows in view, and takes the room the others would have. → what was asked.
    fn master_tree_rows(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree) -> Vec<Act> {
        let gap = ui.spacing().item_spacing.y;
        let geometry = Geometry { top: ui.cursor().top(), stride: ROW_H + gap, left: ui.cursor().left() };
        let total = tree.lines.len();
        let clip = ui.clip_rect();
        let row_at = |y: f32| (((y - geometry.top) / geometry.stride).max(0.0) as usize).min(total);
        let (first, last) = (row_at(clip.top()), row_at(clip.bottom()).saturating_add(1).min(total));
        let space = |ui: &mut Ui, rows: usize| {
            if rows > 0 {
                let height = rows as f32 * geometry.stride - gap;
                ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            }
        };
        let marked = self.explorer_marks();
        let mut acts = Vec::new();
        space(ui, first);
        for (at, line) in tree.lines.iter().enumerate().take(last).skip(first) {
            let shown = self.shown_row(tree, *line, &marked);
            self.master_row(ui, t, tree, (at, shown), geometry, &mut acts);
        }
        space(ui, total.saturating_sub(last));
        acts
    }

    /// What the row `line` shows.
    fn shown_row(&self, tree: &Tree, line: Line, marked: &HashSet<u32>) -> Shown {
        let folds = &self.ui.panes.master.folds;
        match line {
            Line::Root => Shown {
                words: tree.master.clone(),
                glyph: Glyph::Master,
                place: Place { depth: 0, folder: !tree.parts.is_empty(), open: tree.root_open(folds), strong: true },
                marked: false,
                element: "masterexplorer.root".to_owned(),
                part: None,
                fold: None,
            },
            Line::Part(part) => match tree.parts.get(part) {
                Some(part) => Shown {
                    words: part.name.clone(),
                    glyph: match part.kind {
                        Kind::Shape => Glyph::Shape,
                        Kind::Group => Glyph::Group,
                        Kind::Picture => Glyph::Picture,
                        Kind::Guide => Glyph::Guide,
                    },
                    place: Place { depth: part.depth, folder: part.members, open: tree.part_open(part, folds), strong: false },
                    marked: marked.contains(&part.id),
                    element: format!("masterexplorer.part.{}", part.id),
                    part: Some(part.id),
                    fold: Some(part.id),
                },
                None => Shown::left_out(),
            },
            Line::More => Shown::left_out(),
        }
    }

    /// Draws one row and reads what was done to it.
    fn master_row(&mut self, ui: &mut Ui, t: &Tokens, tree: &Tree, (at, shown): (usize, Shown), geometry: Geometry, acts: &mut Vec<Act>) {
        let key = shown.part.map_or(if at == 0 { u64::MAX } else { u64::MAX - 1 }, u64::from);
        let look = Look { words: &shown.words, glyph: shown.glyph, marked: shown.marked };
        let row = rows::draw(ui, t, Id::unique(("masterexplorer.row", key)), shown.place, &look);
        if self.ui.panes.master.take_keys == Some(at) {
            self.ui.panes.master.take_keys = None;
            row.row.request_focus();
        }
        self.note(shown.element.clone(), row.row.rect, true);
        if let Some(arrow) = &row.arrow {
            let name = shown.fold.map_or_else(|| "root".to_owned(), |id| id.to_string());
            self.note(format!("masterexplorer.toggle.{name}"), arrow.rect, true);
            if arrow.clicked() {
                acts.push(Act::Toggle(shown.fold));
            }
        }
        let response = match shown.part {
            Some(id) => row.row.clone().screen_tip(format!("Sheet.{id}")),
            None => row.row.clone(),
        };
        self.master_row_pressed(ui, &response, &shown, acts);
        if response.has_focus() {
            self.master_hold_keys(ui.ctx());
            self.master_keys(ui, tree, (at, &shown), &response, geometry, acts);
        }
        if let Some(part) = shown.part {
            self.master_row_menu(ui.ctx(), t, &response, part, acts);
        }
    }

    /// What a press on a row asks for. Enter on a shape's row selects it and opens its text.
    fn master_row_pressed(&mut self, ui: &Ui, row: &Response, shown: &Shown, acts: &mut Vec<Act>) {
        if row.secondary_clicked() && shown.part.is_some() {
            row.request_focus();
        }
        if row.clicked() {
            row.request_focus();
            if let Some(id) = shown.part {
                acts.push(Act::Pick(id));
                if ui.input(|i| i.key_pressed(Key::Enter)) {
                    acts.push(Act::Text(id));
                }
            }
        }
        if widgets::is_double_click(row) && shown.place.folder && shown.part.is_some() {
            acts.push(Act::Toggle(shown.fold));
        }
    }

    /// A row has the keyboard: the drawing's keys stand aside, as they do for Drawing Explorer.
    fn master_hold_keys(&mut self, ctx: &Context) {
        self.explorer_hold_keys(ctx);
        self.ui.panes.master.keys_pass = Some(ctx.cumulative_pass_nr());
    }

    /// The arrows, Home and End move the keyboard among the rows, Left and Right fold and open, and the Menu key opens a shape's menu.
    fn master_keys(&mut self, ui: &mut Ui, tree: &Tree, (at, shown): (usize, &Shown), row: &Response, geometry: Geometry, acts: &mut Vec<Act>) {
        let keep = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(row.id, keep));
        let pressed = |ui: &Ui, key: Key| ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let last = tree.lines.len().saturating_sub(1);
        let to = if pressed(ui, Key::ArrowUp) {
            Some(at.saturating_sub(1))
        } else if pressed(ui, Key::ArrowDown) {
            Some(at.saturating_add(1).min(last))
        } else if pressed(ui, Key::Home) {
            Some(0)
        } else if pressed(ui, Key::End) {
            Some(last)
        } else if pressed(ui, Key::ArrowLeft) {
            if shown.place.folder && shown.place.open {
                acts.push(Act::Toggle(shown.fold));
                None
            } else {
                Some(tree.line_above(at))
            }
        } else if pressed(ui, Key::ArrowRight) {
            if shown.place.folder && !shown.place.open {
                acts.push(Act::Toggle(shown.fold));
                None
            } else {
                shown.place.folder.then(|| at.saturating_add(1).min(last))
            }
        } else {
            if shown.part.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu)) {
                self.ui.panes.master.again = Some(MenuAgain { widget: row.id, at: row.rect.left_bottom(), fresh: true, after: false });
                ui.ctx().request_repaint();
            }
            None
        };
        if let Some(to) = to {
            self.ui.panes.master.take_keys = Some(to);
            let place = Rect::from_min_size(pos2(geometry.left, geometry.top + to as f32 * geometry.stride), vec2(1.0, ROW_H));
            ui.scroll_to_rect_animation(place, None, egui::style::ScrollAnimation::none());
            ui.ctx().request_repaint();
        }
    }

    /// The menu of a shape's row: Show ShapeSheet, as Drawing Explorer's rows for shapes have.
    fn master_row_menu(&mut self, ctx: &Context, t: &Tokens, row: &Response, part: u32, acts: &mut Vec<Act>) {
        let popup = egui::Popup::context_menu(row);
        let popup = opened_again(popup, row, &mut self.ui.panes.master.again);
        let mut chosen = false;
        let open = popup
            .show(|ui| {
                ui.set_width(MENU_WIDTH);
                chosen = self.sheet_button(ui, t);
            })
            .is_some();
        if open {
            self.ui.panes.master.menu_of = Some(part);
        }
        if chosen {
            acts.push(Act::Sheet(part));
            ctx.request_repaint();
        }
    }

    /// The Show ShapeSheet row of a menu. → whether it was chosen.
    fn sheet_button(&mut self, ui: &mut Ui, t: &Tokens) -> bool {
        let words = tc!("ribbon", "Show ShapeSheet");
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        widgets::name_button(&resp, true, words);
        paint_button_bg(ui, rect, &resp, true, false, t, 3);
        let at = pos2(rect.left() + 12.0, rect.center().y);
        ui.painter().text(at, Align2::LEFT_CENTER, words, theme::font(size::LABEL), label_colour(t, true));
        self.note("masterexplorer.menu.sheet", rect, true);
        let chosen = resp.clicked();
        if chosen {
            ui.close();
        }
        chosen
    }

    fn master_act(&mut self, tree: &Tree, act: Act) {
        let page = self.current_page();
        let done = match act {
            Act::Toggle(of) => {
                let state = &mut self.ui.panes.master;
                let open = match of {
                    Some(id) => tree.parts.iter().find(|part| part.id == id).is_some_and(|part| tree.part_open(part, &state.folds)),
                    None => tree.root_open(&state.folds),
                };
                state.folds.insert(of, !open);
                state.version = state.version.wrapping_add(1);
                return;
            }
            Act::Pick(id) => self.execute("window.explorerPick", &json!({"id": id, "page": page})),
            Act::Text(id) => self.execute("window.editText", &json!({ "id": id })),
            Act::Sheet(id) => self.execute("window.shapesheet", &json!({"of": "shape", "page": page, "id": id})),
        };
        if let Err(e) = done {
            self.say_failure(&e);
        }
    }
}
