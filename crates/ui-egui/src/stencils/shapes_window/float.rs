//! Where the whole Shapes window stands: docked at a side of the drawing area with a divider that sizes it, at first the left (and -25 to -27),
//! folded and open over the drawing, or floating over it. Minimised, it is the strip (`strip.rs`).
//!
//! The docked pane is an egui panel, whose size egui keeps while the strip or the floating window stands in its place, so that the pane comes
//! back as large as it was. **Above and below the drawing** the pane is wide and low: the heading, the search box, More Shapes and the titles stand at the left and the masters beside them.
//! **Floating**: a drag of the heading, or Float Window, makes the pane a window of its own over
//! the drawing, as large as it was docked; the heading moves it, its edges size it, and a double-click on the heading docks it again. The floating window is the frame
//! every window that floats has (`inner_window.rs`) and is kept whole inside the program's window.

use diacraft_i18n::tl;
use egui::{Context, Frame, Panel, Rect, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::app::DiacraftApp;
use crate::panes::{Side, inner_edge, paint_inner_edge};
use crate::stencils::metrics::{self, MIN_WIDTH, Metrics};
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The narrowest a pane above or below the drawing is laid out in two columns, in points.
const TWO_COLUMNS: f32 = 420.0;

impl DiacraftApp {
    /// The side of the drawing the pane docks at.
    pub(super) fn shapes_side(&self) -> Side {
        self.ui.panes.docks.home(Window::Shapes)
    }

    /// The pane docked at its side, `left` points from the window's edge beside the drawing, as large as the person made it.
    pub(super) fn shapes_docked(&mut self, ui: &mut Ui, t: &Tokens) {
        let side = self.shapes_side();
        let m = metrics::at(ui.ctx().pixels_per_point());
        let (name, panel) = match side {
            Side::Left => ("shapes", Panel::left("shapes")),
            Side::Right => ("shapes_right", Panel::right("shapes_right")),
            Side::Top => ("shapes_top", Panel::top("shapes_top")),
            Side::Bottom => ("shapes_bottom", Panel::bottom("shapes_bottom")),
        };
        let (first, least, most) = if side.is_upright() {
            let screen = ui.ctx().content_rect().width();
            (m.left + m.starting_width(screen), m.left + MIN_WIDTH, m.left + Metrics::widest(screen))
        } else {
            metrics::heights(ui.available_height())
        };
        widgets::give_panel_size(ui, name, self.ui.panes.docks.shapes_wanted[side.index()]);
        let panel = panel
            .resizable(true)
            .default_size(first)
            .size_range(least..=most)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let area = ui.max_rect();
                // A child lays the pane out beside the gap at the window's edge, and the panel is told it is full, or it would shrink to nothing.
                ui.set_min_size(area.size());
                let pane = match side {
                    Side::Left => area.with_min_x((area.left() + m.left).min(area.right())),
                    Side::Right => area.with_max_x((area.right() - m.left).max(area.left())),
                    Side::Top | Side::Bottom => area,
                };
                if side.is_upright() {
                    self.ui.panes.floats.note_docked(Window::Shapes, pane.size());
                }
                self.shapes_in(ui, t, &m, pane);
            });
        // i18n: The name of the handle at the edge of the Shapes window that lies at the drawing, which makes the window larger or smaller.
        widgets::name_resize_handle(ui, name, tl!("Resize the Shapes window"));
        let rect = panel.response.rect;
        paint_inner_edge(ui, t, side, rect);
        if widgets::panel_is_sized(ui, name) {
            self.ui.panes.docks.shapes_wanted[side.index()] = Some(if side.is_upright() { rect.width() } else { rect.height() });
        }
        let at = inner_edge(side, rect);
        let edge = if side.is_upright() {
            Rect::from_center_size(pos2(at, rect.center().y), vec2(4.0, rect.height()))
        } else {
            Rect::from_center_size(pos2(rect.center().x, at), vec2(rect.width(), 4.0))
        };
        self.note("shapes.resize", edge, true);
        self.ui.panes.docks.frame.handles[side.index()] = Some(at);
        self.mark_held(ui, t, Window::Shapes, rect);
    }

    /// The pane in `pane`, docked or folded and open, laid out as its side asks.
    fn shapes_in(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, pane: Rect) {
        let mut child = ui.new_child(UiBuilder::new().max_rect(pane));
        child.set_clip_rect(pane.intersect(ui.clip_rect()));
        if self.shapes_side().is_upright() || pane.width() < TWO_COLUMNS {
            self.pane_body(&mut child, t, m, pane);
        } else {
            self.pane_in_two_columns(&mut child, t, m, pane);
        }
    }

    /// The pane above or below the drawing: the heading, the search box, More Shapes and the titles at the left, and the masters or the results of a search at the right of them.
    fn pane_in_two_columns(&mut self, ui: &mut Ui, t: &Tokens, m: &Metrics, pane: Rect) {
        self.note("shapes.pane", pane, true);
        let (left, right) = pane.split_left_right_at_x(pane.left() + m.width.min(pane.width() * 0.4));
        let column = |ui: &mut Ui, rect: Rect| {
            let mut column = ui.new_child(UiBuilder::new().max_rect(rect));
            column.set_clip_rect(rect.intersect(ui.clip_rect()));
            column.spacing_mut().item_spacing.y = 0.0;
            column
        };
        let mut head = column(ui, left);
        self.pane_header(&mut head, t, m, pane);
        let width = head.available_width();
        self.stencil_filter(&mut head, t, m, width);
        if self.ui.stencils.search.is_none() {
            let stencils = self.stencil_list();
            self.more_shapes_row(&mut head, t, &stencils);
            // Choosing or closing a stencil may have changed the list in this pass.
            let stencils = self.stencil_list();
            self.title_list(&mut head, t, m, &stencils, true);
        }
        ui.painter().vline(right.left(), right.y_range(), Stroke::new(1.0, t.separator));
        let mut masters = column(ui, right);
        let width = masters.available_width();
        self.pane_masters(&mut masters, t, width);
    }

    /// The folded pane that stands open over the drawing, in `rect` (`panes/dock/unfolded.rs`).
    pub(crate) fn shapes_unfolded(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect) {
        let m = metrics::at(ui.ctx().pixels_per_point());
        self.shapes_in(ui, t, &m, rect);
        if self.ui.panes.docks.takes_keyboard.take_if(|window| *window == Window::Shapes).is_some()
            && let Some(first) = self.stops().first().map(|drawn| drawn.id)
        {
            ui.memory_mut(|m| m.request_focus(first));
        }
    }

    /// The pane floating over the drawing, in the frame every floating window has, or in a window of its own outside the program's. What a tile dragged there did is done here, in the
    /// program's window, which has the page.
    pub(super) fn shapes_floating(&mut self, ctx: &Context, t: &Tokens) {
        self.float_frame(ctx, t, Window::Shapes, |app, ui, rect| {
            if app.ui.panes.outside.here().is_some() {
                app.begin_pane(ui.ctx());
            }
            let m = metrics::at(ui.ctx().pixels_per_point());
            app.pane_body(ui, t, &m, rect);
        });
        self.run_tile_step(ctx);
    }

    /// Minimises the pane to its strip, at its side.
    pub(super) fn minimize_shapes(&mut self) {
        self.ui.shapes_collapsed = true;
        self.ui.panes.floats.dock(Window::Shapes);
        self.ui.panes.docks.shapes_hides = false;
    }
}
