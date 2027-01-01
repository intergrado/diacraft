//! Where the members of a table's group stand and what their lines draw, in shares of the group: across from its left, up from its bottom.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Rows, Section, SectionKey, Shape, Value};

use super::cover::{Axis, NEAR, Piece};
use super::number;

/// The size of the table's group, which the members' places are shares of, in inches.
pub(super) struct Frame {
    width: f64,
    height: f64,
}

/// The box of a member: its left and bottom edges and its sides, in shares of the group.
struct Place {
    left: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl Frame {
    /// The frame of `group`: `None` when it has no `Width` and `Height` above 0.
    pub(super) fn of(group: &Shape) -> Option<Frame> {
        let length = |name: &str| number(group, name).filter(|n| *n > 0.0);
        Some(Frame { width: length("Width")?, height: length("Height")? })
    }

    /// Half of a line `width` inches wide, in shares of the group, for a stroke across and for one down.
    pub(super) fn least(&self, width: f64) -> [f64; 2] {
        let half = width / 2.0 + NEAR;
        [half / self.width, half / self.height]
    }

    fn place(&self, member: &Shape) -> Option<Place> {
        let of = |name: &str| number(member, name);
        let (width, height) = (of("Width")?, of("Height")?);
        Some(Place {
            left: (of("PinX")? - of("LocPinX")?) / self.width,
            bottom: (of("PinY")? - of("LocPinY")?) / self.height,
            width: width / self.width,
            height: height / self.height,
        })
    }

    /// The four sides of the box of the cell `member`: bottom, top, left and right.
    pub(super) fn sides(&self, member: &Shape) -> Option<[Piece; 4]> {
        let Place { left, bottom, width, height } = self.place(member)?;
        let (right, top) = (left + width, bottom + height);
        let across = |at| Piece { axis: Axis::Across, at, from: left, to: right };
        let down = |at| Piece { axis: Axis::Down, at, from: bottom, to: top };
        Some([across(bottom), across(top), down(left), down(right)])
    }

    /// The strokes of the lines `member`, a move and a line for each in its one `Geometry` section; `None` when the section says something else.
    pub(super) fn strokes(&self, member: &Shape) -> Option<Vec<Piece>> {
        let place = self.place(member)?;
        let section = outline(member)?;
        let point = |row: &Row, moves: &str| {
            let at = |name: &str| row.cells.get(name)?.value.as_ref()?.number().filter(|n| n.is_finite());
            (row.row_type.as_deref() == Some(moves))
                .then(|| Some((place.left + at("X")? * place.width, place.bottom + at("Y")? * place.height)))
                .flatten()
        };
        let mut rows = section.rows.iter().filter(|row| !row.del);
        let mut strokes = Vec::with_capacity(section.rows.len() / 2);
        while let Some(start) = rows.next() {
            let (x0, y0) = point(start, "RelMoveTo")?;
            let (x1, y1) = point(rows.next()?, "RelLineTo")?;
            strokes.push(if (y0 - y1).abs() <= NEAR {
                Piece { axis: Axis::Across, at: y0, from: x0.min(x1), to: x0.max(x1) }
            } else if (x0 - x1).abs() <= NEAR {
                Piece { axis: Axis::Down, at: x0, from: y0.min(y1), to: y0.max(y1) }
            } else {
                return None;
            });
        }
        Some(strokes)
    }

    /// Writes `strokes` as the outline of the lines `member`, in the place of the strokes it has.
    pub(super) fn write_strokes(&self, member: &mut Shape, strokes: &[Piece]) {
        let Some(place) = self.place(member) else { return };
        let Some(ix) = outline(member).map(|section| section.ix) else { return };
        let share = |u: f64, origin: f64, side: f64| Cell::constant(Value::number9((u - origin) / side));
        let mut made = Vec::with_capacity(strokes.len().saturating_mul(2));
        for stroke in strokes {
            let ends = match stroke.axis {
                Axis::Across => [(stroke.from, stroke.at), (stroke.to, stroke.at)],
                Axis::Down => [(stroke.at, stroke.from), (stroke.at, stroke.to)],
            };
            for ((x, y), row_type) in ends.into_iter().zip(["RelMoveTo", "RelLineTo"]) {
                let mut row = Row { ix: u32::try_from(made.len().saturating_add(1)).ok(), ..Row::default() };
                row.row_type = Some(Arc::from(row_type));
                // A new row holds nothing that a cell could move, and takes the two.
                let _ = row.put_cell(&CellName::new("X"), share(x, place.left, place.width));
                let _ = row.put_cell(&CellName::new("Y"), share(y, place.bottom, place.height));
                made.push(Arc::new(row));
            }
        }
        let sheet = Arc::make_mut(&mut member.sheet);
        // The section is there: `strokes` read it from this sheet. Only its rows change, so nothing beside it moves.
        if let Ok(section) = sheet.section_mut(&SectionKey::new("Geometry", ix)) {
            section.replace_rows(Rows::from(made));
        }
    }
}

/// The one `Geometry` section of the lines `member`; `None` when it has none or several.
fn outline(member: &Shape) -> Option<&Section> {
    let mut outlines = member.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del);
    let (section, None) = (outlines.next()?, outlines.next()) else { return None };
    Some(section)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/tables/ungroup/strokes/tests.rs"]
mod tests;
