//! The sheets whose rows other sheets read by their number or place (a master's shape and page sheet, a style): their rows are not moved.

use diacraft_doc::{Owner, RowKey, RowShape, SheetRef};

use crate::draw::Problem;

/// A sheet that others inherit from or read by number: a master's shape or page sheet, a style. Its rows keep their numbers, but for the connection points of a master's shape
/// (`points.rs`).
pub(super) fn is_source(sheet: &SheetRef) -> bool {
    match sheet {
        SheetRef::Shape(at) => matches!(at.owner, Owner::Master(_)),
        SheetRef::Master(_) | SheetRef::Style(_) => true,
        SheetRef::Page(_) | SheetRef::Document => false,
    }
}

/// Who numbers the rows of a sheet that is a source: the words of a refusal.
pub(super) fn source_words(sheet: &SheetRef) -> &'static str {
    match sheet {
        SheetRef::Shape(_) => "the instances of this master",
        SheetRef::Master(_) => "the pages that use this master",
        _ => "the shapes that use this style",
    }
}

/// Why a row is not put beside another in a section that other sheets read by place: the row `beside` names, `before` or `after` it, or none.
pub(super) fn refuse_add(sheet: &SheetRef, spelled: &str, beside: Option<(&str, String)>) -> Problem {
    let who = source_words(sheet);
    Problem::failed(match beside {
        Some((word, row)) => format!(
            // i18n: word = before | after
            // i18n: who = the instances of this master | the pages that use this master | the shapes that use this style
            crate::said!("rows of {spelled} {word} row {row} are numbered by {who}: add the row at the end"),
            spelled = spelled,
            word = word,
            row = row,
            who = who
        ),
        // i18n: who = the instances of this master | the pages that use this master | the shapes that use this style
        None => format!("rows of {spelled} are numbered by {who}: add the row at the end"),
    })
}

/// A named row put at the place `at` of a section that is also read by place would give the rows after it another place, which the sheets that read this one do not follow: refused.
pub(super) fn refuse_named_insert(sheet: &SheetRef, effective: &[RowShape], at: usize, spelled: &str) -> Result<(), Problem> {
    if !is_source(sheet) || at >= effective.len() {
        return Ok(());
    }
    let beside = at.checked_sub(1).and_then(|before| effective.get(before)).map(|row| ("after", &row.key));
    let Some((word, key)) = beside.or_else(|| effective.first().map(|row| ("before", &row.key))) else { return Ok(()) };
    Err(refuse_add(sheet, spelled, Some((word, key_text(key)))))
}

/// The same for the delete of the named row `gone`: each row after it would take the place before.
pub(super) fn refuse_named_delete(sheet: &SheetRef, effective: &[RowShape], gone: &RowKey, spelled: &str) -> Result<(), Problem> {
    if !is_source(sheet) || effective.last().is_none_or(|last| last.key == *gone) {
        return Ok(());
    }
    let (row, who) = (key_text(gone), source_words(sheet));
    // i18n: who = the instances of this master | the pages that use this master | the shapes that use this style
    Err(Problem::failed(format!("rows of {spelled} after row {row} are numbered by {who}: only the last row can be deleted")))
}

/// A row's name, or its `IX`.
fn key_text(key: &RowKey) -> String {
    match key {
        RowKey::Name(name) => name.to_string(),
        RowKey::Ix(ix) => ix.to_string(),
    }
}
