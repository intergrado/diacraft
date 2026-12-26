//! A shape that a command makes shows the values of its fields at once. A drop (of one shape, a group, several shapes of a master), a paste, a duplicate, a copy of a
//! page, a change of shape and a builder that places masters make shapes whose `fld`s may hold no text yet (a built-in master's holds none) or a text of another place (a copy's page number,
//! `ID` or name). When the edit ends, **the fields of the shapes it made are worked out, in its own undo step, with the session's clock and file**, as `text.update_fields` works them out,
//! except that a field that tells the time and already shows one keeps it ([`super::kept::keeps_its_making`]): the date of a copy is that of the shape it was copied from. The fields of
//! every other shape keep their text, so a file that is opened shows what it holds.
//!
//! **What an edit made** is what it wrote with an `ID` above the highest of the page before it, and every shape of a page it added. An `ID` is never given twice, so a shape that is moved
//! between lists (a group, an ungroup, a new order) is none of them. The walk looks at what the edit copied and nothing else ([`each_written_shape`]), so a drop on a page of 50,000 shapes
//! looks at the new shape.

use diacraft_doc::{Document, Owner, Resolver, ShapeRef};

use super::follow::{each_written_shape, refresh_found};
use super::{Env, shows_fields};
use crate::draw::sheet::changed_pages;

/// The most shapes of one edit whose fields are worked out, on all its pages. The fields of the others keep their text, for `text.update_fields`.
const MAX_MADE: usize = 100_000;

/// Works out the fields of the shapes `doc` holds that `before`, the document as the edit found it, did not: with what `env` gives, asked only where there is a field to work out. A refresh that
/// cannot be made leaves every text as it was, for `text.update_fields`, and is no refusal of the edit.
pub(crate) fn follow_made(before: &Document, doc: &mut Document, env: impl FnOnce() -> Env) {
    let found = made_shapes(before, doc);
    if found.is_empty() {
        return;
    }
    let was = doc.clone();
    if let Err(problem) = refresh_found(doc, &was, &found, &env(), true) {
        log::warn!("the fields of the new shapes keep the text they had: {}", problem.message);
        *doc = was;
    }
}

/// The shapes of each page that the edit made and that show a field.
fn made_shapes(before: &Document, doc: &Document) -> Vec<(u32, Vec<ShapeRef>)> {
    let mut out = Vec::new();
    let mut left = MAX_MADE;
    let mut resolver: Option<Resolver<'_>> = None;
    for id in changed_pages(before, doc) {
        // The highest `ID` of the page before the edit, asked of the session's index of its chunks; a page the edit added had none.
        let highest = crate::draw::page_stats(before, id).map_or(0, |(highest, _)| highest);
        let added = before.page(id).is_none();
        let res = resolver.get_or_insert_with(|| Resolver::new(doc));
        let mut refs = Vec::new();
        each_written_shape(before, doc, id, &mut |path, _, shape| {
            if left > 0 && (added || shape.id > highest) {
                let at = ShapeRef { owner: Owner::Page(id), path: path.to_vec() };
                if shows_fields(res, &at, shape) {
                    refs.push(at);
                    left -= 1;
                }
            }
        });
        if !refs.is_empty() {
            out.push((id, refs));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/fields/made/tests.rs"]
mod tests;
