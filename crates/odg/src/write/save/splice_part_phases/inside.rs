//! The shapes of a part's pages that the scan looks inside, and the frames among them whose tables it notes.

use std::collections::HashSet;

use crate::index::PageSource;
use crate::write::paragraphs::text::has_a_look;
use crate::write::{PageDiff, changes};

/// Shapes, each by its page's place in the part and its ordinal.
type Places = HashSet<(usize, u32)>;

/// The shapes to look inside, and the frames among them with a table to write into.
pub(super) fn inside_of(pages: &[&PageDiff]) -> (Places, Places) {
    let tables: Places = pages
        .iter()
        .flat_map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            p.tables.iter().map(move |table| (at, table.ord))
        })
        .collect();
    let inside = pages
        .iter()
        .flat_map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            p.shapes
                .iter()
                .filter(|s| is_written_inside(s))
                .map(move |s| (at, s.ord))
                .chain(p.survivors.iter().filter(|(id, _)| p.target_poses.contains_key(id)).map(move |(_, ord)| (at, *ord)))
                .chain(p.faces.iter().filter_map(|edit| edit.words.as_ref()).map(move |words| (at, words.face)))
        })
        .chain(tables.iter().copied())
        .collect();
    (inside, tables)
}

/// Whether the save may write something inside the element of the changed shape: the scan then looks into it.
fn is_written_inside(change: &changes::compare::ShapeDiff) -> bool {
    let parts = [
        change.text.is_some(),
        change.geo.is_some(),
        change.alt.is_some(),
        change.glue_rows.is_some(),
        change.flip.is_some(),
        change.extrusion.is_some(),
    ];
    parts.contains(&true) || has_a_look(change.tier2.as_ref())
}
