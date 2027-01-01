//! The read of a sheet's fields, row by row: up to [`MAX_FIELDS`] of them, and how many rows are past them.

use diacraft_calc::decimal_text;
use diacraft_doc::{Document, Resolver, RowKey, SheetRef};
use diacraft_sort::SharedSort as _;

use super::read_text::{held_text, text_of, value_of};
use super::{
    Field, Kind, Listed, MAX_FIELDS, MAX_ROWS, MAX_TEXT_CHARS, MAX_VALUE_CHARS, items_of, key, listed_order, number_of, shown_of, too_many_rows,
    type_number, whole_of,
};
use crate::draw::Problem;
use crate::draw::worked::Worked;

/// The fields of `sheet`, at most [`MAX_FIELDS`] in the order of the rows and then sorted as they are listed, and how many rows are past them.
pub(super) fn read(doc: &Document, res: &Resolver<'_>, sheet: &SheetRef) -> Result<(Listed, usize), Problem> {
    let rows = match res.effective_rows_within(sheet, &key(), MAX_ROWS) {
        None => return Ok((Listed::default(), 0)),
        Some(Err(n)) => return Err(too_many_rows(n)),
        Some(Ok(rows)) => rows,
    };
    let mut spent = 0usize;
    let mut keyed: Vec<(String, Field)> = Vec::with_capacity(rows.len().min(MAX_FIELDS));
    // The cells of a row that hold a formula and no saved value are worked out, as the picture reads them: one reader for the shape's rows.
    let worked = Worked::new(doc);
    let section = key();
    let mut cut_values = Vec::new();
    let mut past = 0usize;
    for effective in &rows {
        let RowKey::Name(name) = &effective.key else { continue };
        if keyed.len() >= MAX_FIELDS {
            past = past.saturating_add(1);
            continue;
        }
        let row = worked.row(sheet, &section, effective);
        // No `Type` cell, or an empty one, is 0; a number is kept whole or not at all.
        let type_code = match row.text("Type") {
            None => Some(0),
            Some(text) if text.trim().is_empty() => Some(0),
            Some(_) => row.number("Type").and_then(type_number),
        };
        let known_kind = type_code.and_then(Kind::from_code);
        let kind = known_kind.unwrap_or(Kind::String);
        let label = text_of(&row, "Label", MAX_TEXT_CHARS, &mut spent)?;
        let format = text_of(&row, "Format", MAX_VALUE_CHARS, &mut spent)?;
        let (mut value, was_cut) = value_of(&row, &mut spent)?;
        // A formula that joins its number to a text gives it the decimal mark of the drawing's language. A field that holds a number holds that number.
        if matches!(kind, Kind::Number | Kind::Currency | Kind::Duration) {
            value = decimal_text(doc, &value).into_owned();
        }
        cut_values.extend(was_cut.then(|| name.to_string()));
        let prompt = text_of(&row, "Prompt", MAX_TEXT_CHARS, &mut spent)?;
        let sort_key = text_of(&row, "SortKey", MAX_TEXT_CHARS, &mut spent)?;
        let unit = row.unit("Value").map(str::to_owned);
        let formula = row.found("Value").and_then(|found| crate::draw::remap::shown_formula(res, found));
        let shown = shown_of(kind, &value, unit.as_deref(), &format);
        let field = Field {
            row: name.to_string(),
            label,
            kind,
            known: known_kind.is_some(),
            type_code,
            items: if kind.is_list() { items_of(&format) } else { Vec::new() },
            format,
            value,
            unit,
            formula,
            shown,
            prompt,
            invisible: number_of(&row, "Invisible").is_some_and(|n| n != 0.0),
            ask: number_of(&row, "Verify").is_some_and(|n| n != 0.0),
            lang_id: held_text(&row, "LangID", MAX_TEXT_CHARS, &mut spent)?,
            calendar: whole_of(&row, "Calendar"),
            sort_key: String::new(),
        };
        keyed.push((sort_key.to_lowercase(), Field { sort_key, ..field }));
    }
    // By sort key, the unkeyed last; the sort is stable, so equal keys keep the order of the rows.
    keyed.shared_sort_by(|(a, _), (b, _)| listed_order(a, b));
    Ok((Listed { fields: keyed.into_iter().map(|(_, f)| f).collect(), cut_values }, past))
}
