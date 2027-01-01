//! The way to a shape of a list of shapes: its place, and in a group the group's place before it.

use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Shape, ShapeList};

/// Calls `visit` with the way to each shape of `shapes` and the shape, those in groups after the group, no deeper than the model allows.
pub(crate) fn each_shape(shapes: &ShapeList, mut visit: impl FnMut(&[u32], &Shape)) {
    let mut lists: Vec<(&ShapeList, usize)> = vec![(shapes, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(list) = lists.last_mut() {
        let (shapes, at) = *list;
        let Some(shape) = shapes.get(at) else {
            lists.pop();
            continue;
        };
        list.1 = at.saturating_add(1);
        path.truncate(lists.len().saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        visit(&path, shape);
        if lists.len() < MAX_SHAPE_DEPTH {
            lists.push((&shape.children, 0));
        }
    }
}

/// The shape at the end of the way `path` in `shapes`, to change.
pub(crate) fn shape_mut<'s>(shapes: &'s mut ShapeList, path: &[u32]) -> Option<&'s mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(shapes.get_mut(usize::try_from(*first).ok()?)?);
    for at in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*at).ok()?)?);
    }
    Some(shape)
}
