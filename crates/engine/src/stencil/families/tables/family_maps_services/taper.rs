//! The taper of the Branch duct: below the box, at its lower left corner, a filled triangle as deep as the handle
//! `Resize Transition` stands below the lower edge, a length that a resize of the duct leaves as it is. The mirrored drop shows it at the lower right.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape};

use crate::stencil::family_flowchart::controls::{Outline, Row, geometry_sections};

/// The triangle, its depth read from the handle's height, which is never above 0.
const TRIANGLE: Outline = Outline {
    fill: true,
    no_show: "",
    rows: &[Row::M("0", "0"), Row::L("0", "Controls.Row_3.Y"), Row::L("-Controls.Row_3.Y", "0"), Row::L("0", "0")],
};

/// How far below the lower edge the handle goes: farther than any page.
const LOWEST: &str = "-1000000";

/// Puts the taper on the Branch duct `shape`, whose size on drop is `size`, and holds its handle at or below the lower edge.
pub(super) fn add(shape: &mut Shape, size: (f64, f64)) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let y = CellAddr::in_row("Control", None, RowKey::name("Row_3"), "Y");
    let dropped = sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Control")
        .flat_map(|section| section.rows.iter())
        .find(|row| row.name.as_deref() == Some("Row_3"))
        .and_then(|row| row.cells.get("Y")?.formula.text().map(str::to_owned));
    if let Some(formula) = dropped {
        let held = Cell::with_formula(&format!("BOUND({formula},0,FALSE,{LOWEST},0)"), None).with_unit("IN");
        if sheet.set_cell(&y, held).is_err() {
            debug_assert!(false, "no handle Row_3");
        }
    }
    let first = u32::try_from(sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count()).unwrap_or(u32::MAX);
    for section in geometry_sections(&[TRIANGLE], &[], size, first) {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
}
