//! The shapes of a page that an edit left other than it found them, told by what the edit copied.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Owner, Shape, ShapeList, ShapeRef};

/// What is asked of each shape that is another copy than before: the shape as it was, and as it is.
pub(in crate::draw) type Asked<'a> = &'a mut dyn FnMut(&Shape, &Shape) -> bool;

/// The shapes of the list `new` of `owner`, and of the groups in it, of which `asked` says yes: it is asked of each that is another copy than the one it was in `old`, in the order of the list, a group before
/// its members. **What is the same allocation in both is passed over** (a chunk of a list, a shape), so this reads what the edit copied and nothing else. A shape that `old` has not is left out.
pub(in crate::draw) fn changed_shapes(old: &ShapeList, new: &ShapeList, owner: Owner, asked: Asked<'_>) -> Vec<ShapeRef> {
    let mut out = Vec::new();
    compare(old, new, owner, asked, &mut Vec::new(), &mut out);
    out
}

/// [`changed_shapes`] for one list of shapes and their members, at most [`MAX_SHAPE_DEPTH`] deep. A shape is compared with the one in its place before when that has its `ID`, and else with the one
/// of its `ID` among the chunks the edit did not share (a shape taken out of a list, or put in another order, moves those after it).
fn compare(old: &ShapeList, new: &ShapeList, owner: Owner, asked: Asked<'_>, path: &mut Vec<u32>, out: &mut Vec<ShapeRef>) {
    if old.is_same_list_as(new) || path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    let (was, now) = (old.chunk_arcs(), new.chunk_arcs());
    let mut elsewhere: Option<HashMap<u32, &Arc<Shape>>> = None;
    let mut place = 0_usize;
    for (k, chunk) in now.iter().enumerate() {
        let earlier = was.get(k);
        if !earlier.is_some_and(|e| Arc::ptr_eq(e, chunk)) {
            for (offset, shape) in chunk.iter().enumerate() {
                let found = match earlier.and_then(|e| e.get(offset)).filter(|e| e.id == shape.id) {
                    Some(here) => Some(here),
                    None => elsewhere.get_or_insert_with(|| by_id(was, now)).get(&shape.id).copied(),
                };
                let Some(earlier_shape) = found.filter(|e| !Arc::ptr_eq(e, shape)) else { continue };
                let Ok(step) = u32::try_from(place.saturating_add(offset)) else { return };
                path.push(step);
                if asked(earlier_shape, shape) {
                    out.push(ShapeRef { owner, path: path.clone() });
                }
                compare(&earlier_shape.children, &shape.children, owner, asked, path, out);
                path.pop();
            }
        }
        place = place.saturating_add(chunk.len());
    }
}

/// The shapes of the chunks of `was` that `now` does not hold in the same place, by `ID`: the first of two that have one `ID`.
fn by_id<'a>(was: &'a [Arc<Vec<Arc<Shape>>>], now: &[Arc<Vec<Arc<Shape>>>]) -> HashMap<u32, &'a Arc<Shape>> {
    let mut out = HashMap::new();
    for (k, chunk) in was.iter().enumerate() {
        if now.get(k).is_some_and(|n| Arc::ptr_eq(n, chunk)) {
            continue;
        }
        for shape in chunk.iter() {
            out.entry(shape.id).or_insert(shape);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/changed_shapes/tests.rs"]
mod tests;
