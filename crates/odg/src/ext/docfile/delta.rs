//! What an entry of DiaCraft's document file says of a sheet: the cells and the sections it gives, and what it takes away.

pub(crate) mod page_entries;

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cells, Section, Sheet};

use super::names::Gone;
use crate::error::OdgError;
use crate::ext::body::{SameRows, Sc, read_sheet};
use crate::read::Reader;

/// The most tokens of a `gone` list of a page or the document that are read: four for each attribute a sheet may hold sections' worth of (a style's
/// own cap, `payload::MOST_ATTRIBUTES`, is twice as wide for the fingerprints of tier 3; this one is not).
const MOST_GONE_TOKENS: usize = 4 * (diacraft_doc::MAX_SECTIONS_PER_SHEET + 16);

/// What an element of the document file holds of a sheet: its cells, its sections whole, and what is gone.
pub(super) type Held = (Cells, Vec<Arc<Section>>, Vec<Gone>);

/// The cells, sections and removals an element holds: its `sheet` child and its `gone` attribute. The sheet of a style, of the document or of a group has no layout: no markup says a page cell of it, and
/// its entry gives every one. A page's has one ([`page_layout`](super::page_layout)).
pub(super) fn delta_of(r: &mut Reader<'_>, el: &El, sc: &Sc) -> Result<Held, OdgError> {
    delta_sharing(r, el, sc, &mut SameRows::default())
}

/// [`delta_of`] for one entry of many: it holds the rows of `rows` that the entries before it said.
pub(super) fn delta_sharing(r: &mut Reader<'_>, el: &El, sc: &Sc, rows: &mut SameRows) -> Result<Held, OdgError> {
    let mut sheet = Sheet::default();
    for child in el.elements() {
        let csc = sc.enter(child);
        // A sheet the codec finds damaged is left out with a word, and the entry holds what its attributes say.
        if csc.is(child, "sheet")
            && let Some(read) = read_sheet(r, child, rows)?
        {
            sheet = read;
        }
    }
    let tokens = el.attr("gone").unwrap_or_default();
    r.take_items(tokens.split_ascii_whitespace().count().min(MOST_GONE_TOKENS))?;
    let gone = tokens.split_ascii_whitespace().take(MOST_GONE_TOKENS).filter_map(Gone::parse).collect();
    Ok((sheet.cells, sheet.sections, gone))
}
