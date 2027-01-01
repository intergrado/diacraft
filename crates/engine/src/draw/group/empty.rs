//! A group with no members of its own and none from its master, as Convert to Group makes of a plain shape: it counts as the shape it draws.

use diacraft_doc::{Document, Resolver, Shape, ShapeRef, ShapeType, SheetRef};

use crate::draw::{Problem, Reader, shape_mut};
use crate::formatting::draws_own_figure;

use super::own::has_words;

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

/// Whether an empty group keeps itself as a plain shape: it has words, an outline of its own, two ends (a connector whose line is not seen joins shapes still), or a lock against deleting.
fn keeps_shape(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    let (worked, sheet) = (reader.worked(), SheetRef::Shape(at.clone()));
    has_words(shape)
        || draws_own_figure(worked, at)
        || reader.is_one_d(&sheet)
        || worked.number_named(&sheet, "LockDelete").is_some_and(|lock| lock != 0.0)
}

/// Makes each of the groups with no members that has words, an outline, two ends or a lock against deleting a plain shape again: its type changes and nothing else of it. → the `ID`s of the others, which Ungroup deletes.
pub(super) fn make_plain(doc: &mut Document, page: u32, empty: &[(u32, ShapeRef)]) -> Result<Vec<u32>, Problem> {
    let (plain, going): (Vec<_>, Vec<_>) = {
        let reader = Reader::new(doc);
        empty.iter().partition(|(_, at)| doc.shape(at).is_some_and(|shape| keeps_shape(&reader, at, shape)))
    };
    for (_, at) in &plain {
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.kind = ShapeType::Shape;
    }
    Ok(going.iter().map(|(id, _)| *id).collect())
}
