//! What a run shows on the page while it goes on and after it: a badge under each element with its counts, and a dot for each token that goes along a
//! flow.
//!
//! All of it is paint over the page's picture: no cell, no undo step, and nothing of it in a print or an export.

pub(super) mod badge;
pub(super) mod dots;
pub(super) mod pace;
pub(super) mod paths;

use std::time::Duration;

use diacraft_engine::simulation::{At, FlowId, Kind, Level, NodeId, Place, Run};
use egui::{Context, Painter, Pos2, Rect, Role, Sense, Stroke, Ui, WidgetInfo};
use serde_json::{Value, json};

use self::badge::{Badge, Shown};
use super::running::Running;
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::geom::P;
use crate::edit::scene::{Item, Scene};
use crate::help::tips::TipThing;
use crate::window::theme::{self, Tokens};
use crate::window::widgets;

/// The least time between two readings of the counts while a run goes on.
const EVERY: Duration = Duration::from_millis(100);

/// The most badges that a frame draws.
const MOST_BADGES: usize = 1_000;

/// The most counters that the window state tells.
const MOST_TOLD: usize = 200;

/// The radius of a token on its way, in points.
const DOT: f32 = 4.0;

/// The counts of each element of a run, as last read.
#[derive(Debug, Default)]
pub(super) struct Counters {
    /// In the order of the model's elements.
    tallies: Vec<Tally>,
    read_at: Option<Duration>,
}

/// The counts of one element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Tally {
    pub completed: u64,
    pub inside: u64,
    pub waiting: u64,
}

impl Counters {
    /// Reads the counts when the last reading is [`EVERY`] or more ago, so that a number changes a few times a second and no more.
    pub(super) fn follow(&mut self, run: &Run, now: Duration) {
        if self.read_at.is_none_or(|then| now.saturating_sub(then) >= EVERY) {
            self.read(run);
            self.read_at = Some(now);
        }
    }

    /// Reads the counts as they stand: at the start, the end and the hold of a run.
    pub(super) fn read(&mut self, run: &Run) {
        let inside = run.inside();
        self.tallies = inside
            .into_iter()
            .zip(0..)
            .map(|(inside, at)| {
                let counts = run.counts(NodeId(at));
                Tally { completed: counts.completed, inside, waiting: counts.waiting }
            })
            .collect();
    }

    pub(super) fn of(&self, element: usize) -> Option<Tally> {
        self.tallies.get(element).copied()
    }
}

impl DiacraftApp {
    /// Reads the page as the pointer sees it when a badge or a dot may stand on it, before they are drawn.
    pub(crate) fn read_simulation_counters(&mut self, page: u32) {
        let is_here = |place: &Place| matches!(place, Place::Shape { page: of, .. } if *of == page);
        if self.ui.simulation.run.as_ref().is_some_and(|run| run.prepared.places.iter().any(is_here)) {
            self.ensure_scene(page);
        }
    }

    /// Paints the counters of the run on the page of `cx` over its picture, and the tokens that move. They are the window's and no part of a print or an
    /// export.
    pub(crate) fn paint_simulation_counters(&self, painter: &Painter, t: &Tokens, cx: &Cx) {
        let measure = |words: &str| painter.layout_no_wrap(words.to_owned(), theme::font(badge::TEXT), t.text).size().x;
        for one in self.simulation_badges(cx, measure) {
            one.paint(painter, t);
        }
        for point in self.simulation_dot_points(cx) {
            painter.circle(point, DOT, t.accent, Stroke::new(1.0, t.panel_fill));
        }
    }

    /// Each badge on view as a picture with its words to assistive technology.
    pub(crate) fn tell_of_the_simulation_counters(&mut self, ui: &Ui, cx: &Cx) {
        let measure = |words: &str| widgets::text_width(ui, words, &theme::font(badge::TEXT));
        for one in self.simulation_badges(cx, measure) {
            let response = ui.interact(one.rect, egui::Id::unique(("simulation.counter", one.id)), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, one.words()));
            self.note(format!("simulation.counter.{}", one.id), response.rect, true);
        }
    }

    /// The whole numbers of the badge under `at`.
    pub(crate) fn simulation_counter_tip(&self, ctx: &Context, cx: &Cx, at: Pos2) -> Option<(TipThing, String)> {
        let measure = |words: &str| {
            let colour = ctx.global_style().visuals.text_color();
            ctx.fonts_mut(|fonts| fonts.layout_no_wrap(words.to_owned(), theme::font(badge::TEXT), colour).size().x)
        };
        let under = self.simulation_badges(cx, measure).into_iter().find(|one| one.rect.contains(at))?;
        Some((TipThing::Counter { page: cx.page, id: under.id }, under.words()))
    }

    /// The part `counters` of the window state: those of the page on view, at most [`MOST_TOLD`].
    pub(super) fn simulation_counters_state(&self) -> Vec<Value> {
        let state = &self.ui.simulation;
        let (Some(run), Some(page)) = (&state.run, self.ui.page.or(state.page)) else { return Vec::new() };
        elements_on(run, page)
            .filter_map(|(at, id)| Some((id, run.counters.of(at)?)))
            .map(|(id, tally)| json!({"id": id, "completed": tally.completed, "inside": tally.inside, "waiting": tally.waiting}))
            .take(MOST_TOLD)
            .collect()
    }

    /// The badges on view on the page of `cx`: none for a shape on a hidden layer, and none when the page is so small that they would cover the shapes.
    pub(super) fn simulation_badges(&self, cx: &Cx, measure: impl Fn(&str) -> f32) -> Vec<Badge> {
        let (Some(run), Some(scene)) = (&self.ui.simulation.run, self.simulation_scene(cx)) else { return Vec::new() };
        if cx.view.scale() < badge::LEAST_SCALE {
            return Vec::new();
        }
        let shown = |(at, id): (usize, u32)| -> Option<Badge> {
            let item = scene.get(id).filter(|_| !scene.standing(id).hidden)?;
            let top = under(cx, item)?;
            let tally = run.counters.of(at)?;
            let what = what_is_told(run, at);
            Some(Badge::new(id, tally, what, top, &measure))
        };
        elements_on(run, cx.page).filter_map(shown).take(MOST_BADGES).collect()
    }

    /// Where the tokens that move are on the screen.
    fn simulation_dot_points(&self, cx: &Cx) -> Vec<Pos2> {
        self.simulation_dots_on(cx).into_iter().map(|(_, at, _)| cx.screen_at(at)).filter(|at| cx.area.contains(*at)).collect()
    }

    /// The dots on the page of `cx`: the flow's shape, where on the page the dot is, and the line it moves on. A flow of which nothing is drawn has
    /// none.
    pub(super) fn simulation_dots_on<'a>(&'a self, cx: &Cx) -> Vec<(u32, P, &'a [P])> {
        let (Some(run), Some(scene)) = (&self.ui.simulation.run, self.simulation_scene(cx)) else { return Vec::new() };
        run.dots
            .on_the_way(self.clock.now())
            .filter_map(|(flow, share)| {
                let Place::Shape { page, id } = run.prepared.place(At::Flow(FlowId(flow)))? else { return None };
                let item = scene.get(id).filter(|_| page == cx.page && !scene.standing(id).hidden)?;
                let (line, is_against) = paths::drawn_line(item)?;
                let at = paths::point_at(line, if is_against { 1.0 - share } else { share })?;
                Some((id, at, line))
            })
            .collect()
    }

    /// The page as the pointer sees it, when it is of the drawing as it stands.
    fn simulation_scene(&self, cx: &Cx) -> Option<&Scene> {
        let revision = self.session.revision();
        self.ui.edit.scene().filter(|scene| scene.page == cx.page && scene.revision == revision)
    }
}

/// The elements of the run that stand on the page: the place of each in the model, and its shape.
fn elements_on(run: &Running, page: u32) -> impl Iterator<Item = (usize, u32)> {
    let elements = run.prepared.model.nodes.len();
    run.prepared.places.iter().take(elements).enumerate().filter_map(move |(at, place)| match place {
        Place::Shape { page: of, id } if *of == page => Some((at, *id)),
        _ => None,
    })
}

fn what_is_told(run: &Running, element: usize) -> Shown {
    let is_activity = run.prepared.model.nodes.get(element).is_some_and(|node| matches!(node.kind, Kind::Activity(_) | Kind::SubProcess(_)));
    match (is_activity, run.level) {
        (false, _) => Shown::Done,
        (true, Level::Resources) => Shown::Waiting,
        (true, _) => Shown::Inside,
    }
}

/// The top middle of the badge of the shape: under its box and under its words. None where the shape is not on view.
fn under(cx: &Cx, item: &Item) -> Option<Pos2> {
    let mut shape = Rect::NOTHING;
    for corner in item.corners {
        shape.extend_with(cx.screen_at(corner));
    }
    if !cx.area.intersects(shape.expand(badge::HEIGHT * 2.0)) {
        return None;
    }
    let lowest = item.text_blocks.iter().flatten().map(|corner| cx.screen_at(*corner).y).fold(shape.bottom(), f32::max);
    let top = Pos2::new(shape.center().x, lowest + 2.0);
    (top.x.is_finite() && top.y.is_finite()).then_some(top)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/counters/tests.rs"]
mod tests;
