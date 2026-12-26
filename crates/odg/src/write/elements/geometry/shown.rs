//! What a shape shows of its `Geometry` sections: a section or a row it deleted over its master's is in the sheet as a mark and draws nothing.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Row, Section, Sheet};
use diacraft_sort::SharedSort as _;

use crate::write::elements::geometry::{NewOutline, flags_of, is_endless, names_another, share_of};

/// The path of a shape that shows no `Geometry` section: its frame, neither filled nor stroked.
const NO_OUTLINE: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z F S N";

/// The same frame filled and stroked, only filled and only stroked: what stands for an outline that no path says.
const BOX: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z N";
const BOX_FILLED: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z S N";
const BOX_STROKED: &str = "M 0 0 L 21600 0 21600 21600 0 21600 Z F N";

/// The `Geometry` sections of a sheet in the order of their `IX`.
pub(super) fn geometry_sections(sheet: &Sheet) -> Vec<&Section> {
    let mut sections: Vec<&Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s).collect();
    sections.shared_sort_by_key(|s| s.ix);
    sections
}

/// Whether the sheet marks a `Geometry` section or row as deleted.
fn marked(sheet: &Sheet) -> bool {
    sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && (s.del || s.rows.iter().any(|r| r.del)))
}

/// The sheet without the `Geometry` sections and rows it deleted. A section whose every row is deleted draws nothing and goes too.
pub(crate) fn shown(sheet: &Sheet) -> Cow<'_, Sheet> {
    if !marked(sheet) {
        return Cow::Borrowed(sheet);
    }
    let mut out = sheet.clone();
    out.sections.retain(|s| s.name.as_str() != "Geometry" || (!s.del && (s.rows.is_empty() || s.rows.iter().any(|r| !r.del))));
    for section in out.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry" && s.rows.iter().any(|r| r.del)) {
        let section = Arc::make_mut(section);
        section.rows = section.rows.iter().filter(|r| !r.del).cloned().collect();
    }
    Cow::Owned(out)
}

/// The radius (inches) that the corners of the shape's straight lines are drawn with, by its `Rounding` cell: `None` for sharp ones.
pub(super) fn rounding(sheet: &Sheet) -> Option<f64> {
    sheet.cell("Rounding").and_then(|c| c.value.as_ref()?.number()).filter(|r| r.is_finite() && *r > 0.0)
}

/// The path that stands for the outline of a shape whose rows no path says: a rectangle on its frame, which the `Geometry` kept in DiaCraft's data replaces when DiaCraft reads the file. It is filled
/// where a section the shape shows is filled and stroked where one is stroked, so that an open line is no box of color in another program.
pub(crate) fn stand_in(sheet: &Sheet) -> &'static str {
    match painted(sheet) {
        (true, true) => BOX,
        (true, false) => BOX_FILLED,
        (false, true) => BOX_STROKED,
        (false, false) => NO_OUTLINE,
    }
}

/// Whether a section the shape shows is filled, and whether one is stroked.
pub(crate) fn painted(sheet: &Sheet) -> (bool, bool) {
    let shown = shown(sheet);
    let (mut fills, mut strokes) = (false, false);
    for section in geometry_sections(&shown) {
        let [no_fill, no_line, no_show] = flags_of(section).0;
        // A line with no end has no inside to fill.
        fills |= !no_show && !no_fill && !section.rows.iter().all(is_endless);
        strokes |= !no_show && !no_line;
    }
    (fills, strokes)
}

/// Whether the end of the row is written as its value alone: a coordinate that is no share of the frame and names no other cell (a length, or a length beside the size).
pub(crate) fn ends_by_value(row: &Row) -> bool {
    let by_value = |name: &str, axis: &str| {
        row.cells.get(name).is_some_and(|cell| {
            let zero = cell.value.as_ref().and_then(|v| v.number()) == Some(0.0);
            !zero && share_of(Some(cell), axis).is_none() && !names_another(cell, axis)
        })
    };
    row.row_type.as_deref().is_some_and(|t| !t.starts_with("Rel")) && (by_value("X", "Width") || by_value("Y", "Height"))
}

/// Whether the shape shows no row: it has no `Geometry` section, or each one it shows is empty.
pub(crate) fn no_point(sheet: &Sheet) -> bool {
    geometry_sections(&shown(sheet)).iter().all(|section| section.rows.is_empty())
}

/// The outline `make` gives of what the shape shows. A shape that shows no row has the frame's, neither filled nor stroked.
pub(super) fn of_shown(sheet: &Sheet, make: impl FnOnce(&Sheet) -> Result<NewOutline, &'static str>) -> Result<NewOutline, &'static str> {
    if no_point(sheet) {
        return Ok(NewOutline { path: NO_OUTLINE.to_owned(), subpaths: 1, reader_form: false, rows: 0, aligned: false });
    }
    of_the_rest(sheet, make)
}

/// The outline `make` gives of the sheet without what it deleted. Where the sheet holds a mark, no markup says it, so a read of the path gives none of the model's sections back and they are all carried.
pub(super) fn of_the_rest(sheet: &Sheet, make: impl FnOnce(&Sheet) -> Result<NewOutline, &'static str>) -> Result<NewOutline, &'static str> {
    let shown = shown(sheet);
    let made = make(&shown)?;
    if !marked(sheet) {
        return Ok(made);
    }
    Ok(NewOutline { reader_form: false, aligned: false, subpaths: made.subpaths.max(geometry_sections(&shown).len()), ..made })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/shown/tests.rs"]
mod tests;
