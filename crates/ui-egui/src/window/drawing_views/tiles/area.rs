//! The drawing area with the windows at their places in it.

use egui::{Id, Rect, Response, Sense, Stroke, Ui, UiBuilder, pos2};

use super::behind::{Allowance, Painted};
use super::strip::{Ask, maximize_id, paint_frame, strip_height};
use super::{Seat, with_page_tabs};
use crate::app::DiacraftApp;
use crate::canvas::handle_reach;
use crate::state::drawings::WindowName;
use crate::window::drawing_views::{HIDDEN_PIXELS, ViewId};
use crate::window::theme::Tokens;
use crate::window::widgets::live_region;

/// The parts of a window that take a press in the drawing area, by the names `canvas.rs` and `edit/drags/guides.rs` give them there.
const DRAWING: &str = "canvas";
const RULERS: [&str; 3] = ["canvas.ruler.top", "canvas.ruler.left", "canvas.ruler.corner"];

impl DiacraftApp {
    /// Draws the windows at their places in `room`: those behind painted, the one in front last with all its input. Where there is no room for two, the window in front has it all, as it has
    /// with no tiling.
    pub(crate) fn tiled_canvas(&mut self, ui: &mut Ui, t: Tokens, room: Rect) {
        self.drawings.tiles.strip = strip_height(ui);
        self.seat_windows(room);
        if self.tell_of_those_with_no_room() {
            ui.ctx().request_repaint();
        }
        self.bring_the_pressed_to_the_front(ui);
        let mut behind = self.drawings.tiles.layout.seats.clone();
        let Some(front) = behind.pop().filter(|_| !behind.is_empty()) else {
            let (above, foot) = with_page_tabs(room);
            self.page_tabs_in_front(ui, &t, foot, self.ui.drawing_views.active());
            return self.front_canvas(ui, t, above);
        };
        self.keep_shapes_in_their_tile(ui.ctx());
        self.note_documents();
        let names = self.window_names();
        let name_of = |seat: &Seat| names.iter().find(|window| window.tab == seat.tab);
        // On the web each picture is drawn on the window's own thread: one tile asks in a frame.
        let (pixels, mut asks) = (HIDDEN_PIXELS as f32 / behind.len() as f32, true);
        let mut asked = None;
        for seat in &behind {
            let Some(window) = name_of(seat) else { continue };
            let (ask, drew) = self.tile_behind(ui, &t, seat, window, Allowance { pixels, asks });
            asks &= !(drew && cfg!(target_arch = "wasm32"));
            asked = asked.or(ask.map(|ask| (seat.tab.view, ask)));
        }
        if let Some(window) = name_of(&front) {
            asked = self.tile_in_front(ui, &t, &front, window).map(|ask| (front.tab.view, ask)).or(asked);
        }
        match asked {
            Some((view, Ask::Front)) => self.show_view_of_row(view),
            Some((view, Ask::Alone)) => self.run_of_person("window.maximizeView", &serde_json::json!({ "view": view })),
            None => return,
        }
        ui.ctx().request_repaint();
    }

    /// A press of the main or the right button on a tile behind brings its window to the front before anything is drawn, so that the press is that window's in this very frame: it does what it
    /// does in the window in front, with that window's page, zoom and scroll.
    fn bring_the_pressed_to_the_front(&mut self, ui: &Ui) {
        if !ui.input(|i| i.pointer.primary_pressed() || i.pointer.secondary_pressed()) {
            return;
        }
        let ctx = ui.ctx().clone();
        let Some(at) = ctx.input(|i| i.pointer.interact_pos()).filter(|at| ctx.layer_id_at(*at) == Some(ui.layer_id())) else { return };
        let Some(tab) = self.tile_behind_at(at) else { return };
        // The button that makes a window large does that at once, and a handle of a panel beside the drawing area is the panel's.
        let is_the_buttons = ctx.read_response(maximize_id(tab.view)).is_some_and(|button| button.is_pointer_button_down_on());
        if self.clear_of_the_panels(ui, Rect::EVERYTHING).contains(at) && !is_the_buttons {
            self.show_view_of_row(tab.view);
            ctx.request_repaint();
        }
    }

    /// A tile whose window is not in front. → what was asked of its strip, and whether its picture was asked for.
    fn tile_behind(&mut self, ui: &mut Ui, t: &Tokens, seat: &Seat, window: &WindowName, allowance: Allowance) -> (Option<Ask>, bool) {
        let view = seat.tab.view;
        let parts = self.parts_of(seat);
        let whole = self.clear_of_the_panels(ui, seat.rect);
        ui.interact(whole, Id::unique(("tile", view)), Sense::CLICK | Sense::DRAG);
        ui.painter().rect_filled(seat.rect, 0.0, t.canvas_fill);
        let Painted { asked, area, tabs } = self.paint_window_behind(ui, t, seat.tab, &parts, allowance);
        for (page, place) in tabs {
            self.note(format!("tile.{view}.page-tab.{page}"), place, true);
        }
        if let Some(area) = area {
            self.take_bar_presses_behind(ui, (Some(seat.tab.drawing), view), parts.body, area);
        }
        let ask = self.tile_strip(ui, t, parts, window, false);
        paint_frame(ui, t, seat.rect, self.master_would_land_in(ui.ctx()) == Some(seat.tab));
        self.note(format!("tile.{view}"), seat.rect, true);
        (ask, asked)
    }

    /// The parts of a window behind take the pointer where they do in front and under the same ids, so that a press on one is that window's when it comes to the front
    /// ([`DiacraftApp::bring_the_pressed_to_the_front`]). They are no stop of the Tab key: the strip is one. → the drawing area's response, for a drag with the middle button.
    pub(super) fn take_presses_behind(&self, ui: &mut Ui, view: ViewId, bounds: Rect, area: Rect) -> Option<Response> {
        let tile = tile_ui(ui, view, bounds);
        let rulers = [
            Rect::from_min_max(pos2(area.left(), bounds.top()), pos2(area.right(), area.top())),
            Rect::from_min_max(pos2(bounds.left(), area.top()), pos2(area.left(), area.bottom())),
            Rect::from_min_max(bounds.min, area.min),
        ];
        for (name, rect) in RULERS.into_iter().zip(rulers) {
            let rect = self.clear_of_the_panels(&tile, rect);
            if rect.is_positive() {
                tile.interact(rect, tile.scope_id().with(name), Sense::CLICK | Sense::DRAG);
            }
        }
        let rect = self.clear_of_the_panels(&tile, area);
        rect.is_positive().then(|| tile.interact(rect, tile.scope_id().with(DRAWING), Sense::CLICK | Sense::DRAG))
    }

    /// The tile of the window in front, which has in it what the window alone has in the whole drawing area.
    fn tile_in_front(&mut self, ui: &mut Ui, t: &Tokens, seat: &Seat, window: &WindowName) -> Option<Ask> {
        let parts = self.parts_of(seat);
        let revision = self.session.revision();
        ui.painter().rect_filled(seat.rect, 0.0, t.canvas_fill);
        // The page tabs before the drawing, as in a window alone: shapes that are moved over a tab are the tab's.
        if let Some(foot) = parts.foot {
            self.page_tabs_in_front(ui, t, foot, seat.tab.view);
        }
        self.front_canvas(&mut tile_ui(ui, seat.tab.view, parts.body), *t, parts.body);
        if self.session.revision() != revision {
            // The other windows of the drawing were painted before this change of it.
            ui.ctx().request_repaint();
        }
        let ask = self.tile_strip(ui, t, parts, window, true);
        paint_frame(ui, t, seat.rect, true);
        self.note(format!("tile.{}", seat.tab.view), seat.rect, true);
        live_region(ui.ctx(), "tiles.front", seat.rect.min, &format!("{}{}", window.name, window.suffix));
        ask
    }

    /// The row of page tabs of the window in front, in `foot`.
    fn page_tabs_in_front(&mut self, ui: &mut Ui, t: &Tokens, foot: Rect, view: ViewId) {
        let mut row = foot_ui(ui, t, view, foot);
        self.page_tab_row(&mut row, t);
    }

    /// The part of `rect` that takes the pointer while the windows stand together: all but the reach of the handles of the panels beside the drawing area, which are drawn before it.
    pub(crate) fn clear_of_the_panels(&self, ui: &Ui, rect: Rect) -> Rect {
        let Some(room) = self.drawings.tiles.room() else { return rect };
        let reach = handle_reach(ui);
        let clear = self.clear_of_the_handles(ui, room).min;
        let right = if room.right() + 1.0 < ui.ctx().content_rect().right() { room.right() - reach } else { room.right() };
        Rect::from_min_max(pos2(rect.left().max(clear.x), rect.top().max(clear.y)), pos2(rect.right().min(right), rect.bottom()))
    }

    /// Runs a command a person asked for, and says in the status bar why it could not run.
    fn run_of_person(&mut self, id: &str, params: &serde_json::Value) {
        if let Err(error) = self.execute(id, params) {
            self.say_failure(&error);
        }
    }
}

/// The ground of the row of page tabs of the window `view`, and the `Ui` that it is drawn in, with ids as [`tile_ui`] gives them.
pub(super) fn foot_ui(ui: &mut Ui, t: &Tokens, view: ViewId, foot: Rect) -> Ui {
    ui.painter().rect_filled(foot, 0.0, t.top_bar_fill);
    ui.painter().hline(foot.x_range(), foot.top(), Stroke::new(1.0, t.separator));
    ui.new_child(UiBuilder::new().id_salt(("tile.page_tabs", view)).max_rect(foot))
}

/// The `Ui` that the window `view` is drawn in, in `body`, or that takes its presses while it is behind: its widgets have the same ids in both.
fn tile_ui(ui: &mut Ui, view: ViewId, body: Rect) -> Ui {
    ui.new_child(UiBuilder::new().id_salt(("tile", view)).max_rect(body))
}
