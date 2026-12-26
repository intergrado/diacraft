//! The arrow keys in the menu of the toolbar's arrow. egui's own arrow keys go to the nearest widget of the whole window, which may lie under the menu (a tab of
//! the ribbon below the title bar), so while the arrow or a row has the keyboard they move among the menu's rows alone.

use egui::{Context, EventFilter, Id, Key, Memory, Modifiers};

/// The arrow keys are the menu's: egui moves no focus with them.
const KEPT: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false };

/// Moves the keyboard among `rows`, the ids of the rows that can be chosen from the top, for an arrow key of this frame. From `arrow`, which opened the menu, Down
/// goes to the first row and Up to the last.
pub(super) fn menu_keys(ctx: &Context, arrow: Id, rows: &[Id]) {
    let Some(focused) = ctx.memory(Memory::focused) else { return };
    let at = rows.iter().position(|row| *row == focused);
    if rows.is_empty() || (focused != arrow && at.is_none()) {
        return;
    }
    let (down, up) = ctx.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::ArrowDown), i.consume_key(Modifiers::NONE, Key::ArrowUp)));
    let to = match (at, down, up) {
        (None, true, _) => Some(0),
        (None, _, true) => rows.len().checked_sub(1),
        (Some(at), true, _) => Some((at + 1) % rows.len()),
        (Some(at), _, true) => Some(at.checked_sub(1).unwrap_or(rows.len().saturating_sub(1))),
        _ => None,
    };
    ctx.memory_mut(|memory| {
        // Before the focus moves: the filter is the widget's that has it.
        memory.set_focus_lock_filter(focused, KEPT);
        if let Some(row) = to.and_then(|to| rows.get(to)) {
            memory.request_focus(*row);
        }
    });
}
