//! The box the outline of a polygon, a polyline or a path takes up on the page, from the cells the shape has now.
//!
//! LibreOffice measures the glue points of such an element in it. The measure is the reader's own ([`outline_extent`]): what is made here is the outline a read of the element gives, from the rows it
//! is written from.

use diacraft_doc::{Row, Sheet};

use super::shown::{geometry_sections, shown};
use super::{number, share_point};
use crate::read::Boxed;
use crate::read::elements::connectors::outline_extent;
use crate::read::elements::geometry::{Row as RowRead, Section as SectionRead};
use crate::write::elements::own::PageTurn;

/// The box of the outline `sheet` draws, on a shape of `size` whose page pose is `turn`, each row counted in `steps`. `None` for an outline the reader does not work the box of out (one with an
/// elliptical arc), and for rows of a form these elements do not say.
pub(super) fn outline_box(sheet: &Sheet, turn: PageTurn, size: (f64, f64), steps: &mut u64) -> Option<Boxed> {
    let sheet = shown(sheet);
    let mut sections = Vec::new();
    for section in geometry_sections(&sheet) {
        *steps = steps.saturating_add(section.rows.len() as u64);
        let rows = section.rows.iter().map(|row| row_read(row)).collect::<Option<Vec<_>>>()?;
        sections.push(SectionRead { rows, no_fill: false });
    }
    outline_extent(&sections, turn.angle, turn.mirrors(), size).map(Boxed::Outline)
}

/// The row as the reader has it before it is a row of the model: its points as shares of the frame.
fn row_read(row: &Row) -> Option<RowRead> {
    let (x, y) = share_point(row)?;
    let at = |name: &str| number(row, name);
    Some(match row.row_type.as_deref()? {
        "RelMoveTo" => RowRead::RelMoveTo(x, y),
        "RelLineTo" => RowRead::RelLineTo(x, y),
        "RelCubBezTo" => RowRead::RelCubBezTo { x, y, a: at("A")?, b: at("B")?, c: at("C")?, d: at("D")? },
        "RelQuadBezTo" => RowRead::RelQuadBezTo { x, y, a: at("A")?, b: at("B")? },
        _ => return None,
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/outline_box/tests.rs"]
mod tests;
