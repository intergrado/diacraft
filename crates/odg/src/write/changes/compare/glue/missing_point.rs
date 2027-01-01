//! The words for a formula on the end of a connector that names a connection point its shape does not have.

use super::super::{Pair, WORDS_END_FORMULA};

/// The words of the refusal of a formula on the end of a connector that names a connection point its shape does not have.
pub(crate) const WORDS_GLUE_POINT: &str = "the end of a connector glued to a connection point that its shape does not have";

/// The words of the refusal of an end formula set beside a glue that is as it was, for a connector whose end cells are `held`.
pub(crate) fn words_of(pair: &Pair<'_>, held: &[&str]) -> &'static str {
    if held.iter().any(|name| names_a_missing_point(pair, name)) { WORDS_GLUE_POINT } else { WORDS_END_FORMULA }
}

/// Whether the formula of the end cell `name` of the connector names a `Connection` row of a shape of the page that the shape does not have.
fn names_a_missing_point(pair: &Pair<'_>, name: &str) -> bool {
    let Some(cell) = pair.doc.shape.sheet.cell(name) else { return false };
    let Some((shape, row)) = diacraft_doc::formula_glue::end_point(cell) else { return false };
    diacraft_doc::formula_glue::page_lacks_point(pair.resolver, pair.page, shape, row)
}
