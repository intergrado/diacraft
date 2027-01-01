//! The rows of the `User` section that hold the width and the height of the box of a path that stretches.

use std::sync::Arc;

use diacraft_doc::Row;

use super::space::Space;
use super::{Axis, named_row};
use crate::error::OdgError;
use crate::read::elements::stretch::{HEIGHT_ROW, WIDTH_ROW};
use crate::read::values::cells;
use crate::read::{Reader, cost};

/// A row for each way that stretches: the side of the view box, as many times as that side of the frame is longer than the other one.
pub(super) fn view_rows(r: &mut Reader, space: Space) -> Result<Vec<Arc<Row>>, OdgError> {
    let mut rows = Vec::new();
    for (axis, name, long, short) in [(Axis::X, WIDTH_ROW, "Width", "Height"), (Axis::Y, HEIGHT_ROW, "Height", "Width")] {
        if space.row(axis).is_none() {
            continue;
        }
        let view = cells::number(space.view(axis)).text().to_owned();
        let cell = r.forms.cell(&format!("{view}*IF({short}>0,MAX(1,{long}/{short}),1)"), space.extent(axis), None);
        r.take_items(cost::ROW)?;
        r.take_cells(1)?;
        rows.push(named_row(name, vec![("Value", cell)]));
    }
    Ok(rows)
}
