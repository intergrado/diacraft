//! The row of page tabs divided between its tabs and the lower scroll bar.

use egui::{Rect, pos2};

/// The room that the divider takes between the tabs' part and the bar, and the room past the bar.
const DIVIDER: f32 = 13.0;
const PAST_BAR: f32 = 4.0;
/// The share of the row that the bar takes, and its least and most length there.
const BAR_SHARE: f32 = 0.35;
const LEAST_BAR: f32 = 96.0;
const MOST_BAR: f32 = 320.0;
/// The least the tabs' part keeps: the All menu, the button that adds a page and a tab. A row that cannot give this and the least bar has no lower bar.
const LEAST_TABS: f32 = 160.0;

/// The parts of a row of page tabs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Row {
    /// Where the tabs, the All menu and the add button stand: the row itself when it has no bar.
    pub(crate) tabs: Rect,
    /// Where the divider stands, as an `x`; `None` with no bar.
    pub(crate) divider: Option<f32>,
    /// The lower scroll bar, at the right of the row.
    pub(crate) bar: Option<Rect>,
}

impl Row {
    /// Divides `row` for a bar `thick` points high. A `thick` of no size gives the row to the tabs alone.
    pub(crate) fn split(row: Rect, thick: f32) -> Row {
        let alone = Row { tabs: row, divider: None, bar: None };
        let length = (row.width() * BAR_SHARE).clamp(LEAST_BAR, MOST_BAR);
        let tabs_end = row.right() - PAST_BAR - length - DIVIDER;
        if !thick.is_finite() || thick <= 0.0 || !tabs_end.is_finite() || tabs_end - row.left() < LEAST_TABS {
            return alone;
        }
        let top = row.center().y - thick / 2.0;
        Row {
            tabs: Rect::from_min_max(row.min, pos2(tabs_end, row.bottom())),
            divider: Some(tabs_end + DIVIDER / 2.0),
            bar: Some(Rect::from_min_max(pos2(tabs_end + DIVIDER, top), pos2(row.right() - PAST_BAR, top + thick))),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/scroll/row/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/canvas/scroll/row/kani_proofs.rs"]
mod kani_proofs;
