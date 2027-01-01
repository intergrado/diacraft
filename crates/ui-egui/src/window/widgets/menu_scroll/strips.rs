//! The strips of one list that scrolls: which edge has rows past it, how the pointer scrolls the list by them, and how they look.

use egui::{Context, Id, Rect, ScrollArea, Shape, Stroke, Ui, pos2, vec2};

use super::edge::Edge;
use super::presses::{Drawn, StripPresses, frame_of};

/// How tall a strip is, in points.
pub(super) const HEIGHT: f32 = 16.0;

/// How far a pointer resting on a strip scrolls the list in a second, in points: twenty rows of a menu.
const SPEED: f32 = 480.0;

/// What a list knows of itself from one frame to the next.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Strips {
    /// The rows are taller than the list's view.
    pub(super) overflow: bool,
    up: bool,
    down: bool,
    /// The offset to take as the next frame is drawn.
    jump: Option<f32>,
    /// A key asked for this end of the list: the row there takes the focus once it is drawn.
    pub(super) land: Option<Edge>,
    /// A row of a list laid out in view that takes the focus once it is drawn.
    pub(super) pending_row: Option<usize>,
}

/// A list as a frame drew it.
pub(super) struct Shown {
    /// Where the rows are seen.
    pub(super) view: Rect,
    /// The bands kept above and below the view, when the list goes on.
    pub(super) bands: [Option<Rect>; 2],
    /// The height of the rows, and how far they are scrolled.
    pub(super) content: f32,
    pub(super) offset: f32,
    /// The height the bands took from the view.
    pub(super) taken: f32,
}

impl Strips {
    pub(super) fn load(ctx: &Context, id: Id) -> Strips {
        ctx.data(|d| d.get_temp(id)).unwrap_or_default()
    }

    /// The height the two bands and the gaps beside them take.
    pub(super) fn room(ui: &Ui) -> f32 {
        2.0 * (HEIGHT + ui.spacing().item_spacing.y)
    }

    /// `area` scrolled to where a strip or a key asked, if one did.
    pub(super) fn prepare(&mut self, area: ScrollArea) -> ScrollArea {
        match self.jump.take() {
            Some(offset) => area.vertical_scroll_offset(offset),
            None => area,
        }
    }

    /// The band above or below a list that goes on. It is there, empty, also while no row is past that edge, so that no row moves when an arrow comes or goes.
    pub(super) fn band(&self, ui: &mut Ui) -> Option<Rect> {
        self.overflow.then(|| ui.allocate_space(vec2(0.0, HEIGHT)).1)
    }

    /// Draws the arrows in the bands of the edges that have rows past them, scrolls by the pointer on them, and keeps for the next frame which edges those are.
    pub(super) fn finish(mut self, ui: &Ui, id: Id, shown: Shown) {
        let height = shown.view.height();
        let max = (shown.content - height).max(0.0);
        let offset = shown.offset.clamp(0.0, max);
        // A key asked for an end of the list: its offset is known now that the rows have their height. An offset past the end would lay the rows out far off the screen.
        if let Some(end) = self.land {
            self.jump = Some(if end == Edge::Top { 0.0 } else { max });
        }
        let step = SPEED * ui.input(|i| i.stable_dt).min(0.1);
        let mut moved = 0.0;
        for (edge, band, arrow, towards) in [(Edge::Top, shown.bands[0], self.up, -1.0), (Edge::Bottom, shown.bands[1], self.down, 1.0)] {
            let Some(band) = band.filter(|_| arrow) else { continue };
            let rect = Rect::from_x_y_ranges(shown.view.x_range(), band.y_range());
            let over = ui.rect_contains_pointer(rect) && ui.ctx().dragged_id().is_none();
            paint(ui, rect, edge, over);
            let (window, layer, frame) = (ui.ctx().viewport_id(), ui.layer_id(), frame_of(ui.ctx()));
            let pressed = StripPresses::with(ui.ctx(), |p| {
                p.drew(Drawn { window, list: id, edge, layer, rect, frame });
                p.take(id, edge)
            })
            .unwrap_or(false);
            if pressed {
                moved += towards * height;
            } else if over {
                moved += towards * step;
            }
        }
        if moved != 0.0 {
            self.jump = Some((offset + moved).clamp(0.0, max));
        }
        let next = self.jump.unwrap_or(offset);
        // Whether the rows would be cut also with the bands' room given back to them.
        let overflow = shown.content > height + shown.taken + 0.5;
        let (up, down) = (overflow && next > 0.5, overflow && next < max - 0.5);
        if (overflow, up, down) != (self.overflow, self.up, self.down) || self.jump.is_some() {
            ui.ctx().request_repaint();
        }
        (self.overflow, self.up, self.down) = (overflow, up, down);
        ui.data_mut(|d| d.insert_temp(id, self));
    }
}

/// The strip: the menu's own fill, a line where it meets the rows, and an arrow that points the way the rows go on. The theme's visuals hold the menu's colours.
fn paint(ui: &Ui, rect: Rect, edge: Edge, over: bool) {
    let (painter, visuals) = (ui.painter(), ui.visuals());
    painter.rect_filled(rect, 0.0, if over { visuals.widgets.hovered.weak_bg_fill } else { visuals.window_fill });
    let (seam, point) = match edge {
        Edge::Top => (rect.bottom() - 0.5, -1.0),
        Edge::Bottom => (rect.top() + 0.5, 1.0),
    };
    painter.hline(rect.x_range(), seam, Stroke::new(1.0, visuals.window_stroke.color));
    let c = rect.center();
    let tip = pos2(c.x, c.y + point * 2.5);
    let back = c.y - point * 2.5;
    painter.add(Shape::convex_polygon(vec![tip, pos2(c.x - 5.0, back), pos2(c.x + 5.0, back)], visuals.text_color(), Stroke::NONE));
}
