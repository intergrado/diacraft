//! Where a sheet is in a model, and the sheet there to change.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Shape, ShapeList, Sheet};

/// Where a sheet is in a model, by position in the lists that hold it (a position is found in constant time and says the same in the drawing and in a clone of it, and two items of a list may
/// have one `ID`).
#[derive(Clone, Debug)]
pub(crate) enum Place {
    Document,
    Style(usize),
    Master(usize),
    Page(usize),
    /// A shape of a master: the master's position and the shape's path.
    MasterShape(usize, Vec<u32>),
    /// A shape of a page: the page's position and the shape's path.
    PageShape(usize, Vec<u32>),
}

/// The sheet at `place` of `doc`, to change: what is on the way to it is copied and nothing else.
pub(crate) fn sheet_mut<'d>(doc: &'d mut Document, place: &Place) -> Option<&'d mut Sheet> {
    match place {
        Place::Document => Some(Arc::make_mut(&mut doc.sheet)),
        Place::Style(at) => Some(Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(*at)?).sheet)),
        Place::Master(at) => Some(Arc::make_mut(&mut Arc::make_mut(doc.masters.get_mut(*at)?).sheet)),
        Place::Page(at) => Some(Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(*at)?).sheet)),
        Place::MasterShape(at, path) => {
            let master = Arc::make_mut(doc.masters.get_mut(*at)?);
            Some(Arc::make_mut(&mut shape_mut(&mut master.shapes, path)?.sheet))
        }
        Place::PageShape(at, path) => {
            let page = Arc::make_mut(doc.pages.get_mut(*at)?);
            Some(Arc::make_mut(&mut shape_mut(&mut page.shapes, path)?.sheet))
        }
    }
}

/// The shape at the end of `path` in `list`, to change: one step for each place of the path (at most [`MAX_SHAPE_DEPTH`], so the recursion is as deep as the model is), copying each shape on the way.
pub(crate) fn shape_mut<'l>(list: &'l mut ShapeList, path: &[u32]) -> Option<&'l mut Shape> {
    if path.len() > MAX_SHAPE_DEPTH {
        return None;
    }
    let (first, rest) = path.split_first()?;
    let shape = Arc::make_mut(list.get_mut(usize::try_from(*first).ok()?)?);
    if rest.is_empty() { Some(shape) } else { shape_mut(&mut shape.children, rest) }
}

/// The shape at the end of `path` in `list`.
pub(crate) fn shape_at<'l>(list: &'l ShapeList, path: &[u32]) -> Option<&'l Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape: &Arc<Shape> = list.get(usize::try_from(*first).ok()?)?;
    for index in rest {
        shape = shape.children.get(usize::try_from(*index).ok()?)?;
    }
    Some(shape)
}
