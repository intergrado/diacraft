//! The tabs of the row, one for each window of each drawing, and what a step along them or a close of one does.

use super::id::DrawingId;
use super::order::Order;
use crate::window::drawing_views::{ViewId, ring_step};

/// One tab of the row: one window of one drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tab {
    pub(crate) drawing: DrawingId,
    pub(crate) view: ViewId,
}

/// What the close keys and the cross of a tab close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Close {
    /// The window of the tab: the drawing has other windows.
    Window,
    /// The drawing: the window of the tab is its last.
    Drawing,
}

/// The row of tabs: the drawings as `order` holds them, the windows of one drawing together in the order `windows` gives them.
/// Windows of a drawing that `order` does not hold are left out.
pub(crate) fn tabs(order: &Order, windows: &[Tab]) -> Vec<Tab> {
    order.ids().iter().flat_map(|drawing| windows.iter().copied().filter(move |window| window.drawing == *drawing)).collect()
}

/// The tab after (`forward`) or before the tab `at`, going round the ends. `None` when `at` is not in the row.
pub(crate) fn step(tabs: &[Tab], at: Tab, forward: bool) -> Option<Tab> {
    let at = tabs.iter().position(|tab| *tab == at)?;
    tabs.get(ring_step(tabs.len(), at, forward)).copied()
}

/// What closing the window of a drawing with `windows_of_drawing` windows closes. Master windows are not windows of a drawing, so
/// the caller leaves them out of the count.
pub(crate) fn close_step(windows_of_drawing: usize) -> Close {
    if windows_of_drawing > 1 { Close::Window } else { Close::Drawing }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/tab/tests.rs"]
mod tests;
