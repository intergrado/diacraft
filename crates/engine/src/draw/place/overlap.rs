//! Overlapping shapes: which top-level shapes of a page cover an area together, for the DiaCraft Rule Set's `OverlappingShapes`.
//!
//! **What is paired.** Two shapes overlap when both are top-level, two-dimensional, on the same foreground page, and the areas the page shows of them share more than
//! [`MIN_SHARED_AREA`] square inches. A shape's area is its own closed outlines and those of its members at every depth, as one ([`walk`], [`area`]): a group whose figure is in its parts, as a BPMN Task is,
//! is measured by them. An outline is read as the shape operations read it (`crate::draw::shapeops`: its shown `Geometry` sections through its pose and its groups', so a turned or flipped shape is
//! measured where it lies on the page), and the area two shapes share is the path library's (`craft-pathops`). An open path covers no area and so takes no part; a shape's fill being none does not
//! matter. **Never paired:** a one-dimensional shape (a connector, a line), a guide, a deleted shape, a BPMN Group, two members of one group (they are no candidates), and the pairs of [`Apart`]: a container or
//! list with what it holds, a callout with its target, the parts of one flowchart or pool, an event with the activity it is attached to, and a shape glued by its pin with the shape it is glued to. A
//! shape on a locked layer is measured.
//!
//! **What it costs.** The boxes are sorted by their left sides and swept, so two shapes whose boxes share no more than [`MIN_SHARED_AREA`] are never measured, and the outlines of a group are united
//! only when its box meets another's, once for a page. At most [`MAX_PAIRS`] pairs are measured by the path library for a page and at most [`walk::MAX_PARTS`] shapes are read for their outlines;
//! a page that needs more is cut and says so. A pair is not measured again when both its shapes are found already.

mod apart;
mod area;
mod walk;

use std::collections::HashSet;

use apart::Apart;
use area::Item;
use diacraft_doc::{Document, Owner, ShapeRef, ShapeType, SheetRef};

use crate::draw::read::Reader;
use crate::draw::shapeops;
use crate::solutions::process::graph::ElementKind;
use walk::{MAX_PARTS, Walk};

/// The least area two shapes share to overlap, in square inches (0.01).
pub const MIN_SHARED_AREA: f64 = 0.01;

/// The most pairs of shapes the path library measures for one page.
pub const MAX_PAIRS: usize = 200_000;

/// The shapes of a page that overlap another, and whether the page needed more than the check measures.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// The `ID`s of the shapes that overlap another shape, in the page's drawing order.
    pub shapes: Vec<u32>,
    /// The page held more pairs of shapes than [`MAX_PAIRS`], or more shapes than are read, and what was left of it was not looked at.
    pub cut: bool,
    /// The shapes of a page that was cut whose pairs were not all measured and that were not found to overlap.
    pub left: Vec<u32>,
}

/// What the page check works on: the shapes that take part, the pairs that are never measured, and the shapes that were not read.
struct Prepared {
    items: Vec<Item>,
    never: Apart,
    unread: Vec<u32>,
}

/// Finds the shapes of the page that take part, with what they show (see the module documentation), reading at most `parts` shapes for it.
fn prepare(doc: &Document, page: u32, parts: usize) -> Option<Prepared> {
    let p = doc.page(page)?;
    let owner = Owner::Page(page);
    let reader = Reader::new(doc);
    let mut candidates: Vec<(u32, ShapeRef)> = Vec::new();
    for (i, shape) in p.shapes.iter().enumerate() {
        let Ok(index) = u32::try_from(i) else { break };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        let at = ShapeRef::top(owner, index);
        let sheet = SheetRef::Shape(at.clone());
        // A BPMN Group is an outline drawn round or across other elements on purpose.
        if reader.is_one_d(&sheet) || ElementKind::of(&reader, &sheet) == Some(ElementKind::Group) {
            continue;
        }
        candidates.push((shape.id, at));
    }
    let (items, unread) = Walk::new(doc, page, parts).items(&candidates);
    let never = Apart::read(doc, page, &candidates);
    Some(Prepared { items, never, unread })
}

/// Whether the two shapes share more than [`MIN_SHARED_AREA`]: the area of a group is made here, the first time it is asked for.
fn areas_share(a: &Item, b: &Item) -> bool {
    a.area().zip(b.area()).and_then(|(a, b)| shapeops::shared_area(a, b)).is_some_and(|area| area > MIN_SHARED_AREA)
}

/// Whether the boxes of two shapes share more than [`MIN_SHARED_AREA`]: the least a pair needs to be measured at all.
fn boxes_share(a: &Item, b: &Item) -> bool {
    let (w, h) = (a.bounds.x1.min(b.bounds.x1) - a.bounds.x0.max(b.bounds.x0), a.bounds.y1.min(b.bounds.y1) - a.bounds.y0.max(b.bounds.y0));
    w > 0.0 && h > 0.0 && w * h > MIN_SHARED_AREA
}

/// The shapes of the page `page` that overlap another shape.
pub(crate) fn overlapping(doc: &Document, page: u32) -> Found {
    overlapping_within(doc, page, MAX_PAIRS)
}

/// [`overlapping`] for a check that measures at most `most` pairs.
fn overlapping_within(doc: &Document, page: u32, most: usize) -> Found {
    overlapping_capped(doc, page, most, MAX_PARTS)
}

/// [`overlapping`] for a check that measures at most `most` pairs and reads at most `parts` shapes.
fn overlapping_capped(doc: &Document, page: u32, most: usize, parts: usize) -> Found {
    let Some(Prepared { items, never, unread }) = prepare(doc, page, parts) else { return Found::default() };
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| {
        let (x, y) = (items.get(*a).map_or(0.0, |i| i.bounds.x0), items.get(*b).map_or(0.0, |i| i.bounds.x0));
        x.total_cmp(&y)
    });
    let mut flagged: HashSet<u32> = HashSet::new();
    let (mut pairs, mut cut) = (0_usize, !unread.is_empty());
    let mut unfinished = order.len();
    'sweep: for (place, a) in order.iter().enumerate() {
        let Some(first) = items.get(*a) else { continue };
        for b in order.iter().skip(place + 1) {
            let Some(second) = items.get(*b) else { continue };
            // Sorted by the left side: every shape after this one starts at or past the right side of the first, so none shares an area with it.
            if second.bounds.x0 >= first.bounds.x1 {
                break;
            }
            if (flagged.contains(&first.id) && flagged.contains(&second.id)) || !boxes_share(first, second) || never.has(first.id, second.id) {
                continue;
            }
            if pairs >= most {
                cut = true;
                unfinished = place;
                break 'sweep;
            }
            pairs += 1;
            if areas_share(first, second) {
                flagged.insert(first.id);
                flagged.insert(second.id);
            }
        }
    }
    let shapes = items.iter().map(|i| i.id).filter(|id| flagged.contains(id)).collect();
    // The shapes from the place the sweep stopped at, in its order, had pairs left to measure.
    let mut left: Vec<u32> = order.iter().skip(unfinished).filter_map(|&at| items.get(at)).map(|i| i.id).filter(|id| !flagged.contains(id)).collect();
    left.extend(unread);
    Found { shapes, cut, left }
}

/// The shapes of the page `page` that overlap the shape `id`, in the page's drawing order: what Select Both selects with it.
pub(crate) fn overlapping_with(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(Prepared { items, never, .. }) = prepare(doc, page, MAX_PARTS) else { return Vec::new() };
    let Some(mine) = items.iter().find(|i| i.id == id) else { return Vec::new() };
    items
        .iter()
        .filter(|other| other.id != id && boxes_share(mine, other) && !never.has(mine.id, other.id))
        .filter(|other| areas_share(mine, other))
        .map(|other| other.id)
        .collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/place/overlap/tests.rs"]
mod tests;
