//! The shapes that a page of the file reads as, by the ordinals of their elements, found when a changed shape first asks.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Page, Shape, ShapeList};

use super::Node;
use crate::index::PageShapes;
use crate::write::{WriteError, WriteWork};

/// The shapes that a page of the file reads as. The baseline of a page that a save of the session made or changed is the model as that save had it, and what the session knows of a shape there is not
/// what the file holds: a shape that the session made has no element, and one that a save wrote as another element has its old one. The file says it, which every save reads again.
#[derive(Default)]
pub(super) struct FileShapes<'a> {
    /// The page of the file. `None` where it is the baseline, whose shapes say their elements themselves.
    page: Option<&'a Page>,
    by_ordinal: Option<HashMap<u32, &'a Shape>>,
}

impl<'a> FileShapes<'a> {
    /// The shapes of `page`, the page of the file where the baseline is another.
    pub(super) fn of_page(page: Option<&'a Page>) -> FileShapes<'a> {
        FileShapes { page, by_ordinal: None }
    }

    /// The shape that the element of the pair of `base` and `doc` reads as, `index` being the index of that reading: `None` where the baseline shape says its element itself ([`FileShapes::at`]), and for
    /// a pair of which no cell differs, which asks nothing of its element.
    pub(super) fn of(
        &mut self,
        (base, doc): (&Node<'_>, &Node<'_>),
        index: &PageShapes,
        work: &mut WriteWork,
    ) -> Result<Option<&'a Shape>, WriteError> {
        if Arc::ptr_eq(&base.shape.sheet, &doc.shape.sheet) { Ok(None) } else { self.at(doc.ord, index, work) }
    }

    /// The shape that the element numbered `ordinal` reads as, `index` being the index of that reading: `None` where the baseline is the file's own page, and for an element that is no shape of the
    /// drawing. The shapes of the page are looked at once, each counted.
    pub(super) fn at(&mut self, ordinal: u32, index: &PageShapes, work: &mut WriteWork) -> Result<Option<&'a Shape>, WriteError> {
        let Some(page) = self.page else { return Ok(None) };
        if self.by_ordinal.is_none() {
            work.charge_steps(index.modelled())?;
            self.by_ordinal = Some(by_ordinal(page, index)?);
        }
        Ok(self.by_ordinal.as_ref().and_then(|shapes| shapes.get(&ordinal)).copied())
    }
}

/// Every shape of the page and of its groups by the ordinal that `index` gives it: a stack of the lists still to look at, so that no input makes the walk recurse.
fn by_ordinal<'a>(page: &'a Page, index: &PageShapes) -> Result<HashMap<u32, &'a Shape>, WriteError> {
    let starved = |held: usize| WriteError::Limit { what: "memory for the shapes a page of the file reads as", max: held as u64 };
    let mut shapes: HashMap<u32, &'a Shape> = HashMap::new();
    shapes.try_reserve(index.modelled()).map_err(|_| starved(index.modelled()))?;
    let mut lists: Vec<&'a ShapeList> = vec![&page.shapes];
    while let Some(list) = lists.pop() {
        for shape in list.iter() {
            if let Some(ordinal) = index.ordinal(shape.id) {
                shapes.insert(ordinal, shape);
            }
            if !shape.children.is_empty() {
                lists.push(&shape.children);
            }
        }
    }
    Ok(shapes)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/file_shapes/tests.rs"]
mod tests;
