//! The signs on the page of what the check found: one at the upper right corner of each element, and at the middle of each flow.
//!
//! They are the window's, laid over the page's picture as the marks of Compare Drawings are. They stand in no cell, no file, no print and no export.

use std::collections::HashMap;

use diacraft_engine::simulation::Weight;
use diacraft_i18n::reason;
use egui::{Painter, Pos2, Rect, Role, Sense, Shape, Stroke, Ui, WidgetInfo, vec2};

use super::checked::{Checked, Found, MOST_ROWS};
use super::counters::paths;
use super::signs;
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::geom::P;
use crate::edit::scene::{Item, Kind};
use crate::help::tips::TipThing;
use crate::window::theme::Tokens;

/// How wide the line over a lit flow is, in points.
const LIT_W: f32 = 4.0;

/// The most things found of one shape that its sign tells.
const MOST_TOLD: usize = 6;

/// What was found of one shape, which its sign tells together.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Marked {
    pub page: u32,
    pub id: u32,
    /// The weight of what matters most of it.
    pub weight: Weight,
    /// What was found, a line for each.
    pub words: String,
}

/// The sign of a shape that is on view.
struct Mark<'a> {
    of: &'a Marked,
    middle: Pos2,
}

impl Mark<'_> {
    fn square(&self) -> Rect {
        Rect::from_center_size(self.middle, vec2(signs::SIDE, signs::SIDE))
    }
}

impl DiacraftApp {
    /// Reads the page as the pointer sees it when a sign may stand on it, before the signs are drawn.
    pub(crate) fn read_simulation_marks(&mut self, page: u32) {
        let is_lit = self.ui.simulation.lit.is_some_and(|(lit, _)| lit == page);
        if self.simulation_checked().is_some_and(|checked| is_lit || checked.marked.iter().any(|marked| marked.page == page)) {
            self.ensure_scene(page);
        }
    }

    /// Paints the signs of the page of `cx` over its picture, what matters most over the rest.
    pub(crate) fn paint_simulation_marks(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some(checked) = self.simulation_checked_now() else { return };
        self.paint_the_lit_flow(painter, t, cx);
        for mark in self.simulation_marks(checked, cx).iter().rev() {
            signs::paint(painter, t, mark.middle, mark.of.weight);
        }
    }

    /// Paints the way of the gateway that was clicked in the pane over the flow on the page.
    fn paint_the_lit_flow(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let Some((_, id)) = self.ui.simulation.lit.filter(|(page, _)| *page == cx.page) else { return };
        let revision = self.session.revision();
        let Some(scene) = self.ui.edit.scene().filter(|scene| scene.page == cx.page && scene.revision == revision) else { return };
        let Some(item) = scene.get(id).filter(|_| !scene.standing(id).hidden) else { return };
        for piece in item.outline.iter().filter(|piece| piece.len() >= 2) {
            let points = piece.iter().map(|point| cx.screen_at(*point)).collect();
            painter.add(Shape::line(points, Stroke::new(LIT_W, t.accent)));
        }
    }

    /// Each sign on view as a picture with its words to assistive technology.
    pub(crate) fn tell_of_the_simulation_marks(&mut self, ui: &Ui, cx: &Cx) {
        let Some(checked) = self.simulation_checked_now().cloned() else { return };
        for mark in self.simulation_marks(&checked, cx) {
            let response = ui.interact(mark.square(), egui::Id::unique(("simulation.mark", mark.of.id)), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, &mark.of.words));
            self.note(format!("simulation.mark.{}", mark.of.id), response.rect, true);
        }
    }

    /// The words of the sign under `at`.
    pub(crate) fn simulation_mark_tip(&self, cx: &Cx, at: Pos2) -> Option<(TipThing, String)> {
        let marks = self.simulation_marks(self.simulation_checked_now()?, cx);
        let under = marks.iter().find(|mark| mark.square().contains(at))?;
        Some((TipThing::Simulation { page: cx.page, id: under.of.id }, under.of.words.clone()))
    }

    /// The signs on view on the page of `cx`, what matters most first: none for a shape on a hidden layer.
    fn simulation_marks<'a>(&self, checked: &'a Checked, cx: &Cx) -> Vec<Mark<'a>> {
        let revision = self.session.revision();
        let Some(scene) = self.ui.edit.scene().filter(|scene| scene.page == cx.page && scene.revision == revision) else { return Vec::new() };
        let shown = |of: &'a Marked| -> Option<Mark<'a>> {
            let item = scene.get(of.id).filter(|_| of.page == cx.page && !scene.standing(of.id).hidden)?;
            let middle = middle_of_the_sign(cx, item)?;
            cx.area.expand(signs::SIDE).contains(middle).then_some(Mark { of, middle })
        };
        checked.marked.iter().filter_map(shown).collect()
    }
}

/// What `found` says of each shape, at most [`MOST_ROWS`] shapes. The list stands by weight, so the first of a shape is what matters most of it.
pub(super) fn marked(found: &[Found]) -> Vec<Marked> {
    let mut marks: Vec<Marked> = Vec::new();
    let mut known: HashMap<(u32, u32), usize> = HashMap::new();
    for one in found {
        let Some((page, id)) = one.shape else { continue };
        let line = format!("{}: {}", signs::word(one.weight), reason(&one.words));
        if let Some(mark) = known.get(&(page, id)).and_then(|at| marks.get_mut(*at)) {
            if mark.words.lines().count() < MOST_TOLD {
                mark.words.push('\n');
                mark.words.push_str(&line);
            }
        } else if marks.len() < MOST_ROWS {
            known.insert((page, id), marks.len());
            marks.push(Marked { page, id, weight: one.weight, words: line });
        }
    }
    marks
}

/// Where the middle of the sign of a shape stands on the screen: at the middle of a flow, else at the upper right corner of the shape's box.
fn middle_of_the_sign(cx: &Cx, item: &Item) -> Option<Pos2> {
    let middle = if item.kind == Kind::Connector {
        cx.screen_at(item.outline.first().and_then(|path| half_way(path)).or_else(|| item.ends.map(|(a, b)| between(a, b, 0.5)))?)
    } else {
        item.corners
            .iter()
            .map(|corner| cx.screen_at(*corner))
            .fold(Rect::NOTHING, |mut so_far, corner| {
                so_far.extend_with(corner);
                so_far
            })
            .right_top()
    };
    (middle.x.is_finite() && middle.y.is_finite()).then_some(middle)
}

/// The point of the path that is as far from its one end as from the other.
fn half_way(path: &[P]) -> Option<P> {
    paths::point_at(path, 0.5)
}

pub(super) fn between(a: P, b: P, share: f64) -> P {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/marks/tests.rs"]
mod tests;
