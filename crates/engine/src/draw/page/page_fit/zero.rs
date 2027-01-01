//! **The rulers' zero stays with the drawing**: where Auto Size carries the drawing, each ruler's origin moves by as much, so that the numbers of the
//! shapes are those of before.

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, SheetRef, Value, WriteOrigin, WriteOutcome};

use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::stencil::number_text;

use super::EDGE;

/// Each axis: the ruler's origin and the grid's.
const AXES: [(&str, &str); 2] = [("XRulerOrigin", "XGridOrigin"), ("YRulerOrigin", "YGridOrigin")];

/// Moves the ruler's zero of page `page` by `carry`, in drawing units, and the grid's origin with it where the two were one. An origin under `GUARD` stays. → the cells written.
pub(super) fn move_zero(doc: &mut Document, page: u32, carry: P) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let sheet = SheetRef::Page(page);
    let mut moved: Vec<(&str, f64)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for ((ruler, grid), by) in AXES.into_iter().zip([carry.0, carry.1]) {
            if by.abs() <= EDGE {
                continue;
            }
            let (zero, lines) = (reader.number(&sheet, ruler), reader.number(&sheet, grid));
            moved.push((ruler, zero + by));
            if (lines - zero).abs() <= EDGE {
                moved.push((grid, lines + by));
            }
        }
    }
    let writes = moved.iter().map(|(name, value)| {
        let edit = CellEdit::Value(Value::from_text(&number_text(*value)));
        (sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
    });
    let outcomes = doc.write_batch(writes.collect())?;
    let written = moved.iter().zip(outcomes).filter(|(_, outcome)| *outcome != WriteOutcome::KeptGuarded);
    Ok(written.map(|((name, _), _)| (sheet.clone(), CellAddr::direct(name))).collect())
}
