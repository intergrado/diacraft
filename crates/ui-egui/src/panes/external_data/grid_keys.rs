//! The keyboard of the External Data window's grid (the keys are DiaCraft's own): who has it, the one stop of the
//! Tab key, what a screen reader hears there, and what the keys do.
//!
//! A press in the grid or Tab gives the grid the keyboard, and the keys that act on the drawing stand aside until a press elsewhere, Tab or Escape.
//! The keys move the current row (the focus row, and the first row until there is one) and select by the rules a press has. Enter does nothing:
//! Link to Selected Shapes writes, so it is asked for in the menu.

use std::sync::Arc;

use diacraft_engine::doc::data_sets::DataSet;
use diacraft_i18n::tn;
use egui::{Context, Event, EventFilter, Id, InputState, Key, Modifiers, Rect, Sense, Ui, WidgetInfo, vec2};

use super::grid::{self, Press, Work};
use super::{LINE_H, SHOWN_CHARS};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::inner_window::Window;

/// What one key asks of the grid.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// A move of the current row.
    Go(Step, Reach),
    /// Space: the current row joins the selection, or leaves it.
    Turn,
    All,
    /// Left or Right: the columns are scrolled.
    Across {
        right: bool,
    },
    Menu,
    /// Enter: taken, so that nothing else acts on it.
    Nothing,
}

/// Where a move goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Up,
    Down,
    First,
    Last,
    PageUp,
    PageDown,
}

/// What a move does to the selection.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    /// The row moved to is selected alone.
    Only,
    /// Shift: the run from the row it began at, in place of what was selected, or with it when `add`.
    Extend { add: bool },
    /// Ctrl: the selection stays.
    Stay,
}

impl DiacraftApp {
    /// Whether the grid has the keyboard: the keys that act on the drawing then stand aside, and typing does nothing.
    pub(crate) fn external_data_keys_held(&self) -> bool {
        let grid = &self.ui.external_data.grid;
        grid.keys && grid.drawn && self.external_data_is_here() && self.external_data_shown() && self.ui.backstage.is_none()
    }

    /// Whether the window that is drawn now, or whose keys are read, is the one the External Data window stands in: its own when it stands outside the program's window.
    pub(crate) fn external_data_is_here(&self) -> bool {
        self.is_here(Window::Pane(Pane::ExternalData))
    }

    /// Who has the keyboard: a press in the grid gives it to the grid, from a ShapeSheet too, and a press elsewhere takes it away; Tab brings it to the grid and takes it
    /// on. A menu or a dialog of the grid, and a name typed in a tab, hand it back when they close. Called when the window has been drawn.
    pub(crate) fn external_data_focus_update(&mut self, ctx: &Context) {
        let area = self.ui.external_data.grid.area.take();
        self.ui.external_data.grid.drawn = area.is_some();
        // A drop of rows on the drawing, or a name about to be typed, gave the keyboard back: the focus goes too, or the grid would take the keyboard again.
        if std::mem::take(&mut self.ui.external_data.grid.release) {
            ctx.memory_mut(|m| m.surrender_focus(focus_id()));
        }
        let was = self.ui.external_data.grid.keys;
        let (pressed, at, tab) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos(), i.key_pressed(Key::Tab)));
        if let Some(at) = at.filter(|_| pressed) {
            // A press on a popup (a menu over the window) is the popup's, whatever lies under it.
            if ctx.layer_id_at(at).is_some_and(|layer| layer.order == egui::Order::Foreground) {
                return;
            }
            let inside = area.is_some_and(|area| area.contains(at));
            self.ui.external_data.grid.keys = inside;
            if inside {
                ctx.memory_mut(|m| m.request_focus(focus_id()));
            }
        } else if self.is_modal_open() {
            // Enter is the dialog's while one is up.
            ctx.memory_mut(|m| m.surrender_focus(focus_id()));
        } else if !self.menu_open(ctx) && self.ui.external_data.rename.is_none() && !self.ui.edit.editing_text() {
            // A shape's open text box takes egui's focus back in every frame, and says nothing of who has the keyboard.
            match ctx.memory(|m| m.focused()) {
                Some(focused) => self.ui.external_data.grid.keys = focused == focus_id(),
                // What held the keyboard has closed: it is the grid's again. After Tab it is on its way to the next control.
                None if was && area.is_some() && !tab => ctx.memory_mut(|m| m.request_focus(focus_id())),
                None => {}
            }
        }
        let held = self.ui.external_data.grid.keys;
        if held && (!was || pressed) {
            self.ui.sheet.focus = false;
        }
        if held != was {
            ctx.request_repaint();
        }
    }

    /// The grid as Tab and a screen reader meet it, over `area`: one stop, after the tabs of the data sets, that says how many rows it holds and which is the current
    /// one. The arrows are its own, and Tab and Shift+Tab leave it.
    pub(super) fn external_data_focus_stop(&mut self, ui: &mut Ui, area: Rect, set: &DataSet) {
        let current = self.ui.external_data.grid.current_line.take();
        let id = focus_id();
        let resp = ui.interact(area, id, Sense::focusable_noninteractive());
        let rows = set.rows().len();
        let name: String = set.name().chars().take(SHOWN_CHARS).collect();
        let count = tn!(u64::try_from(rows).unwrap_or(u64::MAX), "{n} row", "{n} rows");
        let words = format!("{name}: {count}");
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::ListBox, true, &words));
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_size_of_set(rows);
            if let Some(line) = current {
                node.set_active_descendant(line.accesskit_id());
            }
        });
        if resp.has_focus() {
            let own = EventFilter { horizontal_arrows: true, vertical_arrows: true, ..EventFilter::default() };
            ui.memory_mut(|m| m.request_focus_with_filter(id, own));
        }
    }

    /// The grid's keys, while it has the keyboard: before the window's shortcuts and the drawing's keys. Escape gives the keyboard back to the drawing.
    pub(crate) fn run_external_data_keys(&mut self, ctx: &Context) {
        // Escape during a drag of rows cancels the drag, and the drawing's selection stays (`drag.rs`).
        if self.row_drag_escape(ctx) {
            return;
        }
        if !self.external_data_keys_held() || self.is_modal_open() || self.menu_open(ctx) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ui.external_data.grid.keys = false;
            ctx.memory_mut(|m| m.surrender_focus(focus_id()));
            ctx.request_repaint();
            return;
        }
        let asks = ctx.input_mut(take_asks);
        if asks.is_empty() {
            return;
        }
        let Some(set) = self.external_data_set_in_front() else { return };
        for ask in asks {
            self.external_data_ask(&set, ask);
            // The keys after the menu's are the menu's.
            if ask == Ask::Menu {
                break;
            }
        }
        ctx.request_repaint();
    }

    fn external_data_set_in_front(&self) -> Option<Arc<DataSet>> {
        let id = self.external_data_front()?;
        self.session.document()?.data_sets.get(id).cloned()
    }

    /// Does what a key asks of the data set in front.
    fn external_data_ask(&mut self, set: &DataSet, ask: Ask) {
        match ask {
            Ask::All => {
                if let Err(e) = self.external_data_select(Some(set.id()), None, Some(true)) {
                    self.say_failure(&e);
                }
                return;
            }
            Ask::Across { right } => return self.external_data_scroll_across(set, right),
            Ask::Nothing => return,
            Ask::Go(..) | Ask::Turn | Ask::Menu => {}
        }
        let work = self.external_data_work(set);
        // A data set with no column that shows has an empty grid.
        let lines: &[u32] = if set.columns().iter().any(|c| c.visible) { &work.ids } else { &[] };
        let focus = self.ui.external_data.grid.focus_of(set.id());
        let from = focus.and_then(|focus| lines.iter().position(|&id| id == focus)).unwrap_or(0);
        let current = lines.get(from).copied();
        match (ask, current) {
            (Ask::Menu, _) => self.external_data_menu_at_row(set, &work, current.map(|row| (from, row))),
            (Ask::Turn, Some(row)) => self.external_data_reach(set, &work, row, Press::Toggle),
            (Ask::Go(step, reach), Some(current)) => {
                let to = line_after(step, from, lines.len(), self.external_data_page(set.id()));
                if let Some(&row) = lines.get(to) {
                    self.external_data_reach(set, &work, row, press_for(reach, current));
                }
            }
            _ => {}
        }
    }

    /// Selects as `press` on `row` asks, and brings the row into view.
    fn external_data_reach(&mut self, set: &DataSet, work: &Work, row: u32, press: Press) {
        self.external_data_press(set, work, row, press);
        self.ui.external_data.grid.scroll_to = Some(grid::ScrollTo { set: set.id(), row, least: true });
    }

    /// How many lines a screenful is: the whole lines in view, one at the least.
    fn external_data_page(&self, set: u32) -> usize {
        let height = self.ui.external_data.grid.scrolled.filter(|s| s.set == set).map_or(0.0, |s| s.view.height());
        ((height / LINE_H).floor() as usize).max(1)
    }

    /// The columns are scrolled on to the next one's left edge, or back to the one before.
    fn external_data_scroll_across(&mut self, set: &DataSet, right: bool) {
        let grid = &self.ui.external_data.grid;
        let Some(shown) = grid.scrolled.filter(|s| s.set == set.id()) else { return };
        let from = grid.across.filter(|(asked, _)| *asked == set.id()).map_or(shown.offset.x, |(_, x)| x);
        let mut edges = vec![0.0];
        let mut edge = grid::LINK_W;
        for column in grid::shown_columns(set) {
            edge += column.width;
            edges.push(edge);
        }
        let end = (shown.content.x - shown.view.width()).max(0.0);
        let to = if right {
            edges.into_iter().find(|&e| e > from + 0.5).unwrap_or(end)
        } else {
            edges.into_iter().rev().find(|&e| e < from - 0.5).unwrap_or(0.0)
        };
        self.ui.external_data.grid.across = Some((set.id(), to.min(end)));
    }

    /// Shift+F10 or the Menu key: the row's menu under the current row (`line` and id), with its first live entry chosen; with no row, the menu of the blank space.
    fn external_data_menu_at_row(&mut self, set: &DataSet, work: &Work, current: Option<(usize, u32)>) {
        let Some(shown) = self.ui.external_data.grid.scrolled.filter(|s| s.set == set.id()) else { return };
        let mut at = shown.view.min + vec2(grid::LINK_W, 0.0);
        match current {
            Some((line, row)) => {
                // The keyboard's right click.
                self.external_data_reach(set, work, row, Press::Context);
                let height = shown.view.height().max(0.0);
                let bottom = (line as f32 + 1.0) * LINE_H - grid::revealed(line, shown.offset.y, height);
                at.y += bottom.clamp(0.0, height);
            }
            None => self.ui.external_data.grid.clear_selection(set.id()),
        }
        self.external_data_open_menu(set.id(), at);
        self.ui.external_data.menu_first = true;
    }
}

/// The widget that is the grid to the keyboard and to a screen reader.
fn focus_id() -> Id {
    Id::unique("external_data_grid_keys")
}

/// Takes the presses of the grid's keys out of the frame, in the order they came.
fn take_asks(input: &mut InputState) -> Vec<Ask> {
    let mut asks = Vec::new();
    input.events.retain(|event| {
        let Event::Key { key, pressed: true, modifiers, .. } = event else { return true };
        let ask = ask_of(*key, *modifiers);
        asks.extend(ask);
        ask.is_none()
    });
    asks
}

/// What a press of `key` with `modifiers` asks, if it is a key of the grid's. The modifiers are matched exactly, with Command for Ctrl on a Mac.
fn ask_of(key: Key, modifiers: Modifiers) -> Option<Ask> {
    let held = |wanted: Modifiers| modifiers.matches_exact(wanted);
    let plain = held(Modifiers::NONE);
    let step = match key {
        Key::ArrowUp => Some(Step::Up),
        Key::ArrowDown => Some(Step::Down),
        Key::Home => Some(Step::First),
        Key::End => Some(Step::Last),
        Key::PageUp => Some(Step::PageUp),
        Key::PageDown => Some(Step::PageDown),
        _ => None,
    };
    if let Some(step) = step {
        let reaches = [
            (Modifiers::NONE, Reach::Only),
            (Modifiers::SHIFT, Reach::Extend { add: false }),
            (Modifiers::COMMAND, Reach::Stay),
            (Modifiers::COMMAND | Modifiers::SHIFT, Reach::Extend { add: true }),
        ];
        return reaches.into_iter().find(|(wanted, _)| held(*wanted)).map(|(_, reach)| Ask::Go(step, reach));
    }
    match key {
        Key::Space if plain || held(Modifiers::COMMAND) => Some(Ask::Turn),
        Key::A if held(Modifiers::COMMAND) => Some(Ask::All),
        Key::ArrowLeft if plain => Some(Ask::Across { right: false }),
        Key::ArrowRight if plain => Some(Ask::Across { right: true }),
        Key::F10 if held(Modifiers::SHIFT) => Some(Ask::Menu),
        Key::Menu if plain => Some(Ask::Menu),
        Key::Enter if plain => Some(Ask::Nothing),
        _ => None,
    }
}

/// The line a move goes to from line `from` of `count`, a screenful being `page` lines.
fn line_after(step: Step, from: usize, count: usize, page: usize) -> usize {
    let last = count.saturating_sub(1);
    match step {
        Step::Up => from.saturating_sub(1),
        Step::Down => from.saturating_add(1).min(last),
        Step::First => 0,
        Step::Last => last,
        Step::PageUp => from.saturating_sub(page),
        Step::PageDown => from.saturating_add(page).min(last),
    }
}

/// What a move asks of the selection, `current` being the row it leaves.
fn press_for(reach: Reach, current: u32) -> Press {
    match reach {
        Reach::Only => Press::Only,
        Reach::Extend { add } => Press::Extend { from: current, add },
        Reach::Stay => Press::Stay,
    }
}
