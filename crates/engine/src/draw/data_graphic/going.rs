//! Which data graphics go with the shapes a command takes: what a delete, a move and a copy take along.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Owner, ShapeRef};
use diacraft_sort::SharedSort as _;

use super::{Found, graphics_on, subtree_ids};
use crate::draw::Problem;

/// The graphics a delete takes along.
#[derive(Debug, Default)]
pub(in crate::draw) struct Going {
    pub paths: Vec<Vec<u32>>,
    pub gone: BTreeSet<u32>,
}

/// The graphics that show one of the shapes in `gone` and are not among them: what a delete and a move take off the page with them.
pub(in crate::draw) fn delete_extra(doc: &Document, page: u32, gone: &BTreeSet<u32>) -> Result<Going, Problem> {
    let mut going = Going::default();
    for g in going_with(doc, page, gone)? {
        going.gone.extend(subtree_ids(g.shape));
        going.paths.push(g.path);
    }
    Ok(going)
}

/// The shapes to copy with the graphics that show any of them or what is inside them, in document order. A graphic inside a group that is not copied is copied from it, and one inside
/// a copied shape is copied with that shape.
pub(in crate::draw) fn with_graphics(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let copied: BTreeSet<u32> = shapes.iter().filter_map(|(_, at)| doc.shape(at)).flat_map(|s| subtree_ids(s)).collect();
    let more: Vec<(u32, ShapeRef)> =
        going_with(doc, page, &copied)?.into_iter().map(|g| (g.id, ShapeRef { owner: Owner::Page(page), path: g.path })).collect();
    if more.is_empty() {
        return Ok(shapes);
    }
    let mut out = shapes;
    out.extend(more);
    out.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok(out)
}

/// The graphics of page `page` that show one of the shapes `of` and are not among them, at any depth, in document order: the one answer to which graphics go with shapes.
fn going_with<'a>(doc: &'a Document, page: u32, of: &BTreeSet<u32>) -> Result<Vec<Found<'a>>, Problem> {
    if of.is_empty() {
        return Ok(Vec::new());
    }
    let mut graphics = graphics_on(doc, page)?;
    graphics.retain(|g| !of.contains(&g.id) && g.host.is_some_and(|h| of.contains(&h)));
    Ok(graphics)
}
