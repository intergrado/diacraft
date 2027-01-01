//! What the window's state says of the windows that stand together.

use egui::Rect;
use serde_json::{Value, json};

use super::Seat;
use crate::app::DiacraftApp;
use crate::window::drawing_views::ViewId;

impl DiacraftApp {
    /// How the windows stand, by its word: `tabs` while the one in front fills the drawing area.
    pub(crate) fn arrangement(&self) -> &'static str {
        self.drawings.tiles.tiling.map_or("tabs", super::Tiling::word)
    }

    /// The window's `tiles` for `window.state`: how the windows stand, each window that has a tile with its place, from the back to the front, and those that stay in their tabs.
    pub(crate) fn tiles_state(&self) -> Value {
        let seats = self.seats_for_state();
        let list: Vec<Value> = seats
            .iter()
            .map(|seat| json!({"view": seat.tab.view, "drawing": seat.tab.drawing.0.get(), "rect": corner_and_size(seat.rect)}))
            .collect();
        let is_on = self.drawings.tiles.is_on();
        let without: Vec<ViewId> =
            self.all_tabs().iter().filter(|tab| is_on && !seats.iter().any(|seat| seat.tab == **tab)).map(|tab| tab.view).collect();
        json!({"arrangement": self.arrangement(), "list": list, "inTabs": without})
    }

    /// The drawing area, with its rulers off, of the window `view` in its tile; `None` when it has none.
    pub(crate) fn tile_area(&self, view: ViewId) -> Option<Rect> {
        let seat = self.seats_for_state().into_iter().find(|seat| seat.tab.view == view)?;
        Some(self.drawing_part_with(self.parts_of(&seat).body, self.boxes_of(seat.tab).rulers))
    }

    /// The windows at their places from the back to the front as the next frame has them: one may have been opened or closed since the last.
    fn seats_for_state(&self) -> Vec<Seat> {
        self.drawings.tiles.room().map(|room| self.layout_in(room).seats).filter(|seats| seats.len() > 1).unwrap_or_default()
    }
}

/// A rectangle as the state gives one: its left upper corner, then its width and height.
fn corner_and_size(rect: Rect) -> [f32; 4] {
    [rect.left(), rect.top(), rect.width(), rect.height()]
}
