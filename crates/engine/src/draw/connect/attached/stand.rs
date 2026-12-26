//! How an event stands to an activity in one state of a drawing, and which connection point of the activity it is glued to.

use std::collections::HashSet;

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::outline::Outline;
use super::side::Side;
use crate::draw::read::{ConnectionPoint, Reader};
use crate::draw::route::P;
use crate::snap::MAX_CONNECTION_ROWS;
use crate::solutions::process::graph::ElementKind;

/// How far two places may be and be the same, in drawing units.
const SAME: f64 = 1.0e-7;

/// An event and an activity.
pub(super) struct Stand {
    /// The middle of the event on the page.
    pub(super) middle: P,
    /// The width and the height of the event.
    pub(super) size: P,
    /// The corners of the activity on the page.
    pub(super) corners: [P; 4],
    pub(super) outline: Outline,
    /// The middle of the event in the frame of the activity.
    pub(super) inner: P,
}

impl Stand {
    pub(super) fn read(reader: &Reader<'_>, event: &ShapeRef, activity: &ShapeRef) -> Stand {
        let size = |at: &ShapeRef| {
            let sheet = SheetRef::Shape(at.clone());
            (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))
        };
        let [a, _, c, _] = reader.corners(event);
        let middle = (f64::midpoint(a.0, c.0), f64::midpoint(a.1, c.1));
        let (width, height) = size(activity);
        Stand {
            middle,
            size: size(event),
            corners: reader.corners(activity),
            outline: Outline { width, height },
            inner: in_frame(reader, activity, middle),
        }
    }
}

/// Whether two places, or two sizes, are the same.
pub(super) fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME
}

/// A point of the page in the frame of the shape at `at`.
fn in_frame(reader: &Reader<'_>, at: &ShapeRef, p: P) -> P {
    reader.pose(&SheetRef::Shape(at.clone())).down(reader.point_from_page(at, p))
}

/// Whether the shape at `event` is a BPMN event and the one at `activity` a task or a collapsed sub-process.
pub(super) fn is_pair(reader: &Reader<'_>, event: &ShapeRef, activity: &ShapeRef) -> bool {
    is_event(reader, event) && ElementKind::of(reader, &SheetRef::Shape(activity.clone())).is_some_and(ElementKind::takes_events)
}

/// Whether the shape at `at` is a BPMN event.
pub(super) fn is_event(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    matches!(ElementKind::of(reader, &SheetRef::Shape(at.clone())), Some(ElementKind::Event { .. }))
}

/// Whether the shape at `at`, or a group it is in, is one of `ids`.
pub(super) fn is_among(doc: &Document, at: &ShapeRef, ids: &HashSet<u32>) -> bool {
    let above = |depth: usize| doc.shape(&ShapeRef { owner: at.owner, path: at.path.get(..depth)?.to_vec() });
    (1..=at.path.len()).filter_map(above).any(|shape| ids.contains(&shape.id))
}

/// The connection point of the activity at `on` that is nearest to the event at `at`, whose pin is at `pin` in the frame of its parent, and how far the pin is from it in that frame. Of two as near it is
/// the one on the side `side` of the activity, on which the event stands, and then the first.
pub(super) fn point_for(
    reader: &Reader<'_>,
    (at, pin): (&ShapeRef, P),
    on: &ShapeRef,
    (outline, side): (Outline, Side),
) -> Option<(ConnectionPoint, P)> {
    let mut best: Option<(ConnectionPoint, P, f64, bool)> = None;
    for point in reader.connection_points_within(on, MAX_CONNECTION_ROWS)? {
        let to = reader.point_from_page(at, (point.x, point.y));
        let off = (none_if_same(pin.0 - to.0), none_if_same(pin.1 - to.1));
        let far = off.0.hypot(off.1);
        if !far.is_finite() {
            continue;
        }
        let is_on_side = outline.nearest(in_frame(reader, on, (point.x, point.y)), Some(side)).side == side;
        let is_better = best.as_ref().is_none_or(|(_, _, least, was_on)| far < least - SAME || (far <= least + SAME && is_on_side && !was_on));
        if is_better {
            best = Some((point, off, far, is_on_side));
        }
    }
    best.map(|(point, off, ..)| (point, off))
}

/// A distance between two places, nothing where they are the same.
fn none_if_same(by: f64) -> f64 {
    if by.abs() <= SAME { 0.0 } else { by }
}

/// The side of the activity at `on` that its connection point `row`, counted from 1, is on.
pub(super) fn side_of_point(reader: &Reader<'_>, on: &ShapeRef, outline: Outline, row: Option<u32>) -> Option<Side> {
    let index = row?.checked_sub(1)?;
    let point = reader.connection_points_within(on, MAX_CONNECTION_ROWS)?.into_iter().find(|point| point.index == index)?;
    Some(outline.nearest(in_frame(reader, on, (point.x, point.y)), None).side)
}
