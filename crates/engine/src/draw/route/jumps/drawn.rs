//! Whether the rows of a connector's route are its legs and the line jumps on them: a rebuild of the jumps takes nothing else out of a route.

use diacraft_doc::{EffectiveRow, SectionKey, SheetRef};
use diacraft_geom::GeomRow;

use crate::draw::connector_split::distance;
use crate::draw::read::Reader;
use crate::draw::reroute::goes_on_along;
use crate::draw::route::P;
use crate::snap::geometry::constructor_text;

/// How far the numbers of rows, as they are written, may be from the line they are on.
const ROOM: f64 = 1.0e-6;

/// The most bytes of the constructor of a jump drawn as a polyline: a few pairs of numbers, several times what DiaCraft writes. A longer one is a path of its own, and is not read.
const JUMP_BYTES: usize = 2_048;

/// Whether `rows`, the route of the connector at `sheet`, are straight legs and line jumps and nothing else. A jump is an arc, a gap or a polyline that goes on along the leg before it and
/// stands no farther off it than it is long. An arc that is a bend of the path is none, and so is a polyline that is a path of its own.
pub(super) fn is_legs_and_jumps<'a>(reader: &Reader<'a>, sheet: &SheetRef, section: &SectionKey, rows: &[EffectiveRow<'a>]) -> bool {
    // The two points the pen passed last: a jump goes on along the leg they are on.
    let (mut before, mut pen): (Option<P>, Option<P>) = (None, None);
    rows.iter().enumerate().all(|(i, row)| {
        let cells = reader.worked().row(sheet, section, row);
        let to = cells.number("X").zip(cells.number("Y"));
        let on_leg = matches!((before, pen, to), (Some(a), Some(b), Some(c)) if goes_on_along((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1)));
        let long = pen.zip(to).map_or(0.0, |(b, c): (P, P)| (c.0 - b.0).hypot(c.1 - b.1));
        let reach = if on_leg { long + ROOM } else { ROOM };
        let fits = match row.row_type.as_deref() {
            Some("MoveTo") => i == 0 || on_leg,
            Some("ArcTo") => cells.number("A").is_some_and(|bow| bow.abs() <= reach),
            Some("PolylineTo") => pen.zip(to).is_some_and(|(b, c)| stays_near(reader, sheet, section, row, (b, c), reach)),
            // A curve is read as a route only where it draws one straight leg.
            _ => true,
        };
        (before, pen) = (pen, to);
        fits
    })
}

/// How far the tallest line jump among `rows`, a route of the shape at `sheet`, stands off its leg; 0 with none. One jump over lines close together stands higher than one over
/// a line alone. A jump goes on along the leg before it: half a circle, or a polyline no higher than half its length.
pub(in crate::draw) fn tallest_jump<'a>(reader: &Reader<'a>, sheet: &SheetRef, section: &SectionKey, rows: &[EffectiveRow<'a>]) -> f64 {
    let (mut before, mut pen): (Option<P>, Option<P>) = (None, None);
    let mut tallest = 0.0_f64;
    for row in rows {
        let cells = reader.worked().row(sheet, section, row);
        let to = cells.number("X").zip(cells.number("Y"));
        if let (Some(a), Some(b), Some(c)) = (before, pen, to)
            && goes_on_along((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1))
        {
            let half = (c.0 - b.0).hypot(c.1 - b.1) / 2.0;
            let is_jump = match row.row_type.as_deref() {
                Some("ArcTo") => cells.number("A").is_some_and(|bow| (bow.abs() - half).abs() <= ROOM),
                Some("PolylineTo") => stays_near(reader, sheet, section, row, (b, c), half + ROOM),
                _ => false,
            };
            if is_jump {
                tallest = tallest.max(half);
            }
        }
        (before, pen) = (pen, to);
    }
    tallest
}

/// Whether every vertex of the polyline of `row` is within `reach` of the straight piece `leg` between its ends. A constructor with no saved text, or with more than a jump has, is held not to be,
/// so that a row costs no more to look at than a jump does, whatever a file holds.
fn stays_near(reader: &Reader<'_>, sheet: &SheetRef, section: &SectionKey, row: &EffectiveRow<'_>, leg: (P, P), reach: f64) -> bool {
    if constructor_text(row).is_none_or(|text| text.len() > JUMP_BYTES) {
        return false;
    }
    let (read, _) = reader.worked().geom_rows(sheet, section, std::slice::from_ref(row));
    // A constructor that cannot be read draws a straight piece.
    let Some(GeomRow::PolylineTo { polyline: Some(polyline), .. }) = read.first() else { return true };
    let sx = if polyline.x_is_share { reader.number(sheet, "Width") } else { 1.0 };
    let sy = if polyline.y_is_share { reader.number(sheet, "Height") } else { 1.0 };
    polyline.points.iter().all(|(x, y)| distance((x * sx, y * sy), leg.0, leg.1) <= reach)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/jumps/drawn/tests.rs"]
mod tests;
