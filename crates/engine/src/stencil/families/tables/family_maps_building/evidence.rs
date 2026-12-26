//! **Evidence measured from a reference point** (item 10): an evidence marker's handle "Connect to Reference Point"
//! draws a measuring line from the marker's middle to the point it measures from, and the marker's data hold the distance and the angle.
//!
//! * On a drop the handle stands at the origin of the page, held there by formulas of the marker's own place (`END_ON_PAGE`), until a person drags
//!   it. `Prop.Distance` is the straight distance to the line's end and `Prop.Angle` the bearing from the end to the marker, clockwise from upright, 0 to 360 degrees. Both are
//!   formulas of the handle, so they follow every drag and every move of what the handle holds to. `Prop.horizontal` and `Prop.Vertical` read 0, as the master holds them. Hide
//!   Reference Line turns the line off and keeps the data.
//! * `hooks::evidence`; ours: the reference glues the handle, which DiaCraft's handles do not do: a drag of the handle that ends on a shape whose master is a Reference point
//!   writes the handle's place as formulas of that shape's pin, so the line and the data follow the reference point when it moves. The place is taken in the page's axes from the
//!   marker's box: a marker turned or flipped measures as if it were upright (named in `docs/gaps.md`). A drag that ends anywhere else is the generic one.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet};

use crate::stencil::art::{self, Area, Drawing};
use crate::stencil::build::put_cell;
use crate::stencil::hooks::evidence::HANDLE;
use crate::stencil::{flagged_section, put, row};

/// The `User` cell that hides the measuring line.
pub(super) const HIDE: &str = "HideReferenceLine";

/// The point of the page where the measuring line of a marker nobody has dragged ends, as its two coordinates: the origin of the page. Each names a cell of the page, which is
/// what makes `LOC` read the numbers in the page's axes.
const END_ON_PAGE: (&str, &str) = ("ThePage!PageWidth*0", "ThePage!PageHeight*0");

/// Where the picture stands in the frame: the tag takes the upper right corner.
pub(super) const PICTURE: Area = Area { x: 0.05, y: 0.05, w: 0.66, h: 0.66 };

fn length(text: &str, unit: &str) -> Cell {
    Cell::with_formula(text, None).with_unit(unit)
}

/// Holds the handle on [`END_ON_PAGE`], carried from the page into the marker's frame, so that the line ends there however the marker stands: moved, grouped or turned.
fn rest_on_page(sheet: &mut Sheet) {
    // `LOC` and not `LOCTOLOC`: a recalculation knows that `LOC` reads the marker's own place, so the handle is worked out again when the marker moves or changes size.
    let point = format!("LOC(PNT({},{}))", END_ON_PAGE.0, END_ON_PAGE.1);
    for (cell, part) in [("X", "PNTX"), ("Y", "PNTY")] {
        put_cell(sheet, &CellAddr::in_row("Control", None, RowKey::name(HANDLE), cell), length(&format!("{part}({point})"), "IN"));
    }
}

/// Puts `drawing`, which is the picture alone, in the frame of an evidence marker, below its tag. The frame has the shape's fill, so the picture is lines.
pub(super) fn picture(drawing: &Drawing, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let held = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    for section in art::lines_in(drawing, PICTURE, u32::try_from(held).unwrap_or(0)) {
        sheet.insert_section(usize::MAX, Arc::new(section));
    }
}

/// The measuring line and the measured rows of an evidence marker.
pub(super) fn finish(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    let mut section = flagged_section(u32::try_from(at).unwrap_or(0), false);
    put(&mut section.cells, "NoShow", Cell::with_formula(&format!("User.{HIDE}"), None));
    section.append_row(row(1, Some("MoveTo"), vec![("X", length("Width*0.5", "IN")), ("Y", length("Height*0.5", "IN"))]));
    section.append_row(row(
        2,
        Some("LineTo"),
        vec![("X", length(&format!("Controls.{HANDLE}"), "IN")), ("Y", length(&format!("Controls.{HANDLE}.Y"), "IN"))],
    ));
    sheet.insert_section(usize::MAX, Arc::new(section));
    rest_on_page(sheet);
    // From the line's end to the marker's middle, east and north.
    let east = format!("(Width*0.5-Controls.{HANDLE})");
    let north = format!("(Height*0.5-Controls.{HANDLE}.Y)");
    // A bearing turns clockwise from upright: the two arguments of `ATAN2` the other way round from an angle from the x-axis.
    let bearing = format!("ATAN2({east},{north})");
    for (name, formula, unit) in
        [("Distance", format!("SQRT({east}^2+{north}^2)"), "MM"), ("Angle", format!("IF({bearing}<0 deg,{bearing}+360 deg,{bearing})"), "DEG")]
    {
        let held = sheet.sections.iter().any(|s| s.name.as_str() == "Property" && s.rows.iter().any(|r| r.name.as_deref() == Some(name)));
        if held {
            put_cell(sheet, &CellAddr::in_row("Property", None, RowKey::name(name), "Value"), length(&formula, unit));
        }
    }
}
