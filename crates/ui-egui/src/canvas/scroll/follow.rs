//! The view follows a drag that is held near an edge of the drawing area, and goes back when Escape calls the drag off.

use egui::{Context, Vec2};

use super::bar::Dir;
use super::edge::Edge;
use super::view_bars::{scroll_axis, scroll_by};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// One frame of the edges, before anything is drawn: the view of the page on view moves toward the edge that a drag is held near, by the clock. **The view is moved before the drag is
    /// landed in this frame**, so that what is dragged stays under the pointer and snaps where the view is now.
    pub(crate) fn follow_drag_at_the_edge(&mut self, ctx: &Context) {
        if !(self.ui.edit.dragging() && self.pointer_is_down(ctx)) {
            self.ui.scroll.edge = Default::default();
            return;
        }
        let (Some(area), Some(page)) = (self.ui.canvas_rect, self.current_page()) else { return };
        let (Some(began), Some(at)) = (self.pointer_began(ctx), self.pointer_at(ctx)) else { return };
        match self.ui.scroll.edge.follow(area, began, at, self.clock.now()) {
            Edge::Clear => {}
            Edge::Wait(left) => ctx.request_repaint_after(left),
            Edge::Scroll(by) => {
                let Some(size) = self.page_settings_now(page).map(|settings| settings.size) else { return };
                let (mut view, content) = (self.view_of(page, area, size), self.scroll_content(page, size));
                let before = view;
                for (dir, points) in [(Dir::Across, by.x), (Dir::Down, by.y)] {
                    let axis = scroll_axis(content, &view, area, dir);
                    let step = axis.step(f64::from(points) / view.scale());
                    scroll_by(&mut view, dir, step);
                }
                if view != before {
                    self.ui.scroll.edge.keep(page, before);
                    self.ui.views.insert(page, view);
                }
                // The next frame is asked for while the view moves, and after the first frame past the wait, which moves it nowhere yet. Where the range ends nothing moves and none is asked for.
                if view != before || by == Vec2::ZERO {
                    ctx.request_repaint();
                }
            }
        }
    }

    /// Puts the view back as it was before the drag now called off moved it. Nothing happens for a drag that did not move it.
    pub(crate) fn put_back_the_view_of_the_drag(&mut self) {
        if let Some((page, view)) = self.ui.scroll.edge.before()
            && self.current_page() == Some(page)
        {
            self.ui.views.insert(page, view);
        }
    }
}
