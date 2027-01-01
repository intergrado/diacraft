//! An event attached to an activity of a BPMN page (`docs/commands/containers.md`).
//!
//! An event on a task or a collapsed sub-process is glued to a connection point of the activity: DiaCraft glues its pin (`pin_form`), and an event of a file may be glued by its text handle instead. The
//! cells that are glued name the point, and a row among the connections of the page does (`record`). The formulas of a pin take the event along with the point; what keeps it on its side of the outline, at
//! its distance from the side's end, is [`follow_attached`], which the settling of every edit runs before it routes the connectors. An event on the edge of an expanded sub-process has no such glue: it is
//! a member of the sub-process, on that edge (`draw/container`).

pub(crate) mod handle;

mod along;
mod follow;
mod in_place;
mod outline;
mod pair;
mod pin_form;
mod place;
mod record;
mod side;
mod stand;

pub use place::{AttachPlace, attach_place};
pub use side::Side;

pub(crate) use along::{events_along, free_copied, let_go, with_events};
pub(crate) use follow::follow_attached;
pub(crate) use in_place::attach_in_place;

use std::collections::BTreeMap;

use diacraft_doc::formula_glue::pin_record;
use diacraft_doc::{Document, ShapeRef, SheetRef};

use outline::{Outline, Spot};
use stand::Stand;

use crate::calc_index::changes_between;
use crate::draw::move_lock::MoveLock;
use crate::draw::protect;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::settle::commit;
use crate::draw::shapes::{ShapesMoved, move_each_held};
use crate::draw::{Problem, container, layers, require_page, require_shape};
use crate::snap::{DEFAULT_ZOOM, SnapSettings};
use crate::solutions::process::graph::ElementKind;

/// How far from its place on the outline an event that a move lock holds may stand and be attached all the same, in paper inches: as for the edge of a container.
const AT_PLACE_INCHES: f64 = 0.1;

/// Where an event is attached.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attached {
    /// The `ID` of the task or the collapsed sub-process.
    pub activity: u32,
    /// The row of the connection point that the event is glued to, from 1.
    pub point: u32,
    /// Whether its pin is glued there. If not, its text handle is, and the name of the event stands at the point.
    pub is_by_pin: bool,
    /// The side of the activity the middle of the event is nearest to, in the activity's own frame: it turns and flips with it.
    pub side: Side,
    /// How far along the side the middle is, from its left or its bottom end, in drawing units.
    pub along: f64,
}

/// What the event `event` of page `page` is glued to by its pin or its handle: its row is there, and both cells that are glued name the point that the row names. `None` for an event on the edge of an
/// expanded sub-process, which is a member of it.
pub fn attached_to(doc: &Document, page: u32, event: u32) -> Option<Attached> {
    let glue = record::of_event(doc, page, event)?;
    let reader = Reader::new(doc);
    let (at, on) = (reader.find(page, event)?, reader.find(page, glue.to)?);
    if !stand::is_pair(&reader, &at, &on) || !glue.holds(doc.shape(&at)?) {
        return None;
    }
    let stand = Stand::read(&reader, &at, &on);
    let spot = stand.outline.nearest(stand.inner, stand::side_of_point(&reader, &on, stand.outline, glue.row()));
    Some(Attached { activity: glue.to, point: glue.row()?, is_by_pin: glue.is_by_pin(), side: spot.side, along: spot.along })
}

/// The events glued to the activity `activity` of page `page`, in the order of their records.
pub fn attached_events(doc: &Document, page: u32, activity: u32) -> Vec<u32> {
    let reader = Reader::new(doc);
    let Some(on) = reader.find(page, activity) else { return Vec::new() };
    let is_attached = |record: &record::Record| {
        let at = reader.find(page, record.event)?;
        let shape = doc.shape(&at)?;
        (record.glue.holds(shape) && stand::is_pair(&reader, &at, &on)).then_some(record.event)
    };
    record::on_page(doc, page).iter().filter(|record| record.glue.to == activity).filter_map(is_attached).collect()
}

/// The activity the event `event` of page `page` is attached to: by its glue, or as the member on the edge of an expanded sub-process. `None` for a shape that is no event or is attached to
/// nothing.
pub fn attached_activity(doc: &Document, page: u32, event: u32) -> Option<u32> {
    if !is_event(doc, page, event) {
        return None;
    }
    attached_to(doc, page, event).map(|at| at.activity).or_else(|| place::on_edge_of(doc, page, event))
}

/// How far from the outline of an activity the middle of an event is still on it, in drawing units: the distance at which the end of a connector is glued to a connection point at the usual size of
/// the drawing, 0.1 inch on paper as DiaCraft comes (`strength_points`).
pub(crate) fn glue_reach(doc: &Document, units_per_inch: f64) -> f64 {
    f64::from(SnapSettings::of(doc).strength.points) / DEFAULT_ZOOM * units_per_inch
}

/// The side of a box `width` by `height` that the point `p` of its frame is at, `None` when it is farther than `reach` from the outline.
pub(crate) fn side_at((width, height): P, p: P, reach: f64) -> Option<Side> {
    let outline = Outline { width, height };
    (outline.distance(p) <= reach).then(|| outline.nearest(p, None).side)
}

/// Attaches the shape `id` to the side `side` of `container`, as a person asks for it (`container.attach_edge`, and the `attach` of `shape.drop`): an event to a task or a collapsed sub-process by a
/// record, and any other shape, or an event to an expanded sub-process, as a member of the container on that edge. `along` is as [`attach`] has it.
pub(crate) fn attach_to_side(doc: &mut Document, page: u32, id: u32, container: u32, side: Side, along: Option<f64>) -> Result<ShapesMoved, Problem> {
    let is_by_record = {
        let reader = Reader::new(doc);
        reader.find(page, id).zip(reader.find(page, container)).is_some_and(|(at, on)| stand::is_pair(&reader, &at, &on))
    };
    if !is_by_record {
        detach(doc, page, id)?;
        return container::attach_edge(doc, page, id, container, (side.edge(), along));
    }
    let moved = attach(doc, page, id, container, side, along)?;
    // It stands where the activity stands now: in its lane, and on the edge of nothing.
    container::arrive(doc, page, &[id])?;
    Ok(moved)
}

/// Makes the event `event` attached to nothing (`bpmn.detach_event`): its record goes, or it comes off the edge of the expanded sub-process it is on. It stays where it is. → whether it was attached.
pub(crate) fn detach_event(doc: &mut Document, page: u32, event: u32) -> Result<bool, Problem> {
    let at = require_shape(doc, page, event)?;
    if !stand::is_event(&Reader::new(doc), &at) {
        return Err(Problem::bad(format!("shape {event} is no BPMN event: only an event is attached to an activity")));
    }
    layers::refuse_locked(doc, page, &[event])?;
    Ok(detach(doc, page, event)? || container::leave_edge(doc, page, event)?)
}

/// Attaches the event `event` to the task or the collapsed sub-process `activity` on its side `side`: `along` drawing units from the side's left or bottom end and held to the side, or without it
/// at the place of the side nearest the event. The event goes there, its middle on the line, and is glued to the connection point nearest it. Glue it has already goes first. → what the move
/// did.
pub(crate) fn attach(doc: &mut Document, page: u32, event: u32, activity: u32, side: Side, along: Option<f64>) -> Result<ShapesMoved, Problem> {
    layers::refuse_locked(doc, page, &[event])?;
    let by = {
        let reader = Reader::new(doc);
        let (at, on) = pair_of(&reader, page, event, activity)?;
        let stand = Stand::read(&reader, &at, &on);
        let spot = along.map_or_else(|| stand.outline.spot(stand.inner, side), |along| Spot { side, along, off: 0.0 });
        let goal = reader.to_page(&on, stand.outline.place(Spot { off: 0.0, ..spot }));
        let by = (goal.0 - stand.middle.0, goal.1 - stand.middle.1);
        refuse_held(&reader, page, (event, &at), activity, by)?;
        if pin_form::is_guarded(&reader, &at) {
            let name = protect::name_of(reader.doc(), &at, event);
            return Err(Problem::failed(format!("the pin of {name} is protected by GUARD, so it was not attached")));
        }
        by
    };
    detach(doc, page, event)?;
    let moved = if stand::near(by, (0.0, 0.0)) { ShapesMoved::default() } else { move_each_held(doc, page, &[(event, by)])? };
    glue_where_it_stands(doc, page, event, activity, side)?;
    Ok(moved)
}

/// Takes the record of the event `event` away, and the glue out of its cells. The event stays where it is. → whether there was a record.
pub(crate) fn detach(doc: &mut Document, page: u32, event: u32) -> Result<bool, Problem> {
    require_page(doc, page)?;
    let Some(glue) = record::of_event(doc, page, event) else { return Ok(false) };
    let at = {
        let reader = Reader::new(doc);
        let Some(at) = reader.find(page, event).filter(|at| stand::is_event(&reader, at)) else { return Ok(false) };
        at
    };
    let was = doc.clone();
    record::put_rows(doc, page, BTreeMap::from([(event, None)]));
    record::let_go_of(doc, page, &at, &glue);
    commit(doc, page, &changes_between(&was, doc, page))?;
    Ok(true)
}

/// Whether the shape `id` of page `page` is a BPMN event.
pub fn is_event(doc: &Document, page: u32, id: u32) -> bool {
    let reader = Reader::new(doc);
    reader.find(page, id).is_some_and(|at| stand::is_event(&reader, &at))
}

/// Where the event and the activity are, or why the one is not attached to the other.
fn pair_of(reader: &Reader<'_>, page: u32, event: u32, activity: u32) -> Result<(ShapeRef, ShapeRef), Problem> {
    let find = |id: u32| reader.find(page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")));
    let (at, on) = (find(event)?, find(activity)?);
    let kind = |at: &ShapeRef| ElementKind::of(reader, &SheetRef::Shape(at.clone()));
    if !matches!(kind(&at), Some(ElementKind::Event { .. })) {
        return Err(Problem::bad(format!("shape {event} is no BPMN event: only an event is attached to an activity")));
    }
    if !kind(&on).is_some_and(ElementKind::takes_events) {
        return Err(Problem::bad(format!("shape {activity} is no task and no collapsed sub-process, so no event is attached to it")));
    }
    Ok((at, on))
}

/// Refuses an attach that a move lock of the event stands against: it holds the event farther from its place than [`AT_PLACE_INCHES`].
fn refuse_held(reader: &Reader<'_>, page: u32, (event, at): (u32, &ShapeRef), activity: u32, by: P) -> Result<(), Problem> {
    let lock = MoveLock::of(reader, &SheetRef::Shape(at.clone()));
    let own = reader.vector_from_page(at, by);
    let off = |by: f64| by.abs() > AT_PLACE_INCHES * reader.units_per_inch(page);
    let (cell, way) = if lock.x && off(own.0) {
        ("LockMoveX", crate::said!("left and right"))
    } else if lock.y && off(own.1) {
        ("LockMoveY", crate::said!("up and down"))
    } else {
        return Ok(());
    };
    Err(Problem::failed(protect::with_clear_lock(format!(
        crate::said!(
            // i18n: words = left and right | up and down
            "{event} is locked against moving {words} (`{cell}`) and lies away from its place on activity {activity}, so it was not attached"
        ),
        event = protect::name_of(reader.doc(), at, event),
        words = way,
        cell = cell,
        activity = activity
    ))))
}

/// Glues the event to the connection point nearest it, a point on `side` where two are as near.
fn glue_where_it_stands(doc: &mut Document, page: u32, event: u32, activity: u32, side: Side) -> Result<(), Problem> {
    let (at, glue, pin) = {
        let reader = Reader::new(doc);
        let (at, on) = pair_of(&reader, page, event, activity)?;
        let stand = Stand::read(&reader, &at, &on);
        let pin = reader.pose(&SheetRef::Shape(at.clone())).pin;
        let glue = pin_form::glue_at(&reader, (&at, pin), (activity, &on), (stand.outline, side))
            .ok_or_else(|| Problem::failed(format!("activity {activity} has no connection point for an event to be glued to")))?;
        (at, glue, pin)
    };
    let was = doc.clone();
    record::put_rows(doc, page, BTreeMap::from([(event, Some(pin_record(event, activity, glue.index.saturating_add(1))))]));
    pin_form::write(doc, page, &at, (&glue, pin), None)?;
    commit(doc, page, &changes_between(&was, doc, page))
}
