//! An attached event and its activity in two states of a drawing, before an edit and after it: where the event belongs then, and what becomes of its glue.

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::outline::Outline;
use super::pin_form;
use super::side::Side;
use super::stand::{Stand, near, side_of_point};
use crate::draw::move_lock::MoveLock;
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// An attached event and its activity, before an edit and after it.
pub(super) struct Pair<'p, 'old, 'now> {
    pub(super) glue: &'p EventGlue,
    pub(super) old: &'p Reader<'old>,
    pub(super) now: &'p Reader<'now>,
    /// The event, where it was and where it is.
    pub(super) at: (&'p ShapeRef, &'p ShapeRef),
    pub(super) on: (&'p ShapeRef, &'p ShapeRef),
    /// Whether the formulas of its pin, which the edit left as they were, say where the event is.
    pub(super) stands_by_pin: bool,
}

/// What becomes of the glue of the event.
pub(super) enum Glue {
    /// It stays as it is.
    Keeps,
    /// Its pin is glued so, and is at this place in the frame of its parent.
    Goes(PinGlue, P),
    /// The event is attached to nothing, and what was glued of it is what it is on such an event. Its pin is put at this place, when there is one.
    ComesOff(Option<P>),
    /// The cells that were glued were given something else, and keep it: the record goes.
    IsLoose,
}

impl Pair<'_, '_, '_> {
    /// Whether the event goes to another place, and what becomes of its glue. One that is moved farther than `reach` from the outline comes off.
    pub(super) fn after(&self, reach: f64) -> (bool, Glue) {
        let (was, is) = (Stand::read(self.old, self.at.0, self.on.0), Stand::read(self.now, self.at.1, self.on.1));
        let side = side_of_point(self.old, self.on.0, was.outline, self.glue.row());
        let is_still = near(was.middle, is.middle) && was.corners.iter().zip(&is.corners).all(|(old, new)| near(*old, *new));
        if is_still && !self.glue.is_by_pin() {
            return (false, Glue::Keeps);
        }
        let goal = if self.stands_by_pin {
            // The event was not moved for itself: it belongs where it was on its activity.
            Some(self.now.to_page(self.on.1, carried(was.outline, is.outline, was.inner, side)))
        } else {
            goal_of(self.now, self.on.1, (&was, &is), side, reach)
        };
        goal.map_or((false, Glue::ComesOff(None)), |goal| self.step_to(&is, goal))
    }

    /// The step that takes the middle of the event to `goal` and glues its pin there. A move lock of the event keeps it on its axis, and it stays attached.
    fn step_to(&self, is: &Stand, goal: P) -> (bool, Glue) {
        let (reader, at, on) = (self.now, self.at.1, self.on.1);
        if pin_form::is_guarded(reader, at) {
            return (false, Glue::Keeps);
        }
        let sheet = SheetRef::Shape(at.clone());
        let mut pose = reader.pose(&sheet);
        let stands = pose.pin;
        // Where the edit found the pin: a pin that is a formula went from there with the activity, and no lock was asked.
        let from = if self.stands_by_pin && self.has_same_parent() { self.old.pose(&SheetRef::Shape(self.at.0.clone())).pin } else { stands };
        let lock = MoveLock::of(reader, &sheet);
        let by = if near(is.middle, goal) { (0.0, 0.0) } else { reader.vector_from_page(at, (goal.0 - is.middle.0, goal.1 - is.middle.1)) };
        pose.pin = (if lock.x { from.0 } else { stands.0 + by.0 }, if lock.y { from.1 } else { stands.1 + by.1 });
        let on_page = reader.parent_vector_to_page(at, (pose.pin.0 - stands.0, pose.pin.1 - stands.1));
        let middle = (is.middle.0 + on_page.0, is.middle.1 + on_page.1);
        let inner = reader.pose(&SheetRef::Shape(on.clone())).down(reader.point_from_page(on, middle));
        let side = is.outline.nearest(inner, side_of_point(reader, on, is.outline, self.glue.row())).side;
        let is_put = pose.pin != stands;
        // Formulas that take the event where it belongs stay as they are, whichever point they name.
        let is_told = self.stands_by_pin && !is_put;
        let glue = if is_told { None } else { pin_form::glue_at(reader, (at, pose.pin), (self.glue.to, on), (is.outline, side)) };
        (is_put || !near(from, pose.pin), glue.map_or(Glue::Keeps, |glue| Glue::Goes(glue, pose.pin)))
    }

    /// Whether the event is in the frame it was in before the edit.
    fn has_same_parent(&self) -> bool {
        let parent = |doc: &Document, at: &ShapeRef| {
            let above = at.path.split_last().map(|(_, above)| above.to_vec()).unwrap_or_default();
            doc.shape(&ShapeRef { owner: at.owner, path: above }).map(|shape| shape.id)
        };
        parent(self.old.doc(), self.at.0) == parent(self.now.doc(), self.at.1)
    }
}

/// Where the middle of the event belongs on the page after the edit, `None` when the edit moved it off the outline. `was` and `is` are how the two stood and how they stand, and `side` is the side of the
/// activity where the event is as near to another.
fn goal_of(reader: &Reader<'_>, on: &ShapeRef, (was, is): (&Stand, &Stand), side: Option<Side>, reach: f64) -> Option<P> {
    let is_moved = !near(was.middle, is.middle);
    let is_changed = was.corners.iter().zip(&is.corners).any(|(old, new)| !near(*old, *new));
    if is_changed && !is_moved {
        return Some(reader.to_page(on, carried(was.outline, is.outline, was.inner, side)));
    }
    if is_moved && !is_changed && !near(was.size, is.size) {
        return Some(was.middle);
    }
    (!is_moved || is.outline.distance(is.inner) <= reach).then_some(is.middle)
}

/// The place `inner` at the outline `was` of an activity, in the outline `is` it has now: on the same side, as far from the side's left or bottom end, and held to the side.
fn carried(was: Outline, is: Outline, inner: P, side: Option<Side>) -> P {
    if near((was.width, was.height), (is.width, is.height)) { inner } else { is.place(was.nearest(inner, side)) }
}
