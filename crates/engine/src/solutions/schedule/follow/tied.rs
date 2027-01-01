//! The shapes that belong to a timeline or to the frame of a chart, found through the page's index, and what each of them is.

use diacraft_doc::{CHUNK, Document, Owner, ShapeRef};

use super::leader::Leader;
use crate::draw::{Reader, page_index};
use crate::schedule::parts::ties;
use crate::stencil;

/// The shapes that name the leader `id`, which stands at `at` of `page`, each with its place: those beside it and, for a timeline in a group, those of the page too, as a milestone dropped on it is. A
/// shape in another group is left where it is. Only the chunks that hold a shape which names a timeline or a chart are read (`PageIndex::chunks_with_owned`).
pub(super) fn tied(doc: &Document, page: u32, at: &ShapeRef, id: u32, leader: Leader) -> Vec<(u32, ShapeRef)> {
    let holder = at.path.split_last().map_or(&[][..], |(_, up)| up);
    let mut found = Vec::new();
    find_in(doc, page, holder, (leader.row(), id), &mut found);
    if leader == Leader::Timeline && !holder.is_empty() {
        find_in(doc, page, &[], (leader.row(), id), &mut found);
    }
    found
}

/// The id of the built-in master that the shape at `at` is an instance of.
pub(super) fn built_in(reader: &Reader<'_>, at: &ShapeRef) -> Option<&'static str> {
    let master = reader.resolver().shape(at)?.master?;
    stencil::known_master(reader.resolver().master(master)?).map(|(_, master)| master.id)
}

/// Adds to `found` the shapes of the list of the group at `holder`, or of the page for an empty path, whose `User` row `row` names the shape `id`.
fn find_in(doc: &Document, page: u32, holder: &[u32], (row, id): (&str, u32), found: &mut Vec<(u32, ShapeRef)>) {
    let owner = Owner::Page(page);
    let list = if holder.is_empty() {
        doc.page(page).map(|page| &page.shapes)
    } else {
        doc.shape(&ShapeRef { owner, path: holder.to_vec() }).map(|group| &group.children)
    };
    let Some(list) = list else { return };
    for chunk in page_index::ask(|index| index.chunks_with_owned(list, holder.len().saturating_add(1))) {
        let first = chunk.saturating_mul(CHUNK);
        for place in first..first.saturating_add(CHUNK) {
            let (Some(shape), Ok(step)) = (list.get(place), u32::try_from(place)) else { break };
            if !shape.del && ties(&shape.sheet).iter().any(|(name, named, _)| *name == row && *named == id) {
                found.push((shape.id, ShapeRef { owner, path: holder.iter().copied().chain([step]).collect() }));
            }
        }
    }
}
