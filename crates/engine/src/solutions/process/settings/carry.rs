//! The settings of other programs that a cut or a copy takes with its shapes: what goes into the clipboard's shapes format, and what a paste gives the shapes it made.
//!
//! A shape carries the row that names its entry, and the entries stand in DiaCraft's data of its drawing. So a copy takes the entries that its shapes name, and those that a `names` of one
//! leads to. **A fragment is hostile**: a paste measures each entry before it goes into a drawing. Nothing here puts a value, a text or the name of an element into a note.

mod arrive;
mod measure;
mod rows;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, RawNode, Shape};
use diacraft_native::fragment::SETTINGS_CHILD;

use super::Store;
use super::named::reached;
use crate::draw::Problem;

/// Puts into `into`, the drawing of a fragment, the entries of `from` that `shapes` and their members name and those that these lead to, each once, in the order `from` holds them. No entry of
/// a page and none of the drawing goes: a selection has no page.
pub(crate) fn put_into(into: &mut Document, from: &Document, shapes: &[Arc<Shape>]) {
    let store = Store::of(from);
    let mut wanted = Vec::new();
    for shape in shapes {
        for member in std::iter::once(shape).chain(shape.children.walk().map(|(member, _)| member)).filter(|member| !member.del) {
            wanted.extend(super::holder::key_in(&member.sheet));
        }
    }
    let kept = reached(&store, wanted);
    let entries: Vec<RawNode> = store.in_order().filter(|(key, _)| kept.contains(*key)).map(|(_, entry)| RawNode::Element(entry.clone())).collect();
    if !entries.is_empty() {
        into.set_diacraft_child_as_given(SETTINGS_CHILD, Some(entries));
    }
}

/// Gives the shapes that a paste put on page `page` of `doc` the entries that they name. `from` is what the copy holds of its drawing, `copies` holds for each time the shapes were copied the
/// number of the copy of each, and `foreign` says that the copy was read from another drawing. An entry the drawing lacks is added. One it has under the same key with the same content is not
/// added again. With other content it gets a key of its own, and the rows and each `names` that led to it follow. A row that is empty, or names an entry that neither has, goes. The count of
/// shapes that lost settings goes into `notes`.
///
/// # Errors
/// The page is gone.
pub(crate) fn paste(
    doc: &mut Document,
    page: u32,
    from: &Document,
    foreign: bool,
    copies: &[HashMap<u32, u32>],
    notes: &mut Vec<String>,
) -> Result<(), Problem> {
    // The data of a newer version is left as it is, and a copy of this drawing's shapes still names it.
    if doc.diacraft_is_of_another_version() && !foreign {
        return Ok(());
    }
    let pasted: HashSet<u32> = copies.iter().flat_map(HashMap::values).copied().collect();
    let naming = rows::naming_of(doc, page, &pasted);
    if naming.is_empty() {
        return Ok(());
    }
    let wanted: Vec<&str> = naming.iter().filter_map(|row| row.key.as_deref()).collect();
    let arrived = arrive::take_in(doc, from, &wanted);
    let lost: BTreeSet<u32> = rows::settle(doc, page, &naming, &arrived);
    if !lost.is_empty() {
        notes.push(left_behind(lost.len()));
    }
    Ok(())
}

/// The words of the note for `shapes` shapes that lost settings.
fn left_behind(shapes: usize) -> String {
    crate::counted!(
        shapes,
        "The settings of another program on {n} shape did not come along.",
        "The settings of other programs on {n} shapes did not come along.",
    )
}
