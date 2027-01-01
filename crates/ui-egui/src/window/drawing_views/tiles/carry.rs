//! What is dragged from one tile over another: a master lands in the drawing of the tile it is let go on, and shapes stay in their own.

use egui::{Context, CursorIcon, Order, Pos2, Rect};

use crate::app::DiacraftApp;
use crate::state::drawings::Tab;

impl DiacraftApp {
    /// The window that is not in front whose tile shows at `at`. `None` over the tile in front, over a pane that floats there, and while no windows stand together.
    pub(crate) fn tile_behind_at(&self, at: Pos2) -> Option<Tab> {
        if !self.drawings.tiles.is_on() || self.ui.panes.covers(at) {
            return None;
        }
        let seat = self.drawings.tiles.layout.seats.iter().rfind(|seat| seat.rect.contains(at))?;
        (seat.tab.view != self.ui.drawing_views.active()).then_some(seat.tab)
    }

    /// What the tile that shows at `at` has there, by the name of the area for the help. `None` where no tile is.
    pub(crate) fn tile_part_at(&self, at: Pos2) -> Option<&'static str> {
        if !self.drawings.tiles.is_on() {
            return None;
        }
        let parts = self.parts_of(self.drawings.tiles.layout.seats.iter().rfind(|seat| seat.rect.contains(at))?);
        let has = |part: Rect| part.contains(at);
        Some(if parts.foot.is_some_and(has) {
            "page_tabs"
        } else if has(parts.body) {
            "canvas"
        } else {
            "tiles"
        })
    }

    /// A finger that comes down on the drawing in another tile brings its window to the front before anybody reads the finger, so that what it does it does there. A finger on a strip is a press
    /// on it.
    pub(crate) fn bring_the_touched_to_the_front(&mut self, ctx: &Context, at: Pos2) {
        let Some(tab) = self.tile_behind_at(at) else { return };
        let covered = self.presenting() || self.is_modal_open() || self.ui.backstage.is_some();
        if covered || ctx.layer_id_at(at).is_some_and(|layer| layer.order != Order::Background) {
            return;
        }
        let area = self.in_window(tab, |app| app.ui.canvas_rect).flatten();
        let Some(area) = area.filter(|area| area.contains(at)) else { return };
        self.show_view_of_row(tab.view);
        if self.ui.drawing_views.active() == tab.view {
            self.ui.touch.canvas_drawn(area, ctx.cumulative_pass_nr());
        }
    }

    /// Shapes that are moved over another tile cannot land there: the pointer says so, and let go there they stay where they were. Runs before the drawing in front reads the pointer.
    pub(super) fn keep_shapes_in_their_tile(&mut self, ctx: &Context) {
        let Some(at) = ctx.input(|i| i.pointer.latest_pos()) else { return };
        if !self.is_moving_shapes(Some(at)) || self.tile_behind_at(at).is_none() {
            return;
        }
        ctx.set_cursor_icon(CursorIcon::NoDrop);
        if !ctx.input(|i| i.pointer.primary_down()) {
            self.ui.edit.call_off_drag();
        }
    }
}
