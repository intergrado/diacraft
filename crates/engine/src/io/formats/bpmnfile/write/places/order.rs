//! The order on the plane: the pools, each followed by its lanes; then the other shapes in drawing order, a sub-process before what it holds and an activity before its
//! attached events; then the edges in drawing order. The order on the plane is the stacking order, so that drawing order is the order of the page's list, a group before its members.

use std::collections::HashMap;

use diacraft_bpmn::write::model::Key;
use diacraft_doc::{Owner, Page, ShapeRef};
use diacraft_sort::SharedSort as _;

use super::wanted::{Kind, PageWanted, Wanted};

/// Where each shape of a page is and its place in the drawing order.
pub(super) struct Drawn {
    shapes: HashMap<u32, (ShapeRef, usize)>,
}

impl Drawn {
    /// One walk of the page's shapes, members after their group, at most as many as a page holds.
    pub(super) fn of(page: &Page) -> Drawn {
        let owner = Owner::Page(page.id);
        let mut shapes = HashMap::new();
        let mut stack: Vec<(Vec<u32>, &diacraft_doc::Shape)> =
            page.shapes.iter().enumerate().filter_map(|(k, shape)| Some((vec![u32::try_from(k).ok()?], shape.as_ref()))).collect();
        stack.reverse();
        while let Some((path, shape)) = stack.pop() {
            if shapes.len() >= diacraft_doc::MAX_SHAPES_PER_PAGE {
                break;
            }
            let mut members: Vec<(Vec<u32>, &diacraft_doc::Shape)> = shape
                .children
                .iter()
                .enumerate()
                .filter_map(|(k, member)| {
                    let mut at = path.clone();
                    at.push(u32::try_from(k).ok()?);
                    Some((at, member.as_ref()))
                })
                .collect();
            members.reverse();
            stack.append(&mut members);
            let rank = shapes.len();
            shapes.insert(shape.id, (ShapeRef { owner, path }, rank));
        }
        Drawn { shapes }
    }

    /// The shape of the page with the `ID` `id`.
    pub(super) fn at(&self, id: u32) -> Option<&ShapeRef> {
        self.shapes.get(&id).map(|(at, _)| at)
    }

    fn rank(&self, id: u32) -> usize {
        self.shapes.get(&id).map_or(usize::MAX, |(_, rank)| *rank)
    }
}

/// Puts the shapes of `page` and its edges in the order of the plane.
pub(super) fn arrange(drawn: &Drawn, page: &mut PageWanted) {
    let shapes = std::mem::take(&mut page.shapes);
    let (mut pools, others): (Vec<Wanted>, Vec<Wanted>) = shapes.into_iter().partition(|shape| matches!(shape.kind, Kind::Pool | Kind::Lane));
    page.lines.shared_sort_by_key(|line| drawn.rank(line.shape));
    pools.shared_sort_by_key(|shape| drawn.rank(shape.shape));
    page.shapes = with_lanes(pools, &page.pools);
    page.shapes.extend(stacked(drawn, others));
}

/// The pools in their order, each with its lanes after it, and the lanes of no pool last.
fn with_lanes(shapes: Vec<Wanted>, pools: &[(u32, Vec<u32>)]) -> Vec<Wanted> {
    let (frames, lanes): (Vec<Wanted>, Vec<Wanted>) = shapes.into_iter().partition(|shape| shape.kind == Kind::Pool);
    let mut lanes: Vec<Option<Wanted>> = lanes.into_iter().map(Some).collect();
    let places: HashMap<u32, usize> = lanes.iter().enumerate().filter_map(|(k, lane)| Some((lane.as_ref()?.shape, k))).collect();
    let own: HashMap<u32, &[u32]> = pools.iter().map(|(frame, lanes)| (*frame, lanes.as_slice())).collect();
    let mut out = Vec::new();
    for frame in frames {
        let held = own.get(&frame.shape).copied().unwrap_or_default();
        out.push(frame);
        out.extend(held.iter().filter_map(|id| lanes.get_mut(*places.get(id)?)?.take()));
    }
    out.extend(lanes.into_iter().flatten());
    out
}

/// The other shapes in drawing order, each sub-process moved before the first of what it holds (outermost first when several move to the same
/// place) and each attached event after its activity.
fn stacked(drawn: &Drawn, shapes: Vec<Wanted>) -> Vec<Wanted> {
    let places: HashMap<Key, usize> = shapes.iter().enumerate().map(|(k, shape)| (shape.key, k)).collect();
    let mut rank: Vec<(usize, usize)> = shapes.iter().map(|shape| (drawn.rank(shape.shape), 1)).collect();
    // Deepest first: a sub-process is listed before those inside it, so that the walk goes backward.
    for k in (0..shapes.len()).rev() {
        let holds = shapes.get(k).map_or(&[][..], |shape| shape.holds.as_slice());
        let first = holds.iter().filter_map(|key| rank.get(*places.get(key)?)).min().copied();
        if let (Some(first), Some(own)) = (first, rank.get_mut(k))
            && first < *own
        {
            *own = (first.0, 0);
        }
    }
    for (k, shape) in shapes.iter().enumerate() {
        let Some(activity) = shape.attached_to.and_then(|key| rank.get(*places.get(&key)?)).copied() else { continue };
        if let Some(own) = rank.get_mut(k)
            && *own < activity
        {
            *own = (activity.0, activity.1.saturating_add(1));
        }
    }
    let mut ranked: Vec<((usize, usize), usize, Wanted)> =
        shapes.into_iter().zip(rank).enumerate().map(|(k, (shape, rank))| (rank, k, shape)).collect();
    ranked.shared_sort_by_key(|(rank, k, _)| (*rank, *k));
    ranked.into_iter().map(|(_, _, shape)| shape).collect()
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/places/order/tests.rs"]
mod tests;
