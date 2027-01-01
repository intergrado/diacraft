//! The shapes of the pages and masters that a walk met, and of every group in them.

use std::sync::Arc;

use diacraft_doc::{Shape, ShapeList};

use super::Weigh;

/// A list of shapes to walk, the list in the same place of the document the edit started from, and the part of the file it is in.
pub(super) type ToWalk<'a> = (&'a ShapeList, Option<&'a ShapeList>, u32);

impl Weigh {
    /// Walks the lists of `stack` and those of every group in them: a stack of lists, so that nothing recurses on the depth of a drawing.
    pub(super) fn shape_lists<'a>(&mut self, mut stack: Vec<ToWalk<'a>>) {
        while let Some((shapes, was, part)) = stack.pop() {
            if self.over() {
                return;
            }
            self.part = part;
            self.list(shapes, was, |w, shape: &'a Arc<Shape>, was: Option<&'a Arc<Shape>>| {
                if !w.take(shape, was) {
                    return;
                }
                let shared = Arc::strong_count(shape) > 1;
                w.doubting(shared, |w| w.shape_body(shape, was.map(|s| &**s)));
                if !shape.children.is_empty() {
                    stack.push((&shape.children, was.map(|s| &s.children), part));
                }
            });
        }
    }
}
