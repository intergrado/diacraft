//! The box of the stand-in of a line master turned into the line's frame.

use diacraft_doc::{Cell, CellAddr, Sheet, Value};

use crate::draw::line_frame_cells;

/// The sides of a text block and the block's own pin along each.
const BLOCK_SIDES: [(&str, &str, &str); 2] = [("TxtLocPinX", "TxtWidth", "Width"), ("TxtLocPinY", "TxtHeight", "Height")];

/// Turns the box of the stand-in `sheet` into the frame of a line that is `thick` high. The line runs from the middle of the side the arrow's tail is on to the middle of the side its
/// tip is on, and keeps a box: as long as the file's and as high as the master draws it. A box flipped across (`FlipX`, the file's `flipH`) is a line that runs the other way with
/// `FlipY` turned about, which puts every point of the frame where the box had it. The file's flip does not turn the label, but a line that runs the other way does, so the label's own
/// turn (`TxtAngle`) takes that back, and its own pin goes to the other edge of its block along both sides; a save reads the flip from it. → what a height in the frame is now of what it
/// was, or `None` for a sheet that holds no box, whose shape stays the stand-in.
pub(super) fn lay_as_line(sheet: &mut Sheet, thick: f64) -> Option<f64> {
    let held = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let (x, y) = (held("PinX")?, held("PinY")?);
    let (width, height) = (held("Width")?, held("Height")?);
    let turn = held("Angle").unwrap_or(0.0);
    let (flip_x, flip_y) = (held("FlipX").is_some_and(|v| v != 0.0), held("FlipY").is_some_and(|v| v != 0.0));
    let along = if flip_x { -width / 2.0 } else { width / 2.0 };
    let (dx, dy) = (along * turn.cos(), along * turn.sin());
    let (begin, end) = ((x - dx, y - dy), (x + dx, y + dy));
    let length = |v: f64| Value::from_number(v).map(|v| Cell::constant(v).with_unit("IN"));
    let middle = Cell::with_formula("Height*0.5", Value::from_number(thick / 2.0)).with_unit("IN");
    let mut laid = vec![("BeginX", length(begin.0)?), ("BeginY", length(begin.1)?), ("EndX", length(end.0)?), ("EndY", length(end.1)?)];
    laid.extend(line_frame_cells(begin, end).into_iter().filter(|(name, _)| !matches!(*name, "Height" | "LocPinY")));
    laid.extend([("Height", length(thick)?), ("LocPinY", middle)]);
    if flip_x != flip_y {
        laid.push(("FlipY", Cell::constant(Value::from_number(1.0)?)));
    }
    // The label reads as it did in the box, which no flip turns: the box's `TxtAngle` already has the sign of the box's flips, and the line that runs the other way, with its one flip
    // put in the other cell, has the same label on the page when its turn is the box's plus the half turn of the way it runs.
    let was = held("TxtAngle").unwrap_or(0.0);
    let label = (was + if flip_x { std::f64::consts::PI } else { 0.0 }).rem_euclid(std::f64::consts::TAU);
    if (label - was).abs() > 1e-9 {
        laid.push(("TxtAngle", Cell::constant(Value::from_number(label)?).with_unit("DEG")));
    }
    if flip_x {
        laid.extend(mirrored_pins(sheet));
    }
    sheet.remove_cell(&CellAddr::direct("FlipX"));
    sheet.remove_cell(&CellAddr::direct("FlipY"));
    for (name, cell) in laid {
        sheet.set_cell(&CellAddr::direct(name), cell).ok()?;
    }
    Some(if height > 0.0 { thick / height } else { 1.0 })
}

/// The block's own pins of `sheet` that are not in the middle of their side, at the other edge of the block: a block turned a half turn about its pin on the shape lies where it did
/// when its own pin is mirrored as well. A pin the sheet does not hold is the master's, whose block is in the middle of the line.
fn mirrored_pins(sheet: &Sheet) -> Vec<(&'static str, Cell)> {
    let number = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    BLOCK_SIDES
        .into_iter()
        .filter_map(|(pin, size, frame)| {
            let cell = sheet.cell(pin)?;
            let (at, side) = (number(pin)?, number(size).or_else(|| number(frame))?);
            let other = side - at;
            if (other - at).abs() <= 1e-9 {
                return None;
            }
            let value = Value::from_number(other)?;
            let mirrored = match cell.formula.text() {
                Some(formula) => Cell::with_formula(&format!("{size}-({formula})"), Some(value)),
                None => Cell::constant(value),
            };
            Some((pin, mirrored.with_unit(cell.unit.as_deref().unwrap_or("IN"))))
        })
        .collect()
}
