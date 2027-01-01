//! The own sheet of another page or of a master, named the way every program reads it (`docs/commands/sheet.md`, "A cell of another page's own sheet").
//!
//! `Pages[Plan]!ThePage!PageWidth` is the width of the page Plan, and `Masters[Door]!ThePage!PageWidth` that of the page of the master Door. The parser reads the short forms
//! `Pages[Plan]!PageWidth` and `Masters[Door]!PageWidth` as the same cells, and `Pages[Plan]!PAGENAME()` as the same call as `Pages[Plan]!ThePage!PAGENAME()`. The program that opens a
//! VSDX file refuses the short forms as an error in the formula. So whatever DiaCraft writes has the full form, which [`page_cells_in_full`] makes of a formula's text.

use crate::page_refs::index_at;
use crate::{Formula, PathQualifier, parse, qualifier_chains};

/// What stands between the page and the cell or the call in the full form.
const OWN_SHEET: &str = "ThePage!";

/// The word that names a page, before its bracket.
const PAGES: &str = "Pages";

/// The word that names a master, before its bracket.
const MASTERS: &str = "Masters";

/// `source` with `ThePage!` before each cell of the own sheet of another page or of a master that is named without it, and before each call on that sheet: `Pages[Plan]!PageWidth` is
/// `Pages[Plan]!ThePage!PageWidth`, and `Pages[Plan]!PAGENAME()` is `Pages[Plan]!ThePage!PAGENAME()`. Every other byte is kept.
///
/// `None` when none is written so (the common case, which reads no formula that names neither), for a text that does not parse, and for one that would not parse in full: it would be past a
/// limit of the parser. **Not rewritten:** a shape of the page or of the master (`Pages[Plan]!Sheet.5!Width`).
pub fn page_cells_in_full(source: &str) -> Option<Formula> {
    if !mentions_pages(source) && !mentions_masters(source) {
        return None;
    }
    let chains = qualifier_chains(source).ok()?;
    let mut places: Vec<usize> = Vec::new();
    for chain in &chains {
        for (at, qualifier) in chain.iter().enumerate() {
            // The sheet is the page's own when a cell or a call comes next, and no other qualifier that is a path: a call may qualify what comes after it.
            let ends = matches!(chain.get(at.saturating_add(1)), None | Some(None));
            if let Some(page) = qualifier.as_ref().filter(|qualifier| ends && names_a_page(qualifier)) {
                places.push(place_after(source, page)?);
            }
        }
    }
    if places.is_empty() {
        return None;
    }
    // A chain inside the arguments of a call that qualifies another comes after it in the list and before its cell in the text, so the places are put in order.
    places.sort_unstable();
    let mut full = String::with_capacity(source.len().saturating_add(places.len().saturating_mul(OWN_SHEET.len())));
    let mut copied = 0_usize;
    for place in places {
        full.push_str(source.get(copied..place)?);
        full.push_str(OWN_SHEET);
        copied = place;
    }
    full.push_str(source.get(copied..)?);
    Some(parse(&full)).filter(Formula::is_parsed)
}

/// Whether the text of a formula may name a page: the word `Pages`, in any case, and what begins its index, or the quote that ends the word written as a quoted name. A cheap test, so
/// that a formula is read only when it may need the work.
pub fn mentions_pages(source: &str) -> bool {
    mentions(source, PAGES)
}

/// [`mentions_pages`] for a master and the word `Masters`.
pub(crate) fn mentions_masters(source: &str) -> bool {
    mentions(source, MASTERS)
}

fn mentions(source: &str, list: &str) -> bool {
    source
        .as_bytes()
        .windows(list.len().saturating_add(1))
        .any(|text| text.split_last().is_some_and(|(after, word)| matches!(after, b'[' | b'\'') && word.eq_ignore_ascii_case(list.as_bytes())))
}

/// Whether `qualifier` is a page or a master, `Pages[..]` or `Masters[..]`.
fn names_a_page(qualifier: &PathQualifier) -> bool {
    matches!(qualifier.path.as_slice(), [word] if word.index.is_some() && [PAGES, MASTERS].iter().any(|list| word.name.eq_ignore_ascii_case(list)))
}

/// Where what `page` qualifies begins: past its index, its `!` and the blanks round that.
fn place_after(source: &str, page: &PathQualifier) -> Option<usize> {
    let (_, end) = index_at(source, page.segments.first()?.name.end);
    let target = source.get(end..)?.trim_start().strip_prefix('!')?.trim_start();
    source.len().checked_sub(target.len())
}
