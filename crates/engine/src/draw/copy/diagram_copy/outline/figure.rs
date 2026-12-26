//! Whether the sections a shape shows are still those the open of a draw.io figure writes for it.

use std::sync::Arc;

use diacraft_geom::GeomRow;
use diacraft_geom::kurbo::Size;

use super::{SHARE_EPS, Section};

/// Whether the shown sections of a shape of the box `size` are `rebuilt`, the sections the open of a draw.io figure writes for it: as many sections, the same
/// types of rows in the same order, each number within [`SHARE_EPS`] as a share of its side, and the fill and the line taken away where the figure takes them away, or from all of
/// it, which the style of a cell can say. The values are compared, not the formulas, so that a resize, which works the same formulas out anew, leaves it the figure. A box of no width or height is no figure.
pub(in crate::draw::copy::diagram_copy) fn is_figure(sections: &[Section], rebuilt: &[Arc<diacraft_doc::Section>], size: Size) -> bool {
    if !(size.width.abs() > 1.0e-9 && size.height.abs() > 1.0e-9) || sections.len() != rebuilt.len() {
        return false;
    }
    let flag = |section: &diacraft_doc::Section, name: &str| {
        section.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).is_some_and(|n| n != 0.0)
    };
    let same_row = |shown: &GeomRow, written: &diacraft_doc::Row| {
        let (Some((kind, shown)), Some((written_kind, written))) = (row_numbers(shown), written_numbers(written)) else { return false };
        let (Some(shown), Some(written)) = (as_shares(kind, shown, size), as_shares(written_kind, written, size)) else { return false };
        kind == written_kind && shown.iter().zip(written).all(|(a, b)| (a - b).abs() <= SHARE_EPS)
    };
    let pairs = || sections.iter().zip(rebuilt);
    let same_fill = pairs().all(|(shown, built)| shown.no_fill == flag(built, "NoFill")) || sections.iter().all(|shown| shown.no_fill);
    let same_line = pairs().all(|(shown, built)| shown.no_line == flag(built, "NoLine")) || sections.iter().all(|shown| shown.no_line);
    let same_rows = |shown: &Section, built: &diacraft_doc::Section| {
        shown.rows.len() == built.rows.len() && shown.rows.iter().zip(&built.rows).all(|(row, written)| same_row(row, written))
    };
    same_fill && same_line && pairs().all(|(shown, built)| same_rows(shown, built))
}

/// A row's type and the numbers of its cells `X`, `Y`, `A`, `B`, `C` and `D` (0 for a cell it has not), as the renderer reads them; `None` for a type the open of a figure never
/// writes.
fn row_numbers(row: &GeomRow) -> Option<(&'static str, [f64; 6])> {
    Some(match *row {
        GeomRow::MoveTo { x, y } => ("MoveTo", [x, y, 0.0, 0.0, 0.0, 0.0]),
        GeomRow::LineTo { x, y } => ("LineTo", [x, y, 0.0, 0.0, 0.0, 0.0]),
        GeomRow::RelMoveTo { x, y } => ("RelMoveTo", [x, y, 0.0, 0.0, 0.0, 0.0]),
        GeomRow::RelLineTo { x, y } => ("RelLineTo", [x, y, 0.0, 0.0, 0.0, 0.0]),
        GeomRow::EllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => ("EllipticalArcTo", [x, y, mid_x, mid_y, angle, ratio]),
        GeomRow::RelEllipticalArcTo { x, y, mid_x, mid_y, angle, ratio } => ("RelEllipticalArcTo", [x, y, mid_x, mid_y, angle, ratio]),
        GeomRow::RelCubBezTo { x, y, c1_x, c1_y, c2_x, c2_y } => ("RelCubBezTo", [x, y, c1_x, c1_y, c2_x, c2_y]),
        GeomRow::RelQuadBezTo { x, y, c_x, c_y } => ("RelQuadBezTo", [x, y, c_x, c_y, 0.0, 0.0]),
        GeomRow::Ellipse { x, y, first_x, first_y, second_x, second_y } => ("Ellipse", [x, y, first_x, first_y, second_x, second_y]),
        _ => return None,
    })
}

/// The type and the numbers of a row of a `Geometry` section the open wrote: its cells' values, 0 for a cell it has not, as the renderer reads a cell with no number.
fn written_numbers(row: &diacraft_doc::Row) -> Option<(&str, [f64; 6])> {
    let kind = row.row_type.as_deref()?;
    let n = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
    Some((kind, [n("X"), n("Y"), n("A"), n("B"), n("C"), n("D")]))
}

/// The numbers of a row of type `kind`, each a coordinate as a share of its side of `size` (a relative row's are already), an angle or a ratio as it is.
fn as_shares(kind: &str, n: [f64; 6], size: Size) -> Option<[f64; 6]> {
    let [x, y, a, b, c, d] = n;
    let (w, h) = (size.width, size.height);
    Some(match kind {
        "MoveTo" | "LineTo" => [x / w, y / h, a, b, c, d],
        "EllipticalArcTo" => [x / w, y / h, a / w, b / h, c, d],
        "Ellipse" => [x / w, y / h, a / w, b / h, c / w, d / h],
        "RelMoveTo" | "RelLineTo" | "RelEllipticalArcTo" | "RelCubBezTo" | "RelQuadBezTo" => n,
        _ => return None,
    })
}
