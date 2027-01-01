//! The kept geometry element of a custom shape whose paths are as they were read, but for `NoFill` 1 on some of them.

use diacraft_doc::{CellAddr, FormulaSlot, RawAttrs, RawElement, Section, Sheet, Stamp, Value as CellValue};

use crate::read::HeldValue as Value;
use crate::read::elements::unfilled;

const NO_FILL: &str = "NoFill";

/// `el` with `F` in each set of its path that has no fill now, when that is all that is another in the outline of `sheet` since `stamp` was made of it. `None` for any other change, and where no path has the cell.
///
/// **A VSDX file has `NoFill` 1 on each open path with nothing to fill**, since another program draws the arrowheads of a path only then. A shape of an `.odg` that has been in one is the shape it was, so its element is written
/// again, with its type, its modifiers and its handles, and says of the path what the cell says.
pub(super) fn with_no_fill(el: &RawElement, sheet: &Sheet, stamp: Option<Stamp>) -> Option<RawElement> {
    let is_outline = |section: &Section| section.name.as_str() == "Geometry";
    let no_fill: Vec<bool> = sheet.sections.iter().filter(|section| is_outline(section)).map(|section| says_no_fill(section)).collect();
    if !no_fill.contains(&true) {
        return None;
    }
    let is_path = |name: &str| name.rsplit(':').next() == Some("enhanced-path");
    let (path, given) = unfilled(el.attrs.iter().find(|(name, _)| is_path(name))?.1, &no_fill)?;
    // The outline as it was before it had the cell.
    let mut before = Sheet { sections: sheet.sections.clone(), ..Sheet::default() };
    for (section, _) in sheet.sections.iter().filter(|section| is_outline(section)).zip(given).filter(|(_, given)| *given) {
        before.remove_cell(&CellAddr::in_section("Geometry", section.ix, NO_FILL));
    }
    if Value::EnhancedGeometry.stamp(&before) != stamp {
        return None;
    }
    let attrs =
        RawAttrs::from_pairs(el.attrs.iter().map(|(name, value)| (name.to_owned(), if is_path(name) { path.clone() } else { value.to_owned() })));
    Some(RawElement { name: el.name.clone(), attrs, children: el.children.clone() })
}

/// Whether the path of the section has the plain cell `NoFill` 1.
fn says_no_fill(section: &Section) -> bool {
    let plain = |cell: &&diacraft_doc::Cell| matches!(cell.formula, FormulaSlot::Absent);
    section.cells.get(NO_FILL).filter(plain).and_then(|cell| cell.value.as_ref()).and_then(CellValue::number) == Some(1.0)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/held/no_fill_now/tests.rs"]
mod tests;
