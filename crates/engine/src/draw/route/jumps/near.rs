//! The connectors of a page that a rebuild of the line jumps reads: those near a route that changed, and those near a connector that is written with its jumps.
//!
//! A connector is told to be away from a route by a box its own route is within, worked out from the numbers its shape holds with no row merged. One whose shape does not say, a row
//! left to its master or to a formula with no saved value, is read. Nothing is kept from one rebuild to the next.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Row, SectionKey, Shape, ShapeRef, SheetRef, Value};

use super::walk::Walk;
use super::{MAX_JUMP_ROWS, Part, Place, extent, overlap, part_of, reached, whole};
use crate::draw::read::{Pose, Reader};
use crate::draw::reroute::glued_connectors;
use crate::draw::route::P;

/// The most rows of one route that are looked at for its box. A longer one is read, and charged as a route read.
const MAX_LOOKED_AT_EACH: usize = 256;

/// The most rows looked at for the boxes of a page: a look takes a small part of the time a row read does. Past it the connectors are read.
const MAX_LOOKED_AT: usize = 4 * MAX_JUMP_ROWS;

/// The room about a box: the points of a route are put on the line of their neighbours when they are within a millionth of it, and a number far from 0 has a rounding of its own size.
const ROOM: f64 = 1.0e-5;
const ROOM_SHARE: f64 = 1.0e-9;

/// The connectors of a page that may take part in the jumps, each read when a rebuild asks for what is near it.
pub(super) struct Nearby<'a, 'r> {
    reader: &'a Reader<'r>,
    page: u32,
    glued: BTreeSet<u32>,
    waiting: Vec<Waiting>,
    parts: Vec<Part>,
}

/// A connector that is not read.
struct Waiting {
    place: Place,
    /// The pose that takes its own frame to the page, for one inside a group.
    pose: Option<Pose>,
    /// A box its route is within; `None` where only reading it says.
    bounds: Option<Bounds>,
}

/// The left, bottom, right and top of a box on the page.
type Bounds = (f64, f64, f64, f64);

impl<'a, 'r> Nearby<'a, 'r> {
    /// The connectors of page `page`, none of them read; `None` for a page that is not there.
    pub(super) fn of_page(doc: &Document, reader: &'a Reader<'r>, page: u32) -> Option<Nearby<'a, 'r>> {
        let mut walk = Walk::of_page(doc, page)?;
        let glued = glued_connectors(doc, page);
        let mut looks_left = MAX_LOOKED_AT;
        let mut waiting = Vec::new();
        while let Some(shape) = walk.advance() {
            if !glued.contains(&shape.id) && !walk.may_be_routed(shape) {
                continue;
            }
            let place = Place { id: shape.id, at: walk.at(), stack: walk.place() };
            let pose = (place.at.path.len() > 1).then(|| walk.pose(reader));
            let bounds = bounds_of(reader, shape, &place.at, pose.as_ref(), &mut looks_left);
            waiting.push(Waiting { place, pose, bounds });
        }
        Some(Nearby { reader, page, glued, waiting, parts: Vec::new() })
    }

    /// The connectors read that take part.
    pub(super) fn parts(&self) -> &[Part] {
        &self.parts
    }

    /// Whether a connector not read holds a jump code other than the page's: none that takes part does when none here does.
    pub(super) fn may_hold_a_code(&self) -> bool {
        self.waiting.iter().any(|next| whole(self.reader.number(&SheetRef::Shape(next.place.at.clone()), "ConLineJumpCode")) != 0)
    }

    /// Reads every connector within `rows_left`. `None` when their routes hold more rows, as for each way of reading below.
    pub(super) fn read_all(&mut self, rows_left: &mut usize) -> Option<()> {
        self.read(rows_left, |_| true)
    }

    /// Reads what a rebuild after `rerouted` changed needs to say which connectors it reaches, and says it ([`reached`]): the ones that changed, and those near the routes they have
    /// and the routes `old` they had. With no `old` every connector is reached, and read.
    pub(super) fn reached(
        &mut self,
        rerouted: &[u32],
        old: Option<Vec<Vec<P>>>,
        rows_left: &mut usize,
        work: &mut u64,
    ) -> Option<(BTreeSet<usize>, BTreeSet<usize>)> {
        if let Some(old) = &old {
            let changed: HashSet<u32> = rerouted.iter().copied().collect();
            self.read(rows_left, |next| changed.contains(&next.place.id))?;
            let now = self.parts.iter().filter(|part| changed.contains(&part.id)).map(|part| part.bbox);
            let boxes: Vec<Bounds> = old.iter().map(|route| extent(route)).chain(now).collect();
            self.read_near(&boxes, rows_left)?;
        } else {
            self.read_all(rows_left)?;
        }
        self.parts.sort_unstable_by_key(|part| part.stack);
        reached(&self.parts, rerouted, old, work)
    }

    /// Reads the connectors that one of the parts `carriers` may cross: a connector is written with all of its jumps, the ones far from what changed among them.
    pub(super) fn read_around(&mut self, carriers: &BTreeSet<usize>, rows_left: &mut usize) -> Option<()> {
        let boxes: Vec<Bounds> = carriers.iter().filter_map(|&i| self.parts.get(i)).map(|part| part.bbox).collect();
        self.read_near(&boxes, rows_left)
    }

    /// Reads the connectors whose route may meet one of `boxes`.
    fn read_near(&mut self, boxes: &[Bounds], rows_left: &mut usize) -> Option<()> {
        let around = boxes.iter().copied().reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
        let Some(around) = around else { return Some(()) };
        self.read(rows_left, |next| next.bounds.is_none_or(|own| overlap(around, own) && boxes.iter().any(|b| overlap(*b, own))))
    }

    /// Reads the connectors that `wanted` takes, after those read before.
    fn read(&mut self, rows_left: &mut usize, wanted: impl Fn(&Waiting) -> bool) -> Option<()> {
        let (taken, left): (Vec<Waiting>, Vec<Waiting>) = std::mem::take(&mut self.waiting).into_iter().partition(wanted);
        self.waiting = left;
        let reader = self.reader;
        for Waiting { place, pose, .. } in taken {
            let (is_glued, sheet) = (self.glued.contains(&place.id), SheetRef::Shape(place.at.clone()));
            let part = part_of(reader, self.page, place, is_glued, || pose.unwrap_or_else(|| reader.pose(&sheet)), rows_left)?;
            self.parts.extend(part);
        }
        Some(())
    }
}

/// The number a cell holds as its saved value.
fn number(cell: Option<&Cell>) -> Option<f64> {
    cell?.value.as_ref().and_then(Value::number)
}

/// A box of the page that the points of the route of `shape` are within: as far to each side of its pin as the farthest of them is, by the numbers of its own rows and its turn, whichever way
/// it is flipped. A number a shape holds is what a reader reads of it, whatever its master holds. `None` where its own rows are not all there is or do not all hold their numbers, and where
/// they are more than are looked at for one route or than `looks_left`.
fn bounds_of(reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, pose: Option<&Pose>, looks_left: &mut usize) -> Option<Bounds> {
    let sheet = SheetRef::Shape(at.clone());
    let key = SectionKey::new("Geometry", Some(0));
    let own = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(0))?;
    let layers = reader.resolver().section_layers(&sheet, &key)?;
    let (nearest, inherited) = layers.split_first()?;
    let rows = layers.iter().fold(0_usize, |rows, section| rows.saturating_add(section.rows.len()));
    if !Arc::ptr_eq(own, nearest) || own.rows.is_empty() || rows > MAX_LOOKED_AT_EACH {
        return None;
    }
    *looks_left = looks_left.checked_sub(rows)?;
    // A row the shape does not hold is its master's, and a point of the route like any other.
    let held = |row: &Row| row.key("Geometry").is_none_or(|key| own.row(&key).is_some());
    if !inherited.iter().flat_map(|section| section.rows.iter()).all(|row| held(row)) {
        return None;
    }
    let cell = |name: &str| number(shape.sheet.cell(name)).unwrap_or_else(|| reader.number(&sheet, name));
    let (pin, loc, angle) = pose
        .map_or_else(|| ((cell("PinX"), cell("PinY")), (cell("LocPinX"), cell("LocPinY")), cell("Angle")), |pose| (pose.pin, pose.loc, pose.angle));
    let mut far = (0.0_f64, 0.0_f64);
    for row in own.rows.iter().filter(|row| !row.del) {
        let point = (number(row.cells.get("X"))?, number(row.cells.get("Y"))?);
        let off = turned_reach((point.0 - loc.0, point.1 - loc.1), angle)?;
        far = (far.0.max(off.0), far.1.max(off.1));
    }
    let room = ROOM + ROOM_SHARE * (pin.0.abs() + pin.1.abs() + far.0 + far.1);
    Some((pin.0 - far.0 - room, pin.1 - far.1 - room, pin.0 + far.0 + room, pin.1 + far.1 + room))
}

/// How far to each side, across and up, a point that is `off` from the point a frame turns about can be once the frame is turned by `angle` and flipped either way or not at all. `None` past
/// the numbers there are.
fn turned_reach(off: P, angle: f64) -> Option<P> {
    let (sin, cos) = angle.sin_cos();
    let (dx, dy, sin, cos) = (off.0.abs(), off.1.abs(), sin.abs(), cos.abs());
    let reach = (dx * cos + dy * sin, dx * sin + dy * cos);
    (reach.0.is_finite() && reach.1.is_finite()).then_some(reach)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/jumps/near/tests.rs"]
mod tests;
