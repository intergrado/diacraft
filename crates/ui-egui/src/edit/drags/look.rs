//! What a drag shows of the shapes it moves: a pale copy of them that goes with the pointer, and a gray line for each connector
//! that is glued to them at one end.
//!
//! The shapes themselves stay where they are, in the page's own picture, until the button is let go. The copy is a picture of them alone, made once by the worker that draws the page
//! (`canvas/picture/apart.rs`) and laid somewhere else in each frame. **Nothing waits for it**: until it is there, and where it cannot be had, the outlines of the shapes go with the pointer
//! (`overlay/paint/phases.rs`). It is made anew when the zoom changes under the drag, and when a shape larger than what was drawn of it comes in from beside the view.
//!
//! A gray line goes by the route that the release would give, worked out beside the window ([`Routes`]), and is straight until the first answer.
//!
//! After the release the copy stays where the shapes were let go until the page's own picture has them there.

mod gray_line;
mod held;
mod route_work;
mod routes;
mod seen;
mod way;

pub(in crate::edit) use way::Way;

use gray_line::GrayLine;
use held::Held;
use route_work::RouteWork;
use routes::Routes;
use seen::Seen;

use std::collections::HashSet;

use diacraft_engine::draw::{dragged_connectors, shapes_inside};
use egui::Context;

use super::gesture::Mode;
use crate::app::DiacraftApp;
use crate::canvas::picture::{ApartPictures, Coming, Purpose, Want};
use crate::canvas::render_worker::Apart;
use crate::edit::geom::P;

/// The most shapes that a drag has a picture of, the members of groups counted: past it the outlines stay. A page draws about as many in the time that a person takes to move the pointer
/// a little (`pieces_bench` of the renderer has the times).
pub(crate) const MOST: usize = 500;

/// What a drag shows of the shapes it moves.
#[derive(Default)]
pub(in crate::edit) struct DragLook {
    /// The shapes in the drag; `None` with no drag.
    held: Option<Held>,
    /// What the last picture was asked for, whatever became of it.
    asked: Option<Seen>,
    /// Whether that picture is on its way.
    waits: bool,
    /// The picture that goes with the pointer.
    pictures: Option<Box<ApartPictures>>,
    /// The shapes that are on it.
    pictured: HashSet<u32>,
    /// The routes of the connectors that the shapes pull.
    routes: Routes,
    /// How far the shapes were taken when the button was let go.
    let_go: Option<P>,
}

impl DragLook {
    /// The drag has ended, and took what it carried `by` as far; `None` for a drag that carried nothing.
    pub(in crate::edit) fn let_go(&mut self, by: Option<P>) {
        self.let_go = by;
    }

    /// How far the shapes were taken by the drag that has ended, while its copy still shows.
    pub(in crate::edit) fn is_let_go(&self) -> Option<P> {
        self.let_go.filter(|_| self.pictures.is_some())
    }

    /// Whether the shape `id` is on the copy, and has no outline.
    pub(in crate::edit) fn pictures(&self, id: u32) -> bool {
        self.pictured.contains(&id)
    }

    /// The copy, with the ways its parts go; `None` until it is there.
    pub(in crate::edit) fn copy(&self) -> Option<(&ApartPictures, &[Way])> {
        Some((self.pictures.as_deref()?, self.held.as_ref()?.ways.as_slice()))
    }

    /// The gray lines of the drag when the pointer has gone `by`, in paper inches.
    pub(in crate::edit) fn lines(&self, by: P) -> impl Iterator<Item = Vec<P>> + '_ {
        let lines = self.held.as_ref().map_or(&[][..], |held| held.lines.as_slice());
        lines.iter().map(move |line| line.at(by, self.routes.of(line.id)))
    }

    /// Whether a picture has to be asked for to show the shapes gone `by` in the view of `want`.
    fn needs_a_picture(&self, want: &Want, by: P) -> bool {
        let Some(held) = self.held.as_ref().filter(|held| held.has_a_copy) else { return false };
        let Some(asked) = &self.asked else { return true };
        !asked.is_at_the_zoom_of(want)
            || self.pictures.as_ref().is_some_and(|pictures| !self.waits && asked.lacks(want, &held.ways, &pictures.parts, by))
    }
}

impl DiacraftApp {
    /// Brings what a drag shows up to date for a frame that paints `want`: the shapes it holds, the picture asked for and the one that has come.
    pub(crate) fn update_drag_look(&mut self, ctx: &Context, want: &Want) {
        if self.ui.glide.asleep {
            return;
        }
        let Some((moving, copy, by)) = self.moved_now() else {
            // What was let go stays in sight until the page's own picture has it.
            if self.ui.edit.look.let_go.is_none() || self.ui.edit.after.is_none() {
                self.forget_drag_look();
            }
            return;
        };
        let of = (self.ui.generation, self.session.revision(), want.page);
        if self.ui.edit.look.held.as_ref().is_none_or(|held| held.of != of || held.copy != copy || held.moving != moving) {
            self.forget_drag_look();
            self.ui.edit.look.held = Some(self.read_the_drag(of, moving, copy));
        }
        self.take_the_copy();
        if self.ui.edit.look.needs_a_picture(want, by) {
            self.ask_for_the_copy(ctx, want, by);
        }
        self.lay_the_routes(ctx, by);
    }

    /// Whether the copy or a route of the drag under way is still being made, for `ui.inspect` and the tests.
    pub(crate) fn drag_look_is_being_made(&self) -> bool {
        self.ui.edit.look.waits || self.ui.edit.look.routes.are_awaited()
    }

    /// Has the routes of the connectors that the drag pulls worked out for the pointer gone `by`.
    fn lay_the_routes(&mut self, ctx: &Context, by: P) {
        let inline = self.ui.pictures.is_inline();
        let look = &mut self.ui.edit.look;
        let Some(held) = look.held.as_ref().filter(|held| !held.lines.is_empty()) else { return };
        let doc = self.session.document();
        look.routes.update(ctx, (&self.clock, inline), by, || {
            let connectors = held.lines.iter().map(|line| line.id).collect();
            Some(RouteWork { doc: doc?.clone(), page: held.of.2, ids: held.moving.clone(), by, connectors })
        });
    }

    /// The shapes that the move under way moves, whether it makes copies, and how far the pointer has gone. `None` with no such drag.
    fn moved_now(&self) -> Option<(Vec<u32>, bool, P)> {
        let gesture = self.ui.edit.gesture.as_ref()?;
        let by = gesture.moves_by()?;
        let Mode::Move { ids, copy } = &gesture.mode else { return None };
        let moving = if *copy { ids.clone() } else { self.moving_of(ids) };
        (!moving.is_empty()).then_some((moving, *copy, by))
    }

    /// Reads what the move of `moving` holds, once for the drag: the ways its shapes go by their locks and their groups, and the connectors that they pull.
    fn read_the_drag(&self, of: (u64, u64, u32), moving: Vec<u32>, copy: bool) -> Held {
        let mut held = Held { of, moving, copy, ways: Vec::new(), lines: Vec::new(), has_a_copy: false };
        let (Some(doc), Some(gesture)) = (self.session.document(), self.ui.edit.gesture.as_ref()) else { return held };
        let page = of.2;
        let goes = |id: u32| [gesture.gone(id, (1.0, 0.0)), gesture.gone(id, (0.0, 1.0))];
        let group = |id: u32| self.ui.edit.scene.as_ref().and_then(|scene| scene.get(id)).and_then(|item| item.parent);
        // What the release takes along besides them is the engine's to say (`draw::move_lock::drag_holds`).
        let ids = [held.moving.as_slice(), gesture.along()].concat();
        for id in &ids {
            // A line whose ends a guard lets go different ways is shown by a gray line between them, not carried whole.
            match gesture.line_ends(*id).and_then(|[begin, end]| GrayLine::of(doc, page, *id, [Some(begin), Some(end)])) {
                Some(line) => held.lines.push(line),
                None => Way::add(&mut held.ways, *id, group(*id), goes(*id)),
            }
        }
        held.has_a_copy = shapes_inside(doc, page, &ids) <= MOST;
        if copy {
            // The connectors stay with the shapes that are copied, but for those that the copy takes.
            return held;
        }
        let connectors = dragged_connectors(doc, page, &ids);
        for (id, [begin, end]) in connectors.along {
            if goes(begin) == goes(end) {
                Way::add(&mut held.ways, id, group(id), goes(begin));
            } else {
                // A lock lets its two shapes go different ways, so its route changes.
                held.lines.extend(GrayLine::of(doc, page, id, [Some(goes(begin)), Some(goes(end))]));
            }
        }
        for (id, ends) in connectors.pulled {
            held.lines.extend(GrayLine::of(doc, page, id, ends.map(|by| by.map(goes))));
        }
        held
    }

    /// Asks for the picture of the shapes in the drag, as far as the view of `want` may show them round where they have gone.
    fn ask_for_the_copy(&mut self, ctx: &Context, want: &Want, by: P) {
        let (Some(held), Some(doc)) = (self.ui.edit.look.held.as_ref(), self.session.document()) else { return };
        let seen = Seen::round(want, &held.ways, by);
        let most = want.side_limit() as u32;
        self.ui.pictures.ask_apart(ctx, (doc, held.of.1), want, Purpose::Drag, |view, time| Apart {
            parts: seen.parts(view, &held.ways),
            before: None,
            ground: false,
            most,
            time,
        });
        (self.ui.edit.look.asked, self.ui.edit.look.waits) = (Some(seen), true);
        // A drawer on this thread has answered already.
        if let Some(failure) = self.ui.pictures.collect(ctx, self.clock.now()) {
            self.say_drawing_failed(&failure);
        }
        self.take_the_copy();
    }

    /// Takes the picture that was asked for, if it has come. One that could not be had in time leaves what shows as it is.
    fn take_the_copy(&mut self) {
        let look = &mut self.ui.edit.look;
        if !look.waits || matches!(self.ui.pictures.apart(Purpose::Drag), Coming::Awaited) {
            return;
        }
        look.waits = false;
        let Some(pictures) = self.ui.pictures.take_apart(Purpose::Drag) else { return };
        let ways = look.held.as_ref().map_or(&[][..], |held| held.ways.as_slice());
        look.pictured = ways.iter().zip(&pictures.parts).filter(|(_, part)| part.is_some()).flat_map(|(way, _)| way.shapes.iter().copied()).collect();
        look.pictures = Some(pictures);
    }

    /// Nothing is dragged: the picture goes, asked for or here.
    fn forget_drag_look(&mut self) {
        if self.ui.edit.look.held.is_some() {
            self.ui.edit.look = DragLook::default();
            self.ui.pictures.drop_apart(Purpose::Drag);
        }
    }
}
