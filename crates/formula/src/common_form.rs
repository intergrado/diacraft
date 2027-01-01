//! The form of a formula that every program reads, beside DiaCraft.
//!
//! The parser reads more than the program that opens a VSDX file takes. What a person types and what a save writes is put in the form both read: plain blanks between the parts
//! ([`plain_blanks`]), a cell of a page's own sheet named through `ThePage!` ([`page_cells_in_full`]) and a page's name without quotes ([`bare_page_names`]).

use crate::page_cells::mentions_masters;
use crate::{Formula, bare_page_names, mentions_pages, page_cells_in_full, plain_blanks};

/// `source` in the form every program reads; `None` when it is in that form already, and for a text that does not parse. It names the same cells and calls, and gives the same result.
///
/// `is_universal` says whether a name of digits is the universal name of a page of the drawing ([`bare_page_names`]).
pub fn common_form(source: &str, is_universal: &dyn Fn(&str) -> bool) -> Option<Formula> {
    // The blanks come first: a formula written anew from its tree for them has the quotes that the names of its pages then lose.
    let mut out = plain_blanks(source);
    let full = page_cells_in_full(out.as_ref().map_or(source, |formula| &*formula.source));
    out = full.or(out);
    let bare = bare_page_names(out.as_ref().map_or(source, |formula| &*formula.source), is_universal);
    bare.or(out)
}

/// Whether [`common_form`] has the text to read. A cheap test: `false` for most formulas, which name no other page and no master and are ASCII.
pub fn may_need_common_form(source: &str) -> bool {
    !source.is_ascii() || mentions_pages(source) || mentions_masters(source)
}
