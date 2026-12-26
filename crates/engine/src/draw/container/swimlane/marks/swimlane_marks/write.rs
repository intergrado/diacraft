//! What a part of a flowchart with lanes is given: cells and a `UniqueID`.

use diacraft_doc::{Cell, CellAddr, Document, RawAttrs};

use super::unique_ids::UNIQUE_ID;
use crate::draw::{Problem, shape_mut};

/// What the shape at `at` of the page's list is given.
pub(super) struct Write {
    pub(super) at: usize,
    pub(super) cells: Vec<(CellAddr, Cell)>,
    pub(super) unique_id: Option<String>,
}

/// Writes `writes` on page `page`. Nothing reads these cells, so nothing is worked out again.
pub(super) fn apply(doc: &mut Document, page: u32, writes: Vec<Write>) -> Result<(), Problem> {
    for write in writes {
        let at = u32::try_from(write.at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
        let shape = shape_mut(doc, page, &[at]).ok_or_else(|| Problem::failed("a shape went away"))?;
        for (addr, cell) in write.cells {
            shape.counted_sheet().set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        if let Some(unique) = write.unique_id {
            shape.raw = with_unique_id(&shape.raw, &unique);
        }
    }
    Ok(())
}

/// The attributes `raw` with the `UniqueID` `unique`, in the place of the one they hold or after the others.
fn with_unique_id(raw: &RawAttrs, unique: &str) -> RawAttrs {
    let mut out = raw.clone();
    if raw.get(UNIQUE_ID).is_some() {
        out = RawAttrs::from_pairs(raw.iter().map(|(name, value)| (name, if name == UNIQUE_ID { unique } else { value })));
    } else {
        out.push(UNIQUE_ID, unique);
    }
    out
}
