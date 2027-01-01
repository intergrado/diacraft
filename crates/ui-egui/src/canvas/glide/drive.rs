//! What starts a glide, moves it on from frame to frame and ends it.

use std::time::Duration;

use diacraft_engine::Carried;
use diacraft_engine::doc::Document;
use egui::{Context, Event, TouchPhase};
use serde_json::{Value, json};

use super::moves::Moves;
use super::pace::{FRAME, PATIENCE};
use super::shapes_glide::{ShapesGlide, Step};
use super::view_glide::ViewGlide;
use crate::app::DiacraftApp;
use crate::canvas::picture::{Coming, Coverage, Purpose, Want};
use crate::canvas::view::View;
use crate::work;

/// The commands that lay shapes out: what they move glides. **A drag, an arrow key, a typed place, a drop, a paste and an Undo are none of them.**
const LAYS_OUT: [&str; 11] = [
    "orgchart.arrange",
    "orgchart.layout",
    "orgchart.relayout",
    "page.relayout",
    "shape.align",
    "shape.align_shapes",
    "shape.autoalign",
    "shape.autoalign_space",
    "shape.autospace",
    "shape.distribute",
    "shape.move_off_page_breaks",
];

/// The drawing as a command that lays shapes out finds it.
pub(crate) struct BeforeGlide {
    document: Document,
    page: u32,
    carried: Carried,
}

impl DiacraftApp {
    /// Whether Enable transitions is on, nothing says that the person wants less movement, and the window may glide at all.
    fn may_glide(&self) -> bool {
        self.transitions() && !self.ui.glide.asleep && self.ui.glide.wish.less_movement() == Some(false)
    }

    /// The drawing before the command `id`, when what it moves is to glide: a person ran it, and it lays shapes out. A copy of a drawing shares all it holds.
    pub(crate) fn before_a_glide(&self, id: &str) -> Option<BeforeGlide> {
        // A page that still shows the preview of the command has the shapes at their new places already (`features/theme_preview.rs`).
        let is_shown = self.presenting() || self.ui.theme_preview.shows_command();
        if !LAYS_OUT.contains(&id) || self.in_control_request || is_shown || !self.may_glide() {
            return None;
        }
        // In the window of a group the members of one shape move, which is no part that a page is taken apart in.
        let page = self.page_on_view().filter(|page| self.group_on_view(*page).is_none())?;
        Some(BeforeGlide { document: self.session.document()?.clone(), page, carried: self.session.carried() })
    }

    /// Sets on their way the shapes in view that a command moved since `before`. Where there are none, or too many, they are where they are.
    pub(crate) fn glide_from(&mut self, before: BeforeGlide) {
        let page = before.page;
        let carried = self.session.carried().since(&before.carried).into_iter().find(|(of, _)| *of == page).map_or((0.0, 0.0), |(_, by)| by);
        let Some((view, area)) = self.shown_view().filter(|_| self.page_on_view() == Some(page)) else { return };
        let ((x0, y0), (x1, y1)) = view.visible(area);
        let seen = Coverage { x0, y0, x1, y1 };
        let moves = self.session.document().and_then(|now| Moves::between(&before.document, now, page, carried, &seen));
        // Pictures of as many shapes came too late before.
        let moves = moves.filter(|moves| self.ui.glide.late_from.is_none_or(|late| moves.count() < late));
        let goal = (self.ui.generation, page, self.session.revision());
        let now = self.clock.now();
        self.ui.glide.shapes = moves.map(|moves| ShapesGlide::new(goal, moves, (before.document, carried), now));
    }

    /// Lets the view glide to where `run`, a press or a key in the Pan & Zoom pane, sends it.
    pub(crate) fn with_a_view_glide<T>(&mut self, run: impl FnOnce(&mut DiacraftApp) -> T) -> T {
        // A view that was on its way goes on from where it is. The press or the key that sends it on has ended its glide already.
        let from = self.ui.glide.left_at.take().or_else(|| self.painted_view());
        let out = run(self);
        if let (Some((page, from)), true) = (from, self.may_glide() && !self.in_control_request)
            && self.page_on_view() == Some(page)
        {
            self.ui.glide.view = Some(ViewGlide { page, from, to: None, began: self.clock.now() });
        }
        out
    }

    /// The page on view and the view that it is painted by now: a place on the way, where it is on its way.
    fn painted_view(&mut self) -> Option<(u32, View)> {
        let (page, now) = (self.page_on_view()?, self.clock.now());
        let (goal, _) = self.shown_view()?;
        let on_the_way = self.ui.glide.view.as_mut().filter(|glide| glide.page == page).and_then(|glide| glide.at(&goal, now));
        Some((page, on_the_way.unwrap_or(goal)))
    }

    /// Ends what is on its way: the page is painted as it is.
    pub(crate) fn end_glides(&mut self) {
        if self.ui.glide.shapes.take().is_some() {
            self.ui.pictures.drop_apart(Purpose::Glide);
        }
        self.ui.glide.view = None;
    }

    /// Ends a glide whose pictures did not come in time: the shapes jump, and as many or more do from now on.
    fn end_late_glide(&mut self) {
        let count = self.ui.glide.shapes.as_ref().map_or(0, |glide| glide.moves.count());
        self.end_glides();
        self.ui.glide.late_from = Some(count.max(2));
    }

    /// Ends what is on its way when a person does something: `events` are a frame's, before anything takes one out of them. The pointer may move.
    pub(crate) fn input_ends_glides(&mut self, events: &[Event]) {
        self.ui.glide.left_at = None;
        if self.ui.glide.is_on() && events.iter().any(acts) {
            let left_at = self.painted_view();
            self.end_glides();
            self.ui.glide.left_at = left_at;
        }
    }

    /// The view that page `page`, whose view is `view`, is painted by in this frame.
    pub(crate) fn view_on_its_way(&mut self, ctx: &Context, page: u32, view: View) -> View {
        let now = self.clock.now();
        let Some(glide) = self.ui.glide.view.as_mut() else { return view };
        match glide.at(&view, now).filter(|_| glide.page == page) {
            Some(between) => {
                work::count(|w| w.glide_frames += 1);
                ctx.request_repaint_after(FRAME);
                between
            }
            None => {
                self.ui.glide.view = None;
                view
            }
        }
    }

    /// Moves the shapes on, for a frame that paints `want`. → whether the page's own picture is held back in this frame: the parts of the page are drawn first.
    pub(crate) fn advance_shapes(&mut self, ctx: &Context, want: &Want) -> bool {
        let goal = (self.ui.generation, want.page, self.session.revision());
        let Some(glide) = &self.ui.glide.shapes else { return false };
        work::count(|w| w.glide_frames += 1);
        if glide.goal != goal || glide.seen.is_some_and(|seen| !seen.is_the_view_of(want)) {
            self.end_glides();
            return false;
        }
        let now = self.clock.now();
        if glide.began.is_none() {
            self.await_the_parts(ctx, want, now);
        }
        let page_is_there =
            self.ui.pictures.image(want.page).is_some_and(|image| image.revision >= goal.2) || self.ui.pictures.lost(want.page).is_some();
        let step = self.ui.glide.shapes.as_ref().map_or(Step::Over, |glide| glide.step(now, PATIENCE, page_is_there));
        match step {
            Step::Waits(left) => {
                ctx.request_repaint_after(left);
                return true;
            }
            Step::On(along, next) => {
                if let Some(glide) = self.ui.glide.shapes.as_mut() {
                    glide.along = along;
                }
                if let Some(next) = next {
                    ctx.request_repaint_after(next);
                }
            }
            Step::Over if self.ui.glide.shapes.as_ref().is_some_and(|glide| glide.began.is_none()) => self.end_late_glide(),
            Step::Over => self.end_glides(),
        }
        false
    }

    /// Asks for the parts of the page, once, and lets the shapes set out when they have come. Parts that will not come end the glide.
    fn await_the_parts(&mut self, ctx: &Context, want: &Want, now: Duration) {
        let (Some(glide), Some(doc)) = (self.ui.glide.shapes.as_mut(), self.session.document()) else { return };
        if glide.seen.is_none() {
            glide.seen = Some(*want);
            let glide = &*glide;
            let most = want.side_limit();
            self.ui.pictures.ask_apart(ctx, (doc, glide.goal.2), want, Purpose::Glide, |view, time| glide.apart(view, most as u32, time));
        }
        if let Some(failure) = self.ui.pictures.collect(ctx, now) {
            self.say_drawing_failed(&failure);
        }
        match self.ui.pictures.apart(Purpose::Glide) {
            Coming::Here(_) => {
                if let Some(glide) = self.ui.glide.shapes.as_mut() {
                    glide.began = Some(now);
                }
                self.ui.glide.late_from = None;
            }
            Coming::Not => self.end_late_glide(),
            Coming::Awaited => {}
        }
    }

    /// Enable transitions, the system's wish for less movement (`null` while it has not said) and whether anything is on its way, for the window state.
    pub(crate) fn transitions_state(&self) -> Value {
        json!({ "on": self.transitions(), "lessMovement": self.ui.glide.wish.less_movement(), "gliding": self.ui.glide.is_on() })
    }
}

/// Whether `event` is something a person does, and not the pointer on its way or a key let go.
fn acts(event: &Event) -> bool {
    matches!(
        event,
        Event::PointerButton { pressed: true, .. }
            | Event::Key { pressed: true, .. }
            | Event::Touch { phase: TouchPhase::Start, .. }
            | Event::MouseWheel { .. }
            | Event::Zoom(_)
            | Event::Text(_)
            | Event::Paste(_)
            | Event::Copy
            | Event::Cut
            | Event::Ime(_)
            | Event::AccessKitActionRequest(_)
    )
}
