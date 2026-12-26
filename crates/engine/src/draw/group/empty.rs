//! A group with no members of its own and none from its master, as Convert to Group makes of a plain shape: it counts as the shape it draws.

use diacraft_doc::{Document, Resolver, Shape, ShapeRef, ShapeType};

use crate::draw::{Problem, Reader, shape_mut};

/// Whether the shape at `at` holds members, its own or the ones its master gives a group (`Resolver::effective_members`).
pub(crate) fn has_members(resolver: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    !shape.children.is_empty() || shape.kind == ShapeType::Group && resolver.effective_members(at).is_some_and(|members| !members.is_empty())
}

/// The shapes among `shapes` that are groups with no members.
pub(super) fn among(doc: &Document, shapes: &[(u32, ShapeRef)]) -> Vec<(u32, ShapeRef)> {
    let reader = Reader::new(doc);
    let empty = |at: &ShapeRef| doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group && !has_members(reader.resolver(), at, shape));
    shapes.iter().filter(|(_, at)| empty(at)).cloned().collect()
}

/// Makes each of the groups with no members a plain shape again: its type changes and nothing else of it.
pub(super) fn make_plain(doc: &mut Document, page: u32, empty: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    for (_, at) in empty {
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.kind = ShapeType::Shape;
    }
    Ok(())
}
