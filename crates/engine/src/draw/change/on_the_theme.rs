//! **A changed shape goes on following the theme of its page** (`docs/commands/shapes.md`). An instance follows it through the shape of its master, and the new master's may not. So the
//! shapes that followed it and do not once they are changed are given it as a shape dropped on the page is.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::{Changed, Ids, MAX_CHANGED_SHAPES, Replacement, change_with};
use crate::draw::Problem;
use crate::draw::page_index::find_shape;
use crate::theme::{new_shapes, reads_theme_style, selection_of};

/// Changes the shapes `ids` of a page to the master `to`, in one edit of the document the caller makes on a copy, each taking a new `ID`.
/// `above` is the highest `ID` the session has given on the page, as for a drop.
pub fn change_shapes(doc: &mut Document, page: u32, ids: &[u32], to: &Replacement<'_>, above: u32) -> Result<Changed, Problem> {
    let has_a_theme = selection_of(doc, page).is_some_and(|selected| selected.is_themed());
    // (More shapes than a change takes are refused before any is changed.)
    let asked = ids.iter().copied().take(if has_a_theme { MAX_CHANGED_SHAPES } else { 0 });
    let followed: HashSet<u32> = asked.filter(|id| follows(doc, page, *id)).collect();
    let made = change_with(doc, page, ids, to, above, Ids::New)?;
    let now = made.renumbered.iter().filter(|(was, _)| followed.contains(was)).map(|(_, now)| *now);
    let lost: Vec<u32> = now.filter(|id| !follows(doc, page, *id)).collect();
    if !lost.is_empty() {
        new_shapes(doc, page, &lost, true)?;
    }
    Ok(made)
}

/// Whether the shape `id` of `page`, or a shape inside it, follows the theme.
fn follows(doc: &Document, page: u32, id: u32) -> bool {
    find_shape(doc, page, id).and_then(|at| doc.shape(&at)).is_some_and(|shape| reads_theme_style(doc, shape))
}
