//! The formulas of fields that move between a shape and its member ((m)): a field that names a cell of its own sheet names that shape when it stands on a member, and
//! its own again when it comes back.

use diacraft_calc::Locator;
use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_formula::{CellRef, parse, reference_spans};

use super::entry_names;
use crate::draw::remap::{sheet_refs, splice};

/// Whether `reference` names the text itself, which every shape has as its own.
fn is_the_text(reference: &CellRef) -> bool {
    matches!(reference.path.as_slice(), [only] if only.name.eq_ignore_ascii_case("TheText"))
}

/// `source` with each reference to a cell of its own sheet naming `Sheet.<of>`; `None` when there is none.
pub(crate) fn qualified(source: &str, of: u32) -> Option<String> {
    let spans = reference_spans(source).ok()?;
    let edits: Vec<(usize, usize, String)> = spans
        .iter()
        .filter(|span| span.reference.qualifiers.is_empty() && !is_the_text(&span.reference))
        .filter_map(|span| span.segments.first().map(|first| (first.name.start, first.name.start, format!("Sheet.{of}!"))))
        .collect();
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// `source` with each `Sheet.<of>!` taken out; `None` when there is none.
pub(crate) fn unqualified(source: &str, of: u32) -> Option<String> {
    const SHEET: &str = "Sheet.";
    let edits: Vec<(usize, usize, String)> = sheet_refs(source)
        .into_iter()
        .filter(|(_, _, id)| *id == of)
        .filter_map(|(start, end, _)| {
            let from = start.checked_sub(SHEET.len())?;
            let named = source.get(from..start)?.eq_ignore_ascii_case(SHEET) && source.get(end..)?.starts_with('!');
            named.then(|| (from, end + 1, String::new()))
        })
        .collect();
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// Whether every cell that `source` names, as a formula on `sheet` reads it, is there.
pub(crate) fn reads(doc: &Document, sheet: &SheetRef, source: &str) -> bool {
    let Ok(spans) = reference_spans(source) else { return parse(source).is_parsed() };
    let mut ctx = entry_names::context();
    let mut locator = Locator::new(doc, &mut ctx);
    let res = Resolver::new(doc);
    spans.iter().filter(|span| !is_the_text(&span.reference)).all(|span| {
        let Some((found, addr)): Option<(SheetRef, CellAddr)> = locator.locate(sheet, &span.reference) else { return false };
        res.resolve(&found, &addr).is_some_and(|cell| cell.value.cell.is_some() || cell.formula.cell.is_some())
    })
}
