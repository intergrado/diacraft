//! Whether the `draw:points` of a polygon or a polyline, or the `svg:d` of a path, give a shape's `Geometry` sections back when the file is read, and whether
//! a `draw:circle` still draws them.

use diacraft_doc::{FormulaSlot, Section, Sheet};

use crate::read::elements::geometry::Corner;
use crate::write::elements::geometry::{flags_of, geometry_sections, number, share_point};

/// Whether a read of the outline written for the element called `element` (`polygon`, `polyline` or `path`) makes the sections of `sheet` again. It does not
/// where a section has a flag its form does not say, an open one as a polygon, or a row of another type, or one whose cell holds a formula or anything else
/// that a number does not say, or where the outline keeps a margin in its frame. What it does not give back rides in DiaCraft's data.
pub(crate) fn plain_form(sheet: &Sheet, element: &str) -> bool {
    let sections = geometry_sections(sheet);
    sections.iter().all(|section| plain_section(section, element)) && reaches_the_corner(&sections)
}

/// Whether the outline of `sections` reaches the left side and the upper edge of its frame. A reader puts the box of a path's or a polygon's points at the shape's corner, so an outline with a
/// margin there, as a point moved in the ShapeSheet leaves one, is not what the points of the file give back.
fn reaches_the_corner(sections: &[&Section]) -> bool {
    let mut corner = Corner::NOTHING;
    let mut pen = (0.0, 0.0);
    for row in sections.iter().flat_map(|section| &section.rows).filter(|row| !row.del) {
        // The upper edge is y = 1 in shares of the frame, turned over so that it is the least y of the corner.
        let point = |x: &str, y: &str| number(row, x).zip(number(row, y)).map(|(x, y)| (x, 1.0 - y));
        let Some(end) = point("X", "Y") else { continue };
        match (row.row_type.as_deref(), point("A", "B"), point("C", "D")) {
            (Some("RelCubBezTo"), Some(first), Some(second)) => corner.cubic([pen, first, second, end]),
            (Some("RelQuadBezTo"), Some(control), _) => corner.quadratic([pen, control, end]),
            _ => {}
        }
        corner.point(end);
        pen = end;
    }
    corner.is_at_origin(1e-6)
}

/// Whether a `draw:circle` still draws the outline of `sheet`. A circle is read with the smaller of its two sides, as the square of that side at the middle of
/// its frame, so every point of the outline must be in that square.
pub(crate) fn circle_form(sheet: &Sheet) -> bool {
    let length = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    let (Some(w), Some(h)) = (length("Width"), length("Height")) else { return false };
    let half = w.min(h) / 2.0 + 1.0e-6;
    let inside = |x: f64, y: f64| (x - w / 2.0).abs() <= half && (y - h / 2.0).abs() <= half;
    let mut rows = geometry_sections(sheet).into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del);
    rows.all(|row| {
        let at = |x: &str, y: &str| number(row, x).zip(number(row, y));
        match row.row_type.as_deref() {
            // A full ellipse's two ends are lengths of the frame; the points of the other rows are shares of it.
            Some("Ellipse") => [at("A", "B"), at("C", "D")].into_iter().all(|p| p.is_some_and(|(x, y)| inside(x, y))),
            Some("RelMoveTo" | "RelLineTo") => at("X", "Y").is_some_and(|(x, y)| inside(x * w, y * h)),
            Some("RelEllipticalArcTo") => [at("X", "Y"), at("A", "B")].into_iter().all(|p| p.is_some_and(|(x, y)| inside(x * w, y * h))),
            _ => false,
        }
    })
}

fn plain_section(section: &Section, element: &str) -> bool {
    let ([no_fill, no_line, no_show], exact) = flags_of(section);
    // A polygon is closed and filled, a polyline open and not filled; a path says which by its `Z`, and its writer refuses a flag that disagrees.
    let as_form = match element {
        "polygon" => !no_fill && section.rows.first().and_then(|r| share_point(r)) == section.rows.last().and_then(|r| share_point(r)),
        "polyline" => no_fill,
        _ => true,
    };
    let plain_row = |row: &diacraft_doc::Row| {
        !row.del
            && matches!(row.row_type.as_deref(), Some("RelMoveTo" | "RelLineTo" | "RelCubBezTo" | "RelQuadBezTo"))
            && row.cells.values().all(|c| matches!(c.formula, FormulaSlot::Absent) && c.error.is_none() && c.extra.is_none() && c.raw.is_empty())
    };
    !section.del && exact && as_form && !no_line && !no_show && section.rows.iter().all(|row| plain_row(row))
}
