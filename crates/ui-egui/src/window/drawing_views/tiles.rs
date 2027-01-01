//! The windows of the open drawings side by side, one above the other or overlapped in the drawing area (View, Window, Arrange All and Cascade).
//!
//! The window in front is drawn as the only window is, and alone takes input: it has its tile where it had the whole area. Every other tile is painted from the state its window was
//! parked with (`behind.rs`), and a press on it brings its window to the front and acts there at once (`area.rs`). **With no tiling on, nothing here runs**: `canvas.rs` asks once a frame. The tiling
//! is the window's own. No file holds it, and it ends when one window is left, when a window is made large again, or with the program.

mod area;
mod behind;
mod carry;
mod commands;
mod lend;
mod seats;
mod state;
mod strip;
mod tiling;

pub(crate) use tiling::Tiling;

use std::cmp::Reverse;

use diacraft_i18n::tn;
use egui::Rect;

use super::ViewId;
use crate::app::DiacraftApp;
use crate::canvas::grid::RULER_THICKNESS;
use crate::state::drawings::Tab;
use crate::window::page_tabs::ROW_H;

/// The width of the frame round a tile, in points. The frame of the window in front fills it, and that of another window is a thin line in it, so that no window changes its size when it
/// comes to the front.
const FRAME: f32 = 2.0;

/// The height of a strip, in points, until a finger has touched the window.
const STRIP: f32 = 23.0;

/// The least height that a window behind keeps for its page under its rulers, in points, before it goes without its page tabs. The window in front always has them.
const LEAST_PAGE: f32 = 150.0;

/// How far a window of a cascade stands from the one before it, in points, or the height of a strip where that is more: each strip shows.
const STEP: f32 = 25.0;

/// How the windows stand in the drawing area.
pub(crate) struct Tiles {
    /// `None` while the window in front fills the drawing area.
    tiling: Option<Tiling>,
    layout: Layout,
    /// The drawing area the windows share, as the last frame had it.
    room: Option<Rect>,
    /// The height of a strip in the last frame.
    strip: f32,
    /// How many windows have no tile, as the person was last told.
    told_left_out: usize,
    /// How the windows stood when one was made large, until it goes back to its place.
    large_from: Option<(Tiling, Layout)>,
}

/// Where the windows stand, and which of them lies over which.
#[derive(Debug, Default, Clone, PartialEq)]
struct Layout {
    /// The window at each place; `None` is the place that a closed window left free.
    places: Vec<Option<ViewId>>,
    /// The windows that have a tile, from the back to the front: the one in front is the last.
    seats: Vec<Seat>,
    /// Every window, from the one in front to the one longest behind.
    newest: Vec<ViewId>,
}

/// A window at its place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seat {
    tab: Tab,
    /// The whole tile, with its frame and its strip.
    rect: Rect,
}

/// The parts of a tile.
#[derive(Clone, Copy)]
struct Parts {
    /// The strip with the window's name.
    strip: Rect,
    /// What the drawing and its rulers have.
    body: Rect,
    /// The row of the page tabs, where it has one.
    foot: Option<Rect>,
}

impl Tiles {
    /// Whether the windows stand together.
    pub(crate) fn is_on(&self) -> bool {
        self.tiling.is_some()
    }

    /// The drawing area the windows share, while they stand together.
    pub(crate) fn room(&self) -> Option<Rect> {
        self.room.filter(|_| self.is_on())
    }
}

impl DiacraftApp {
    /// Where the windows of every drawing stand in `room`, or as many of them as have room, those that were in front last. They take the places from the one longest behind to the one in front, which
    /// takes the last. A window keeps its place, but a cascade is laid out anew when one that had none comes to the front.
    fn layout_in(&self, room: Rect) -> Layout {
        let tiles = &self.drawings.tiles;
        let row = self.all_tabs();
        let Some(tiling) = tiles.tiling.filter(|_| row.len() > 1) else { return Layout::default() };
        let front = self.view_in_front();
        let mut newest = row.clone();
        // What the layout saw come to the front counts first: a drawing that comes back shows a window for a moment that nobody sees.
        let seen = |tab: &Tab| tiles.layout.newest.iter().position(|view| *view == tab.view).unwrap_or(usize::MAX);
        newest.sort_by_key(|tab| (tab.view != front, seen(tab), Reverse(self.last_in_front(*tab))));
        let newest: Vec<ViewId> = newest.iter().map(|tab| tab.view).collect();
        // The places are filled from the window longest behind to the one in front, which comes last and so stands at the lower right.
        let order: Vec<ViewId> = newest.iter().rev().copied().collect();
        let mut before = tiles.layout.places.as_slice();
        if tiling == Tiling::Cascade {
            before = if before.contains(&Some(front)) { before } else { &[] };
        }
        let most = tiling.most(row.len().max(before.len()), room.size());
        let places = seats::seated(before, &order, &newest, most);
        let rects = tiling.places(places.len(), room, STEP.max(tiles.strip));
        let seat_of = |(held, rect): (&Option<ViewId>, Rect)| {
            let tab = row.iter().copied().find(|tab| Some(tab.view) == *held)?;
            Some(Seat { tab, rect })
        };
        let mut seats: Vec<Seat> = places.iter().zip(rects).filter_map(seat_of).collect();
        // Those that lay over one another go on doing so, and those that have come lie over them in the order of the places.
        let lay = |seat: &Seat| if before.is_empty() { None } else { tiles.layout.seats.iter().position(|lay| lay.tab == seat.tab) };
        seats.sort_by_key(|seat| (seat.tab.view == front, lay(seat).unwrap_or(usize::MAX)));
        Layout { places, seats, newest }
    }

    /// The parts of the tile of `seat`. **Here, and in [`DiacraftApp::drawing_part`] for the rulers, a window gets the rectangle of its drawing area.**
    fn parts_of(&self, seat: &Seat) -> Parts {
        let inner = seat.rect.shrink(FRAME);
        let (strip, body) = inner.split_top_bottom_at_y((inner.top() + self.drawings.tiles.strip).min(inner.bottom()));
        let (above, foot) = with_page_tabs(body);
        let has_rulers = self.boxes_of(seat.tab).rulers;
        let page = above.height() - if has_rulers { RULER_THICKNESS } else { 0.0 };
        let has_tabs = seat.tab.view == self.view_in_front() || page >= LEAST_PAGE;
        Parts { strip, body: if has_tabs { above } else { body }, foot: has_tabs.then_some(foot) }
    }

    /// Gives the windows their places in `room` for this frame. A closed window leaves the others where they are, and with one window left the tiling ends.
    fn seat_windows(&mut self, room: Rect) {
        let open = self.all_tabs();
        if open.len() < 2 {
            self.end_tiling();
            return;
        }
        let layout = self.layout_in(room);
        // A window that has no tile any more is hidden, and gives up the worker of its pictures.
        let hidden: Vec<Tab> = self
            .drawings
            .tiles
            .layout
            .seats
            .iter()
            .map(|seat| seat.tab)
            .filter(|tab| open.contains(tab) && !layout.seats.iter().any(|seat| seat.tab == *tab))
            .collect();
        self.rest_behind(&hidden);
        (self.drawings.tiles.layout, self.drawings.tiles.room) = (layout, Some(room));
    }

    /// Says in the status bar how many windows have no tile, once for each number. → whether it did. The frame says it and not the command, whose end takes the last notice away.
    fn tell_of_those_with_no_room(&mut self) -> bool {
        let tiles = &mut self.drawings.tiles;
        let left_out = tiles.layout.newest.len().saturating_sub(tiles.layout.seats.len().max(1));
        if left_out == std::mem::replace(&mut tiles.told_left_out, left_out) || left_out == 0 {
            return false;
        }
        // i18n: Said in the status bar when the windows of the drawings are put side by side and some do not fit.
        let words = tn!(
            left_out as u64,
            "{n} window has no room beside the others and stays in its tab.",
            "{n} windows have no room beside the others and stay in their tabs."
        );
        self.set_notice(&words);
        true
    }

    /// The window in front, whichever drawing is in the window's fields.
    fn view_in_front(&self) -> ViewId {
        let parked = self.drawings.front().and_then(|front| self.drawings.parked(front));
        parked.map_or(&self.ui.drawing_views, |parked| parked.views()).active()
    }

    /// When the window `tab` was last in front, as a count that grows: the highest for the window in front now, and 0 for one that never was.
    fn last_in_front(&self, tab: Tab) -> u64 {
        let (views, went_back) = match self.drawings.parked(tab.drawing) {
            Some(parked) => (parked.views(), parked.hidden_at()),
            None => (&self.ui.drawing_views, u64::MAX),
        };
        if views.active() == tab.view { went_back } else { views.hidden_at(tab.view) }
    }

    /// The drawing area of the program window, without the rulers of one window: what all the windows share while they stand together.
    pub(crate) fn whole_drawing_area(&self) -> Option<Rect> {
        self.drawings.tiles.room().or(self.ui.canvas_rect)
    }

    /// Ends the tiling: the window in front fills the drawing area again, and so does every other when it comes to the front.
    fn end_tiling(&mut self) {
        let room = self.drawings.tiles.room();
        self.drawings.tiles = Tiles::default();
        let tabs = self.all_tabs();
        if let Some(room) = room {
            for tab in &tabs {
                self.in_window(*tab, |app| app.ui.canvas_rect = Some(app.drawing_part(with_page_tabs(room).0)));
            }
        }
        self.rest_behind(&tabs);
    }

    /// The windows of `tabs` that are not in front are not shown: each gives up the worker of its pictures and keeps its last image, as any window that goes to the back.
    fn rest_behind(&mut self, tabs: &[Tab]) {
        let front = self.ui.drawing_views.active();
        for tab in tabs.iter().filter(|tab| tab.view != front) {
            self.in_window(*tab, |app| app.ui.pictures.rest());
        }
    }

    /// Gives each window its drawing area as the next frame will have it, so that what a command answers of the pages and their zoom is so.
    pub(super) fn give_areas(&mut self) {
        let Some(room) = self.drawings.tiles.room() else { return };
        self.seat_windows(room);
        for seat in self.drawings.tiles.layout.seats.clone() {
            let body = self.parts_of(&seat).body;
            self.in_window(seat.tab, |app| app.ui.canvas_rect = Some(app.drawing_part(body)));
        }
    }
}

impl Default for Tiles {
    fn default() -> Tiles {
        Tiles { tiling: None, layout: Layout::default(), room: None, strip: STRIP, told_left_out: 0, large_from: None }
    }
}

/// What is left of `bounds` over a row of page tabs at its foot, and the row.
fn with_page_tabs(bounds: Rect) -> (Rect, Rect) {
    bounds.split_top_bottom_at_y((bounds.bottom() - ROW_H).max(bounds.top()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/tiles/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/window/drawing_views/tiles/kani_proofs.rs"]
mod kani_proofs;
