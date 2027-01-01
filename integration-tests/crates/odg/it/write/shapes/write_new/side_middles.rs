//! The four connection rows the reader gives every shape it reads, the middles of its sides.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};

use super::{at, row};
use crate::write::shapes::write_units::in_centimetres;

/// The rows of a box of `w` by `h` inches, with `Type` 0 and the directions the engine's rows and the reader's hold: into the shape, and out of one that has no inside, as a line.
pub(super) fn rows(w: f64, h: f64) -> Section {
    let mut connection = Section::new("Connection", None);
    let sides = [
        (Some("Width*0.5"), w / 2.0, Some("Height"), h),
        (None, 0.0, Some("Height*0.5"), h / 2.0),
        (Some("Width*0.5"), w / 2.0, None, 0.0),
        (Some("Width"), w, Some("Height*0.5"), h / 2.0),
    ];
    let into = if w > 0.0 && h > 0.0 { 1.0 } else { -1.0 };
    let directions = [(0.0, -into), (into, 0.0), (0.0, into), (-into, 0.0)];
    for (i, ((xf, xv, yf, yv), (dx, dy))) in sides.into_iter().zip(directions).enumerate() {
        let [x, y] = at(xf, xv, yf, yv);
        connection.rows.push(row("", i as u32, &[x, y, ("DirX", None, dx), ("DirY", None, dy), ("Type", None, 0.0)]));
    }
    connection
}

/// `shape` holding the four side-middle connection rows, which the reader gives every shape it reads, a line's and a connector's too: a shape
/// that holds them carries nothing of them, and one that holds none carries that it has none.
pub fn with_side_middles(mut shape: Shape) -> Shape {
    let side = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
    let rows = Arc::new(rows(side("Width"), side("Height")));
    Arc::make_mut(&mut shape.sheet).sections.push(rows);
    in_centimetres(shape)
}
