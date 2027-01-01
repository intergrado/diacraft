//! **What writes a page out for good shows every picture** (`docs/commands/clipboard.md`). An open draws only the PNGs its bounds allow, so a command that writes draws the missing
//! ones first, within the bounds of a save. A PNG is a cache and no content, so it is drawn into a copy of the drawing that the command writes from: the drawing itself does not change. A copy to
//! the clipboard draws into what it took ([`fill_shown`]), within the bounds that its caller gives.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeList};

use super::{Budget, SAVE, draw_each, masters_of, owners_of, without_stand_in};

/// `doc` with the PNG of each SVG and WebP picture that has none, on the pages `pages` (with their backgrounds and the masters their shapes are of), or in the whole drawing when `None`. Borrowed
/// when no picture lacks one, and then it is one walk over the shapes.
pub(crate) fn for_output<'d>(doc: &'d Document, pages: Option<&[u32]>) -> Cow<'d, Document> {
    let wanted = match pages {
        Some(pages) => without_stand_in(doc, &shown_by(doc, pages)),
        None => without_stand_in(doc, &owners_of(doc)),
    };
    if wanted.is_empty() {
        return Cow::Borrowed(doc);
    }
    let mut out = doc.clone();
    draw_each(&mut out, wanted, &mut Budget::new(SAVE));
    Cow::Owned(out)
}

/// Draws the PNG of each picture that lacks one on page `page` of `doc`, on its backgrounds and on the masters their shapes are instances of, within `budget`.
pub(crate) fn fill_shown(doc: &mut Document, page: u32, budget: &mut Budget) {
    let wanted = without_stand_in(doc, &shown_by(doc, &[page]));
    draw_each(doc, wanted, budget);
}

/// The pages `pages` of `doc`, the backgrounds behind them and the masters their shapes are instances of.
fn shown_by<'d>(doc: &'d Document, pages: &[u32]) -> Vec<(Owner, &'d ShapeList)> {
    let (mut seen, mut named) = (HashSet::new(), HashSet::new());
    let mut owners = Vec::new();
    for &id in pages {
        if seen.contains(&id) {
            continue;
        }
        let behind = doc.background_chain(id).into_iter().map(|page| &**page);
        for page in doc.page(id).into_iter().chain(behind) {
            if seen.insert(page.id) {
                named.extend(masters_of(&page.shapes));
                owners.push((Owner::Page(page.id), &page.shapes));
            }
        }
    }
    owners.extend(doc.masters.iter().filter(|master| named.contains(&master.id)).map(|master| (Owner::Master(master.id), &master.shapes)));
    owners
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/export/picture_standin/written_out/tests.rs"]
mod tests;
