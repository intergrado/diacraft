//! The links of a page's shapes, as a file of pages (a web page, a published PDF) reads them: every shape of a page, the link its drawing
//! carries and where that link leads.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Shape, ShapeRef};

use crate::draw::links::{self, Link, Target};

/// Where a link that a file can hold leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// A web, FTP or mail address, as a follow writes it.
    Address(String),
    /// A page of the drawing.
    Page(u32),
    /// A shape of a page of the drawing.
    Shape { page: u32, shape: u32 },
}

/// Where `link` leads; `None` for a link no file holds: an address no click follows, or a link of the drawing that does not resolve.
pub(crate) fn destination(doc: &Document, link: &Link) -> Option<Destination> {
    match links::resolve(doc, link).ok()? {
        Target::Web { url } | Target::Mail { url } => {
            // The window's last look at an address, as a click gives it: written as a follow writes it.
            links::check_opening(&url).ok()?;
            Some(Destination::Address(url))
        }
        Target::Page { page } => Some(Destination::Page(page)),
        Target::Shape { page, shape } => Some(Destination::Shape { page, shape }),
    }
}

/// The link a shape's drawing carries: the one marked `Default`, else the first by `SortKey` and then by order among those that
/// are not hidden, else the first.
pub(crate) fn default_link(found: &[Link]) -> Option<usize> {
    found.iter().position(|l| l.default).or_else(|| links::menu_order(found).first().copied()).or_else(|| (!found.is_empty()).then_some(0))
}

/// Calls `visit` with each shape of `page` that is not deleted, in document order, a group before its members, at most
/// [`MAX_SHAPES_PER_PAGE`] shapes and [`MAX_SHAPE_DEPTH`] deep.
pub(crate) fn each_shape<'d>(page: &'d Page, mut visit: impl FnMut(ShapeRef, &'d Arc<Shape>)) {
    let owner = Owner::Page(page.id);
    // Depth first, in document order: the stack pops the last pushed first, so each level is pushed in reverse.
    let mut pending: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
    for (at, shape) in page.shapes.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
        pending.push((ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX)), shape));
    }
    let mut visited = 0usize;
    while let Some((at, shape)) = pending.pop() {
        visited += 1;
        if visited > MAX_SHAPES_PER_PAGE {
            break;
        }
        if shape.del {
            continue;
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            for (i, child) in shape.children.iter().enumerate().collect::<Vec<_>>().into_iter().rev() {
                pending.push((at.child(u32::try_from(i).unwrap_or(u32::MAX)), child));
            }
        }
        visit(at, shape);
    }
}
