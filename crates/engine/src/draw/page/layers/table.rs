//! The rows of the `Layer` section of one sheet, a page's or a master's, read as layers.

use diacraft_doc::{CellAddr, CellName, Document, Resolver, SheetRef};

use super::rows::row_ix;
use super::{Layer, MAX_LAYERS, key, too_many};
use crate::draw::Problem;
use crate::draw::worked::{Answer, RowView, Worked};
use crate::formatting::Rgb;

/// The layers of the sheet `sheet`, in row order: a vacant row (`Status` 1 or 2 with no name) is no layer. `shapes` is left 0.
pub(super) fn layers_of_sheet(doc: &Document, sheet: &SheetRef) -> Result<Vec<Layer>, Problem> {
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let rows = match res.effective_rows_within(sheet, &key(), MAX_LAYERS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => return Err(too_many(n)),
        Some(Ok(rows)) => rows,
    };
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let Some(ix) = row_ix(row) else { continue };
        let section = key();
        let look = worked.row(sheet, &section, row);
        let name = look.text("Name").unwrap_or_default();
        let status = look.number("Status").unwrap_or(0.0);
        if (status == 1.0 || status == 2.0) && name.is_empty() {
            continue;
        }
        let name_univ = look.text("NameUniv").unwrap_or_default();
        out.push(Layer {
            ix,
            name,
            name_univ,
            visible: flag(&look, "Visible", true),
            print: flag(&look, "Print", true),
            active: flag(&look, "Active", false),
            lock: flag(&look, "Lock", false),
            snap: flag(&look, "Snap", true),
            glue: flag(&look, "Glue", true),
            colour: colour_of(doc, sheet, &worked, &look),
            transparency: look.number("ColorTrans").unwrap_or(0.0).clamp(0.0, 1.0),
            shapes: 0,
        });
    }
    Ok(out)
}

/// A flag: a cell that holds a number is set when it is not 0, and a missing cell reads `default`. A cell that holds a formula and no saved value is what the
/// formula works out to: a layer whose `Visible` is the formula `0` is hidden, as the picture has it, and not as a cell that holds nothing (shown).
fn flag(row: &RowView<'_, '_>, name: &str, default: bool) -> bool {
    row.number(name).filter(|n| n.is_finite()).map_or(default, |n| n != 0.0)
}

/// The colour a `Color` cell gives: `#RRGGBB`, or an index of the document's colour table, and none for 255 (the form is tested first, since `#0000ff` is 255 as a value). A
/// cell that holds a formula and no saved value is what the formula works out to: `RGB(255,0,0)` is that colour, and a number is an index.
#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 0 to 1e9 before rounding")]
fn colour_of(doc: &Document, sheet: &SheetRef, worked: &Worked<'_>, row: &RowView<'_, '_>) -> Option<(u8, u8, u8)> {
    let found = row.found("Color")?;
    if found.holds_unsaved_formula() {
        let addr = CellAddr { section: Some(key()), row: Some(row.key().clone()), cell: CellName::new("Color") };
        match worked.answer(sheet, &addr) {
            Some(Answer::Colour(r, g, b)) => return Some((r, g, b)),
            Some(Answer::Empty) => return None,
            _ => {}
        }
    }
    let text = row.text("Color")?;
    if text.starts_with('#') {
        return Rgb::parse(&text).map(|c| (c.0, c.1, c.2));
    }
    let n = row.number("Color").filter(|n| n.is_finite())?;
    if n == 255.0 {
        return None;
    }
    let index = if (0.0..1.0e9).contains(&n) { n.round() as i64 } else { 0 };
    let c = doc.color(index).or_else(|| doc.color(0))?;
    Some((c.r, c.g, c.b))
}
