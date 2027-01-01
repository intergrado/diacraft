//! The shapes of the masters whose outline, or the formulas of whose frame, are not those that the file's data was written for (item 8, and R31, item 10), and the shapes of a page
//! that stand for them.
//!
//! The file says of a shape that its outline and the formulas of its frame are its master's, with the stamps of the master's, and holds the master beside it. A master that was edited has another stamp, and
//! the file has to say the items of every shape that stands for it again, though nothing of the shape changed: a reader takes the drawn path, and numbers for the frame, of one whose stamp is another.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Master, Shape, ShapeList};

use super::Node;
use crate::ext::fingerprint::{Fp, master_frame_fp, master_geometry_fp};
use crate::ext::frame_as_master::FrameCell;
use crate::write::elements::own;
use crate::write::{WriteError, WriteWork};

/// The stamps of a shape of a master: of its outline, and of the formulas of its frame.
type Stamps = [Fp; 2];

/// The shapes of masters whose outline or frame changed, each as a shape of the drawing names it: the master, and the shape's `ID`, or none for the master's one top-level shape.
pub(super) type ChangedMasters = HashSet<Counterpart>;

/// What a shape of the drawing stands for.
type Counterpart = (u32, Option<u32>);

/// The shapes of masters whose stamps in `doc` are not those they have in `base`, the drawing of the file, those that only one of the two has among them. A step for each section, row and cell stamped.
pub(super) fn of(doc: &Document, base: &Document, work: &mut WriteWork) -> Result<ChangedMasters, WriteError> {
    let mut changed = ChangedMasters::new();
    // (The first master of an `ID` is the one the drawing's shapes find.)
    let mut now: HashMap<u32, &Master> = HashMap::with_capacity(doc.masters.len());
    for master in doc.masters.iter() {
        now.entry(master.id).or_insert(master);
    }
    let mut met: HashSet<u32> = HashSet::with_capacity(base.masters.len());
    for was in base.masters.iter().filter(|was| met.insert(was.id)) {
        let (before, after) = (stamps(was, work)?, now.get(&was.id).map(|now| stamps(now, work)).transpose()?.unwrap_or_default());
        let named = before.keys().chain(after.keys()).filter(|shape| before.get(*shape) != after.get(*shape));
        changed.extend(named.map(|shape| (was.id, *shape)));
    }
    Ok(changed)
}

/// Notes the shapes among `nodes`, a group before its members, that stand for a shape of a master in `changed`: one look in the set for each, which is a step. A line has no such item, and what a
/// group draws itself, and its frame, are in no style.
pub(super) fn mark(changed: Option<&ChangedMasters>, nodes: &mut [Node<'_>], work: &mut WriteWork) -> Result<(), WriteError> {
    let Some(changed) = changed.filter(|changed| !changed.is_empty()) else { return Ok(()) };
    work.charge_steps(nodes.len())?;
    // The master of the nearest shape at or round each node that is an instance of one.
    let mut masters: Vec<Option<u32>> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let shape = node.shape;
        let round = node.parent.and_then(|group| masters.get(group).copied().flatten());
        let stands_for = match (shape.master, shape.master_shape) {
            (Some(master), _) => Some((master, None)),
            (None, Some(member)) => round.map(|master| (master, Some(member))),
            (None, None) => None,
        };
        node.of_changed_master = stands_for.is_some_and(|named| changed.contains(&named)) && !own::is_group(shape) && !own::is_segment(shape);
        masters.push(shape.master.or(round));
    }
    Ok(())
}

/// The stamps of each shape of the master, as a shape of the drawing names it.
fn stamps(master: &Master, work: &mut WriteWork) -> Result<HashMap<Option<u32>, Stamps>, WriteError> {
    let mut found = HashMap::new();
    let mut live = master.shapes.iter().filter(|shape| !shape.del);
    if let (Some(only), None) = (live.next(), live.next()) {
        found.insert(None, stamp(only, work)?);
    }
    let mut lists: Vec<(&ShapeList, usize)> = vec![(&master.shapes, 1)];
    while let Some((list, depth)) = lists.pop() {
        for shape in list.iter() {
            if let Entry::Vacant(free) = found.entry(Some(shape.id)) {
                free.insert(stamp(shape, work)?);
            }
            if !shape.children.is_empty() && depth < MAX_SHAPE_DEPTH {
                lists.push((&shape.children, depth.saturating_add(1)));
            }
        }
    }
    Ok(found)
}

fn stamp(shape: &Arc<Shape>, work: &mut WriteWork) -> Result<Stamps, WriteError> {
    let mut size = shape.sheet.sections.len().saturating_add(FrameCell::ALL.len());
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        let cells = section.rows.iter().map(|row| row.cells.len()).fold(section.cells.len(), usize::saturating_add);
        size = size.saturating_add(section.rows.len()).saturating_add(cells);
    }
    work.charge_steps(size)?;
    Ok([master_geometry_fp(shape), master_frame_fp(shape)])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/masters_changed/tests.rs"]
mod tests;
