//! The keyboard of the table of results: who has it, and what its keys do there.
//!
//! The table is one stop of Tab and F6. The arrows and the page keys move the current row, Space chooses rows, Enter shows the shape of the current row, Copy takes the
//! rows chosen and Escape gives the keyboard back to the drawing. A press outside the panel gives it back too.

use egui::{Context, Event, Id, InputState, Key, Modifiers, Order};

use crate::app::DiacraftApp;

/// How far Left and Right scroll the columns, in points.
const ACROSS: f32 = 120.0;

/// What one key asks of the table.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Go(Step, Reach),
    /// Space: the current row joins the rows chosen, or leaves them.
    Turn,
    All,
    /// Left or Right: the columns are scrolled.
    Across(i8),
    /// Enter: the shape of the current row is shown.
    Show,
    Copy,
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

/// What a move does to the rows chosen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reach {
    Only,
    /// Shift: the run from the row it began at.
    Extend,
    /// Ctrl: the choice stays.
    Stay,
}

impl DiacraftApp {
    /// Whether the table has the keyboard: the keys that act on the drawing then stand aside.
    pub(crate) fn simulation_results_keys_held(&self) -> bool {
        self.ui.simulation.results.keys && self.simulation_results_shown() && self.ui.backstage.is_none()
    }

    /// The table's stop for F6, while it is shown with results.
    pub(crate) fn simulation_results_stop(&self) -> Option<Id> {
        (self.simulation_results_shown() && self.ui.simulation.results.data.is_some()).then(grid_id)
    }

    /// A press outside the panel takes the keyboard from the table. Called when the window has been drawn.
    pub(crate) fn simulation_results_focus_update(&mut self, ctx: &Context) {
        let area = self.ui.simulation.results.area.take();
        let (pressed, at) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
        let Some(at) = at.filter(|_| pressed) else { return };
        // A press on a popup (the menu of a row) is the popup's, whatever lies under it.
        if ctx.layer_id_at(at).is_some_and(|layer| layer.order == Order::Foreground) {
            return;
        }
        if !area.is_some_and(|area| area.contains(at)) {
            ctx.memory_mut(|m| m.surrender_focus(grid_id()));
            self.ui.simulation.results.keys = false;
        }
    }

    /// The table's keys, while it has the keyboard: before the window's shortcuts and the drawing's keys.
    pub(crate) fn run_simulation_results_keys(&mut self, ctx: &Context) {
        let has_focus = ctx.memory(|m| m.has_focus(grid_id()));
        self.ui.simulation.results.keys = has_focus && self.simulation_results_shown() && !self.is_modal_open();
        if !self.simulation_results_keys_held() || self.menu_open(ctx) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.ui.simulation.results.keys = false;
            ctx.memory_mut(|m| m.surrender_focus(grid_id()));
            ctx.request_repaint();
            return;
        }
        let asks = ctx.input_mut(take_asks);
        if asks.is_empty() {
            return;
        }
        for ask in asks {
            self.ask_of_the_results(ctx, ask);
        }
        ctx.request_repaint();
    }

    fn ask_of_the_results(&mut self, ctx: &Context, ask: Ask) {
        let rows = self.ui.simulation.results.rows();
        let lines: Vec<u32> = rows.iter().filter_map(|&row| u32::try_from(row).ok()).collect();
        let selection = &mut self.ui.simulation.results.selection;
        let from = selection.focus.and_then(|focus| lines.iter().position(|&row| row == focus));
        let current = from.and_then(|at| lines.get(at)).or_else(|| lines.first()).copied();
        match ask {
            Ask::Copy => self.copy_simulation_results(ctx),
            Ask::All => selection.take(&lines),
            Ask::Across(way) => self.ui.simulation.results.across = Some(f32::from(way) * ACROSS),
            Ask::Turn => {
                if let Some(row) = current {
                    selection.toggle(row);
                }
            }
            Ask::Show => self.show_current_result(current),
            Ask::Go(step, reach) => self.move_in_the_results(&lines, step, reach),
        }
    }

    /// Moves the current row as `step` says and chooses rows as `reach` says, then brings it into view.
    fn move_in_the_results(&mut self, lines: &[u32], step: Step, reach: Reach) {
        let page = self.ui.simulation.results.lines_in_a_screenful();
        let selection = &mut self.ui.simulation.results.selection;
        let from = selection.focus.and_then(|focus| lines.iter().position(|&row| row == focus));
        // The first press on a table without a current row goes to its first row.
        let to = from.map_or(0, |from| line_after(step, from, lines.len(), page));
        let Some(&row) = lines.get(to) else { return };
        match (reach, from.and_then(|from| lines.get(from))) {
            (Reach::Extend, Some(&from)) => selection.extend_to(lines, from, row, false),
            (Reach::Stay, _) => selection.move_to(row),
            _ => selection.only(row),
        }
        self.ui.simulation.results.scroll_to = Some(to);
    }

    fn show_current_result(&mut self, current: Option<u32>) {
        let Some(row) = current.and_then(|row| usize::try_from(row).ok()) else { return };
        let Some(data) = self.ui.simulation.results.data.clone() else { return };
        let Some(table) = self.ui.simulation.results.front().and_then(|front| data.table(front.name)) else { return };
        self.ui.simulation.results.selection.only(u32::try_from(row).unwrap_or(u32::MAX));
        self.show_results_row(table, row);
    }
}

/// The widget that is the table to the keyboard and to a screen reader.
pub(super) fn grid_id() -> Id {
    Id::unique("simulation_results_grid")
}

/// Takes the presses of the table's keys and the clipboard's Copy out of the frame, in the order they came.
fn take_asks(input: &mut InputState) -> Vec<Ask> {
    let mut asks = Vec::new();
    input.events.retain(|event| {
        let ask = match event {
            Event::Copy => Some(Ask::Copy),
            Event::Key { key, pressed: true, modifiers, .. } => ask_of(*key, *modifiers),
            _ => None,
        };
        asks.extend(ask);
        ask.is_none()
    });
    asks
}

/// What a press of `key` with `modifiers` asks, if it is a key of the table's.
fn ask_of(key: Key, modifiers: Modifiers) -> Option<Ask> {
    let held = |wanted: Modifiers| modifiers.matches_exact(wanted);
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
        let reaches = [(Modifiers::NONE, Reach::Only), (Modifiers::SHIFT, Reach::Extend), (Modifiers::COMMAND, Reach::Stay)];
        return reaches.into_iter().find(|(wanted, _)| held(*wanted)).map(|(_, reach)| Ask::Go(step, reach));
    }
    match key {
        Key::Space if held(Modifiers::NONE) || held(Modifiers::COMMAND) => Some(Ask::Turn),
        Key::A if held(Modifiers::COMMAND) => Some(Ask::All),
        Key::ArrowLeft if held(Modifiers::NONE) => Some(Ask::Across(-1)),
        Key::ArrowRight if held(Modifiers::NONE) => Some(Ask::Across(1)),
        Key::Enter if held(Modifiers::NONE) => Some(Ask::Show),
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

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/keys/tests.rs"]
mod tests;
