//! The five boxes of one window: Ruler, Grid, Guides, Page Breaks and Connection Points.
//!
//! Each window of a drawing has its own. The window in front keeps them in the fields of [`UiState`] (`show_grid` and the rest), and every other view in its parked state
//! (`parked_view.rs`). The file keeps the boxes of one window, the first: `window_settings.rs` says which and writes them.

use diacraft_engine::doc::Document;
use diacraft_engine::view::page_breaks_on;

use crate::state::UiState;
use crate::window::window_settings::{NEW_DRAWING, window_settings_of};

/// What the five boxes of a window are set to. Also which boxes a command named, each `true` for one that did ([`ViewBoxes::following`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ViewBoxes {
    pub(crate) rulers: bool,
    pub(crate) grid: bool,
    pub(crate) guides: bool,
    pub(crate) page_breaks: bool,
    pub(crate) connection_points: bool,
}

impl ViewBoxes {
    /// The boxes of a new drawing: what a drawing with no windows part shows, and no page breaks.
    pub(crate) const NEW: ViewBoxes = ViewBoxes {
        rulers: NEW_DRAWING.rulers,
        grid: NEW_DRAWING.grid,
        guides: NEW_DRAWING.guides,
        page_breaks: false,
        connection_points: NEW_DRAWING.connection_points,
    };

    /// What the drawing `doc` shows, and a new drawing's with none open.
    pub(crate) fn of_drawing(doc: Option<&Document>) -> ViewBoxes {
        let Some(doc) = doc else { return ViewBoxes::NEW };
        let shown = window_settings_of(doc);
        ViewBoxes {
            rulers: shown.rulers,
            grid: shown.grid,
            guides: shown.guides,
            page_breaks: page_breaks_on(doc),
            connection_points: shown.connection_points,
        }
    }

    /// The boxes in the window's fields.
    pub(crate) fn of(ui: &UiState) -> ViewBoxes {
        ViewBoxes {
            rulers: ui.show_rulers,
            grid: ui.show_grid,
            guides: ui.show_guides,
            page_breaks: ui.show_page_breaks,
            connection_points: ui.show_connection_points,
        }
    }

    /// Puts them in the window's fields. What hangs on a box (the selection of guides that are hidden) is for the caller to follow.
    pub(crate) fn put_in(self, ui: &mut UiState) {
        ui.show_rulers = self.rulers;
        ui.show_grid = self.grid;
        ui.show_guides = self.guides;
        ui.show_page_breaks = self.page_breaks;
        ui.show_connection_points = self.connection_points;
    }

    /// What to remember as seen while no window of the page is open: each box that the command named (`named`) is remembered as other than what the drawing shows `now`, so that the
    /// next window of the page takes it. Every other box is as it was seen last.
    pub(crate) fn kept_for_later(self, now: ViewBoxes, named: ViewBoxes) -> ViewBoxes {
        let pick = |seen: bool, now: bool, named: bool| if named { !now } else { seen };
        ViewBoxes {
            rulers: pick(self.rulers, now.rulers, named.rulers),
            grid: pick(self.grid, now.grid, named.grid),
            guides: pick(self.guides, now.guides, named.guides),
            page_breaks: pick(self.page_breaks, now.page_breaks, named.page_breaks),
            connection_points: pick(self.connection_points, now.connection_points, named.connection_points),
        }
    }

    /// These boxes of a window once a command ran: each box that the drawing shows otherwise now than `was`, or that the command named (`named`), is what the drawing shows `now`.
    pub(crate) fn following(self, was: ViewBoxes, now: ViewBoxes, named: ViewBoxes) -> ViewBoxes {
        let pick = |own: bool, was: bool, now: bool, named: bool| if named || was != now { now } else { own };
        ViewBoxes {
            rulers: pick(self.rulers, was.rulers, now.rulers, named.rulers),
            grid: pick(self.grid, was.grid, now.grid, named.grid),
            guides: pick(self.guides, was.guides, now.guides, named.guides),
            page_breaks: pick(self.page_breaks, was.page_breaks, now.page_breaks, named.page_breaks),
            connection_points: pick(self.connection_points, was.connection_points, now.connection_points, named.connection_points),
        }
    }
}
