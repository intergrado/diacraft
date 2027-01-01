//! The one place that says in which order the docks are drawn about the drawing, so that the corners between two of them are always the same. The docks at the left and the right have the
//! whole height between the ribbon and the status bar, and those above and below the drawing run between them. On each side stand, from the edge of the window to the drawing: the Shapes
//! window where it docks, the dock, and the strip of the folded panes.

use egui::Ui;

use super::{STRIP, Side, below_sizes, room};
use crate::app::DiacraftApp;
use crate::stencils::metrics::{LEAST_HEIGHT as SHAPES_LEAST_H, MIN_WIDTH as SHAPES_MIN_W};
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The docks at the left and the right, before everything else between the ribbon and the status bar.
    pub(crate) fn docks_beside(&mut self, ui: &mut Ui, t: Tokens) {
        self.begin_panes();
        let frame = &mut self.ui.panes.docks.frame;
        frame.outer = Some(ui.available_rect_before_wrap());
        frame.area = None;
        frame.handles = [None; 4];
        frame.shapes_crowded = false;
        frame.strips.clear();
        self.draw_sides(ui, t, [Side::Left, Side::Right]);
    }

    /// The docks above and below the drawing, across its width.
    pub(crate) fn docks_above_and_below(&mut self, ui: &mut Ui, t: Tokens) {
        self.draw_sides(ui, t, [Side::Top, Side::Bottom]);
    }

    /// Two sides that face each other.
    fn draw_sides(&mut self, ui: &mut Ui, t: Tokens, sides: [Side; 2]) {
        // A Shapes window that floats is drawn with those at the left, once in a frame.
        let shapes = self.ui.panes.side_of(Window::Shapes).unwrap_or(Side::Left);
        if sides.contains(&shapes) {
            self.ui.panes.docks.frame.shapes_crowded = self.folds_at(ui, sides, true)[2];
            self.shapes_window(ui, t);
        }
        // The Shapes window has taken what a person gave it.
        let folded = self.folds_at(ui, sides, false);
        for (side, folded) in sides.iter().zip(folded) {
            self.ui.panes.docks.frame.crowded[side.index()] = folded;
        }
        for side in sides {
            self.draw_dock(ui, &t, side);
        }
        for side in sides {
            self.draw_strip(ui, &t, side);
        }
    }

    /// Which docks of two sides that face each other fold to their strips, and whether the Shapes window does, because the room between them is too small for them and a drawing that can be
    /// used. The first of the two folds first, and the Shapes window last, while it is still to be drawn (`with_shapes`). What needs no dock at the left or above the drawing never folds: a
    /// pane at the right beside the Shapes window at the left, and one below the drawing.
    fn folds_at(&self, ui: &Ui, sides: [Side; 2], with_shapes: bool) -> [bool; 3] {
        let panes = &self.ui.panes;
        let upright = sides[0].is_upright();
        let room = if upright { ui.available_width() } else { ui.available_height() };
        let (dock, shapes, kept) =
            if upright { (room::MIN_W, SHAPES_MIN_W, room::LEAST_WIDTH) } else { (below_sizes(room).1, SHAPES_LEAST_H, room::LEAST_HEIGHT) };
        let stands = |side: Side| if panes.spaces.iter().any(|s| s.side == side && !s.hides) { dock } else { 0.0 };
        let hides = sides.iter().filter(|side| panes.spaces.iter().any(|s| s.side == **side && s.hides)).count();
        let shapes_side = panes.side_of(Window::Shapes).filter(|side| sides.contains(side));
        let shapes_stand = with_shapes && shapes_side.is_some() && !self.ui.shapes_collapsed && !panes.docks.shapes_hides;
        let least = [stands(sides[0]), stands(sides[1]), if shapes_stand { shapes } else { 0.0 }];
        if least[0] == 0.0 && shapes_side.is_none_or(|side| side == Side::Left) {
            return [false; 3];
        }
        room::folds(room, kept + hides as f32 * STRIP, least)
    }

    /// Docks `window` at `side`, in a space of its own at the end of the dock there, wherever it was. It hides by itself no more.
    pub(crate) fn dock_window_at(&mut self, window: Window, side: Side) {
        self.ui.panes.floats.dock(window);
        match window {
            Window::Pane(pane) => self.ui.panes.dock_alone(pane, side),
            Window::Shapes => {
                self.ui.shapes_collapsed = false;
                self.ui.panes.docks.shapes_hides = false;
                self.ui.panes.docks.note_home(window, side);
            }
        }
    }
}
