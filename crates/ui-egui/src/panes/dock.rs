//! The docks at the four sides of the drawing. A dock is a row of spaces: from the top down beside the drawing, and from the left above and below it. The borders between
//! the spaces are in `border.rs`, the order in which everything about the drawing is drawn in `around.rs`, a title that is held in `title_drag.rs`, and what hides by itself in `strip.rs` and
//! `unfolded.rs`. What a person set is kept with their settings (`kept.rs`).

mod around;
mod border;
mod commands;
mod docks;
mod fit;
mod form;
mod hiding;
mod kept;
mod landing;
mod room;
mod shares;
mod side;
mod space;
mod strip;
mod title_drag;
mod unfolded;

pub use side::Side;
pub use space::Space;

pub(crate) use border::DockBorders;
pub(crate) use docks::Docks;
pub(in crate::panes) use form::Form;
pub(crate) use hiding::Hiding;
pub(crate) use kept::DocksPrefs;
pub(crate) use title_drag::TitleDrag;

use diacraft_i18n::tl;
use egui::{Frame, Panel, Rect, Stroke, Ui, UiBuilder, pos2, vec2};

use super::{GAP, HEAD_H};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::panes::external_data::dock::below_sizes;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// How wide the strip of the folded panes is, in points: how high above or below the drawing.
pub(crate) const STRIP: f32 = 34.0;
/// The least length a border leaves a space, in points: its height in a dock beside the drawing, and its width in one above or below it.
const LEAST_H: f32 = 80.0;
const LEAST_W: f32 = 200.0;

impl DiacraftApp {
    /// Whether `window`, which is docked, hides by itself.
    pub(crate) fn hides_by_itself(&self, window: Window) -> bool {
        let panes = &self.ui.panes;
        match window {
            Window::Shapes => panes.docks.shapes_hides && !panes.floats.is_floating(window),
            Window::Pane(pane) => panes.space_of(pane).is_some_and(|s| s.hides),
        }
    }

    /// Whether `space` is folded to its part of a strip: it hides by itself, or the drawing would have no room beside its dock.
    fn is_folded_space(&self, space: &Space) -> bool {
        space.hides || self.ui.panes.docks.frame.crowded[space.side.index()]
    }

    /// Whether `window` is docked and folded to its part of a strip.
    pub(crate) fn is_folded(&self, window: Window) -> bool {
        let panes = &self.ui.panes;
        match window {
            Window::Shapes => {
                let docked = !self.ui.shapes_collapsed && !panes.floats.is_floating(window);
                docked && (panes.docks.shapes_hides || panes.docks.frame.shapes_crowded)
            }
            Window::Pane(pane) => panes.space_of(pane).is_some_and(|s| self.is_folded_space(s)),
        }
    }

    /// The spaces that stand in the dock at `side`, unfolded.
    fn standing_at(&self, side: Side) -> impl Iterator<Item = &Space> {
        self.ui.panes.spaces.iter().filter(move |s| s.side == side && !self.is_folded_space(s))
    }

    /// The dock at `side`, when a space stands in it. The drawing and all that is drawn after it keep the room that is left.
    fn draw_dock(&mut self, ui: &mut Ui, t: &Tokens, side: Side) {
        // A pane that was docked here in this frame, from a dock that is drawn already, comes with the next frame.
        let drawn = |s: &&Space| s.panes.iter().any(|p| self.ui.panes.drawn_docked.contains(p));
        let spaces: Vec<Space> = self.standing_at(side).filter(|s| !drawn(s)).cloned().collect();
        if spaces.len() != self.standing_at(side).count() {
            ui.ctx().request_repaint();
        }
        let at = side.index();
        if spaces.is_empty() {
            self.ui.panes.docks.frame.docks[at] = None;
            return;
        }
        let (name, panel) = match side {
            Side::Left => ("panes_left", Panel::left("panes_left")),
            Side::Right => ("panes", Panel::right("panes")),
            Side::Top => ("panes_top", Panel::top("panes_top")),
            Side::Bottom => ("panes_bottom", Panel::bottom("panes_bottom")),
        };
        let (first, least, most) = self.dock_sizes(ui, side);
        widgets::give_panel_size(ui, name, self.ui.panes.docks.wanted[at]);
        let panel = panel
            .resizable(true)
            .default_size(first)
            .size_range(least..=most)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| self.dock_spaces(ui, t, side, &spaces));
        widgets::name_resize_handle(ui, name, dock_handle_words(side, &spaces));
        let rect = panel.response.rect;
        paint_inner_edge(ui, t, side, rect);
        self.note(if side == Side::Right { "panes".to_owned() } else { format!("panes.{}", side.word()) }, rect, true);
        let thick = if side.is_upright() { rect.width() } else { rect.height() };
        let docks = &mut self.ui.panes.docks;
        if widgets::panel_is_sized(ui, name) {
            docks.wanted[at] = Some(thick);
        }
        docks.frame.docks[at] = Some(rect);
        docks.frame.thick[at] = Some(thick);
        docks.frame.handles[at] = Some(inner_edge(side, rect));
    }

    /// The size at which the dock at `side` opens, the least and the most: its width beside the drawing, and its height above or below it.
    fn dock_sizes(&self, ui: &Ui, side: Side) -> (f32, f32, f32) {
        let upright = side.is_upright();
        let band = ui.available_height();
        // Where a dock faces this one, the drawing keeps a place between them. The first of the two leaves the other its least, which is drawn next.
        let (other, is_first) = match side {
            Side::Left => (Side::Right, true),
            Side::Right => (Side::Left, false),
            Side::Top => (Side::Bottom, true),
            Side::Bottom => (Side::Top, false),
        };
        let faced = self.standing_at(other).next().is_some();
        let (room, least) = if upright { (ui.available_width(), room::MIN_W) } else { (band, below_sizes(band).1) };
        let free = faced.then_some(room - if is_first { least } else { 0.0 });
        if upright { room::widths(ui.ctx().content_rect().width(), free) } else { room::heights(band, free) }
    }

    /// The spaces of the dock at `side`, with the borders between them.
    fn dock_spaces(&mut self, ui: &mut Ui, t: &Tokens, side: Side, spaces: &[Space]) {
        let area = ui.max_rect();
        // The spaces are laid in children of this ui, which add nothing to its used size: without this the panel would shrink to its narrowest.
        ui.set_min_size(area.size());
        let upright = side.is_upright();
        let n = spaces.len();
        let long = if upright { area.height() } else { area.width() };
        let room = (long - GAP * n.saturating_sub(1) as f32).max(0.0);
        let shares: Vec<f32> = spaces.iter().map(|s| s.share).collect();
        let lengths = shares::heights(&shares, room, if upright { LEAST_H } else { LEAST_W });
        let mut start = if upright { area.top() } else { area.left() };
        let mut borders = Vec::new();
        for (index, (space, length)) in spaces.iter().zip(&lengths).enumerate() {
            // A window too small for its panes keeps each header and a little of the body.
            let length = length.max(HEAD_H + 20.0);
            let rect = if upright {
                Rect::from_min_size(pos2(area.left(), start), vec2(area.width(), length))
            } else {
                Rect::from_min_size(pos2(start, area.top()), vec2(length, area.height()))
            };
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            child.set_clip_rect(rect.intersect(area));
            self.draw_docked(&mut child, t, space, rect);
            start += length + GAP;
            if index + 1 < n {
                borders.push((index, start - GAP / 2.0));
            }
        }
        // After the spaces, so that a press on a border is the border's and not that of the widgets under it.
        for (index, at) in borders {
            self.dock_border(ui, t, side, index, at, &lengths);
        }
    }

    /// A space that stands in its dock, in `rect`.
    fn draw_docked(&mut self, ui: &mut Ui, t: &Tokens, space: &Space, rect: Rect) {
        let Some(pane) = space.on_top() else { return };
        let window = Window::Pane(pane);
        // A pane that floats from a dock beside the drawing has the size it had there. One above or below the drawing is as wide as the drawing.
        if space.side.is_upright() {
            self.ui.panes.floats.note_docked(window, rect.size());
        }
        self.ui.panes.drawn_docked.push(pane);
        self.draw_space(ui, t, space, rect);
        self.mark_held(ui, t, window, rect);
    }
}

/// Where the edge of `rect`, what is docked at `side`, lies at the drawing: across the window at the left and the right, and down it above and below the drawing.
pub(crate) fn inner_edge(side: Side, rect: Rect) -> f32 {
    match side {
        Side::Left => rect.right(),
        Side::Right => rect.left(),
        Side::Top => rect.bottom(),
        Side::Bottom => rect.top(),
    }
}

/// Draws the line of `rect`, what is docked at `side`, that lies at the drawing.
pub(crate) fn paint_inner_edge(ui: &Ui, t: &Tokens, side: Side, rect: Rect) {
    let (at, pen) = (inner_edge(side, rect), Stroke::new(1.0, t.separator));
    if side.is_upright() {
        ui.painter().vline(at, rect.y_range(), pen);
    } else {
        ui.painter().hline(rect.x_range(), at, pen);
    }
}

/// What a screen reader calls the handle of the dock at `side`, which holds `spaces`.
fn dock_handle_words(side: Side, spaces: &[Space]) -> &'static str {
    match side {
        // i18n: The name of the handle at the right edge of the panes that stand at the left of the drawing, which makes them wider or narrower.
        Side::Left => tl!("Resize the panes at the left"),
        // i18n: The name of the handle at the left edge of the panes that stand at the right of the drawing, which makes them wider or narrower.
        Side::Right => tl!("Resize the panes"),
        // i18n: The name of the handle at the bottom edge of the panes that stand above the drawing, which makes them taller or shorter.
        Side::Top => tl!("Resize the panes above the drawing"),
        // i18n: The name of the handle at the top edge of the External Data window, which makes the window taller or shorter.
        Side::Bottom if spaces.iter().all(|s| s.on_top() == Some(Pane::ExternalData)) => tl!("Resize the External Data window"),
        // i18n: The name of the handle at the top edge of the panes that stand below the drawing, which makes them taller or shorter.
        Side::Bottom => tl!("Resize the panes below the drawing"),
    }
}
