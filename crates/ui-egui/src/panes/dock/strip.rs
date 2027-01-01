//! The strip along a side of the drawing that stands for the folded panes there: one part for each, with its title. The strip lies next to the drawing. Two or more panes share
//! its length equally.

use diacraft_i18n::{tc, tl};
use egui::epaint::TextShape;
use egui::{CornerRadius, Frame, Panel, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};

use super::docks::StripPart;
use super::{STRIP, Side, paint_inner_edge};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::external_data::dock::title_fitting;
use crate::window::inner_window::Window;
use crate::window::theme::Tokens;
use crate::window::widgets;

/// The room between an end of a part and its title, in points.
const PAD: f32 = 10.0;

impl DiacraftApp {
    /// The windows that are folded at `side`: the Shapes window first, then the pane on top of each space.
    pub(super) fn folded_at(&self, side: Side) -> Vec<Window> {
        let shapes = (self.is_folded(Window::Shapes) && self.ui.panes.side_of(Window::Shapes) == Some(side)).then_some(Window::Shapes);
        let spaces = self.ui.panes.spaces.iter().filter(|s| s.side == side && self.is_folded_space(s));
        shapes.into_iter().chain(spaces.filter_map(|s| s.on_top()).map(Window::Pane)).collect()
    }

    /// The strip at `side`, when a window is folded there. The drawing keeps the room that is left, open or not.
    pub(super) fn draw_strip(&mut self, ui: &mut Ui, t: &Tokens, side: Side) {
        let folded = self.folded_at(side);
        if folded.is_empty() {
            return;
        }
        let panel = match side {
            Side::Left => Panel::left("panes_strip_left"),
            Side::Right => Panel::right("panes_strip_right"),
            Side::Top => Panel::top("panes_strip_top"),
            Side::Bottom => Panel::bottom("panes_strip_bottom"),
        };
        let frame = Frame::new().fill(t.panel_header_fill);
        let shown = panel.resizable(false).exact_size(STRIP).show_separator_line(false).frame(frame).show(ui, |ui| {
            let area = ui.max_rect();
            ui.set_min_size(area.size());
            let count = folded.len();
            for (at, window) in folded.into_iter().enumerate() {
                self.strip_part(ui, t, side, window, part_of(area, side, at, count));
            }
        });
        let rect = shown.response.rect;
        paint_inner_edge(ui, t, side, rect);
        // The strip has a size of its own: nothing is dragged at the edge of the drawing.
        self.ui.panes.docks.frame.handles[side.index()] = None;
        self.note(format!("panes.strip.{}", side.word()), rect, true);
    }

    /// The part of the strip at `side` that stands for `window`: a click, a tap or Enter opens it, and so does the pointer when it rests there (`unfolded.rs`).
    fn strip_part(&mut self, ui: &Ui, t: &Tokens, side: Side, window: Window, part: Rect) {
        let id = ui.scope_id().with(("panes_strip", window.word()));
        let resp = ui.interact(part, id, Sense::click());
        let title = match window {
            Window::Shapes => tc!("ribbon", "Shapes").to_owned(),
            Window::Pane(pane) => self.pane_title(pane),
        };
        // i18n: What a screen reader calls the strip at the edge of the drawing that stands for a pane which hides by itself. A click on it opens the pane. {pane}: the pane's title.
        widgets::name_button(&resp, true, &tl!("Show {pane}").replace("{pane}", &title));
        let open = self.is_unfolded(window);
        widgets::paint_button_bg(ui, part, &resp, true, open, t, 0);
        let long = if side.is_upright() { part.height() } else { part.width() };
        let galley = title_fitting(ui, t, &title, long - 2.0 * PAD);
        let cut = galley.text() != title;
        let painter = ui.painter().with_clip_rect(part.intersect(ui.clip_rect()));
        let (words, centre) = (galley.size(), part.center());
        if side.is_upright() {
            // Turned a quarter to the left about the corner it starts at, as the title of a pane that is docked at the left.
            let start = pos2(centre.x - words.y / 2.0, part.top() + PAD + words.x);
            painter.add(Shape::Text(TextShape::new(start, galley, t.text).with_angle(-std::f32::consts::FRAC_PI_2)));
        } else {
            painter.galley(pos2(part.left() + PAD, centre.y - words.y / 2.0), galley, t.text);
        }
        if resp.has_focus() {
            painter.rect_stroke(part.shrink(2.0), CornerRadius::same(3), Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        self.note(format!("panes.strip.{}", window.word()), part, true);
        self.ui.panes.docks.frame.strips.push(StripPart { window, side, rect: part, id });
        let resp = if cut { resp.screen_tip(title) } else { resp };
        if resp.clicked() {
            self.unfold_by_a_press(ui.ctx(), window);
        }
    }
}

/// The part `at` of `count` of the strip `area` at `side`.
fn part_of(area: Rect, side: Side, at: usize, count: usize) -> Rect {
    let (at, count) = (at as f32, count.max(1) as f32);
    if side.is_upright() {
        let each = area.height() / count;
        Rect::from_min_size(pos2(area.left(), area.top() + each * at), vec2(area.width(), each))
    } else {
        let each = area.width() / count;
        Rect::from_min_size(pos2(area.left() + each * at, area.top()), vec2(each, area.height()))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/strip/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/strip/kani_proofs.rs"]
mod kani_proofs;
