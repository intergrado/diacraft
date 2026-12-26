//! The shapes of a part with the foreign data that a save gives some of them.

use std::sync::Arc;

use diacraft_doc::{ForeignData, MAX_SHAPE_DEPTH, Shape, ShapeList};

use crate::write::{R, WriteError};

/// `list` with the foreign data that `given` has for a shape, a member at any depth among them, in the place of the shape's own. `None` when it has none for any. **Only those shapes are copied, and
/// the groups that hold them**: every other shape is the model's. `depth` is how many shapes are above the list; past the model's cap of nesting it is an error and not a recursion.
pub(in crate::write) fn attached(
    list: &ShapeList,
    depth: usize,
    given: &mut impl FnMut(&Arc<Shape>) -> R<Option<ForeignData>>,
) -> R<Option<ShapeList>> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(WriteError::Limit("levels of nested shapes"));
    }
    let mut out: Option<ShapeList> = None;
    for (at, shape) in list.iter().enumerate() {
        let mut copy: Option<Shape> = None;
        if let Some(foreign) = given(shape)? {
            copy.insert(Shape::clone(shape)).foreign = Some(Arc::new(foreign));
        }
        if !shape.children.is_empty()
            && let Some(members) = attached(&shape.children, depth.saturating_add(1), given)?
        {
            copy.get_or_insert_with(|| Shape::clone(shape)).children = members;
        }
        if let Some(copy) = copy {
            let out = out.get_or_insert_with(|| list.clone());
            out.set(at, Arc::new(copy)).map_err(|_| WriteError::Mismatch("a shape of the list went away"))?;
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/from_model/attached/tests.rs"]
mod tests;
