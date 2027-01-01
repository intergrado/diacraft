//! **The points of the poly-lines of Arrow Shapes**: Add Point and Remove Point of Multi-Line, Multi-Arrow and 2D Multi-Line. A
//! middle point is a control row (`Row_1` to `Row_8`) and `User.VertexCount` counts them with the two ends. Add Point puts a point into the middle of the last stretch and Remove Point takes the
//! last middle point away. `User.DiaCraftShare1` to `8` say how far from the begin's thickness to the end's each middle point stands, so that a point put into a stretch changes nothing that is
//! drawn.

use diacraft_doc::{CellAddr, Document, RowKey};

use crate::draw::Problem;
use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;
use crate::stencil::number_text;

/// The most middle points a poly-line has: the control rows that stand for them.
pub(in crate::stencil) const MOST_MIDDLE: u8 = 8;

/// Add Point.
pub(in crate::stencil) const ADD_POINT: Handler = Handler { key: "arrows.add_point", word: "add_point", run: add_point };
/// Remove Point.
pub(in crate::stencil) const REMOVE_POINT: Handler = Handler { key: "arrows.remove_point", word: "remove_point", run: remove_point };

/// The number a cell of the shape works out to, finite.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    super::super::shape_number(doc, page, id, addr).filter(|n| n.is_finite())
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// The cell `cell` of the control row of the middle point `n`.
fn control(n: u8, cell: &str) -> CellAddr {
    CellAddr::in_row("Control", None, RowKey::name(&format!("Row_{n}")), cell)
}

/// How many middle points the shape has, as its figure counts them: `User.VertexCount` less the two ends, down to whole points and held to what the figure draws.
fn middles(doc: &Document, page: u32, id: u32) -> Result<u8, Problem> {
    let count = number(doc, page, id, &user("VertexCount")).ok_or_else(|| Problem::bad(format!("shape {id} has no count of its points")))?;
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 0..=8")]
    let middle = (count - 2.0).floor().clamp(0.0, f64::from(MOST_MIDDLE)) as u8;
    Ok(middle)
}

/// The place of the middle point `n`, in the shape's own frame.
fn place(doc: &Document, page: u32, id: u32, n: u8) -> Option<(f64, f64)> {
    Some((number(doc, page, id, &control(n, "X"))?, number(doc, page, id, &control(n, "Y"))?))
}

/// The share of the way from the begin's thickness to the end's that the middle point `n` stands at.
fn share(doc: &Document, page: u32, id: u32, n: u8) -> f64 {
    number(doc, page, id, &user(&format!("DiaCraftShare{n}"))).map_or(1.0, |share| share.clamp(0.0, 1.0))
}

fn write(page: u32, id: u32, addr: CellAddr, text: String) -> Write {
    Write { target: Target::Shape { id, page: Some(page), master: None }, addr, text, force: false }
}

/// The writes that set the control row of the middle point `n` at `(x, y)`, where `middle` is the line's height and `width` its length: along as a share of the length, so that the point keeps its
/// place as the line grows, and across as a distance from the middle line.
fn placed(page: u32, id: u32, n: u8, (x, y): (f64, f64), width: f64, middle: f64) -> [Write; 2] {
    let along = if width > 0.0 { x / width } else { 1.0 };
    [
        write(page, id, control(n, "X"), format!("Width*{}", number_text(along))),
        write(page, id, control(n, "Y"), format!("Height*0.5+{} in", number_text(y - middle))),
    ]
}

/// The middle of the last stretch, from `last` to `end`: on the straight part, or on the curve that goes through the points, whose tangent at `last` follows the point `before` it.
fn middle_of_the_last(before: (f64, f64), last: (f64, f64), end: (f64, f64), curved: bool) -> (f64, f64) {
    if !curved {
        return (f64::midpoint(last.0, end.0), f64::midpoint(last.1, end.1));
    }
    // The controls of the last Bézier piece of the curve, as the figure's formulas make them, and the piece at its half. The curve leaves the last point by the last stretch's share of
    // the two lengths that meet there, and comes to the end by a sixth.
    let stretch = (end.0 - last.0).hypot(end.1 - last.1);
    let previous = (last.0 - before.0).hypot(last.1 - before.1);
    let previous = if previous > 0.0 { previous } else { stretch };
    let pull = stretch / (3.0 * (previous + stretch)).max(0.000_001);
    let at_half = |before: f64, last: f64, end: f64| {
        let (first, second) = (last + (end - before) * pull, end - (end - last) / 6.0);
        (last + 3.0 * first + 3.0 * second + end) / 8.0
    };
    (at_half(before.0, last.0, end.0), at_half(before.1, last.1, end.1))
}

/// Puts a middle point into the middle of the last stretch.
fn add_point(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let held = middles(doc, page, id)?;
    if held >= MOST_MIDDLE {
        return Err(Problem::bad(format!("shape {id} has eight middle points, the most a line has")));
    }
    let size = |name: &str| number(doc, page, id, &CellAddr::direct(name)).ok_or_else(|| Problem::bad(format!("shape {id} has no {name}")));
    let (width, middle) = (size("Width")?, size("Height")? * 0.5);
    let end = (width, middle);
    let at = |n: u8| match n {
        0 => Some((0.0, middle)),
        n => place(doc, page, id, n),
    };
    let missing = || Problem::bad(format!("shape {id} has no handle for one of its points"));
    let (last, before) = (at(held).ok_or_else(missing)?, at(held.saturating_sub(1)).ok_or_else(missing)?);
    let curved = number(doc, page, id, &user("SegmentType")).is_some_and(|kind| (kind - 2.0).abs() < 0.5);
    let new = held + 1;
    let point = middle_of_the_last(before, last, end, curved);
    let from = if held == 0 { 0.0 } else { share(doc, page, id, held) };
    let mut writes: Vec<Write> = placed(page, id, new, point, width, middle).into();
    writes.push(write(page, id, user(&format!("DiaCraftShare{new}")), number_text(f64::midpoint(from, 1.0))));
    writes.push(write(page, id, user("VertexCount"), (new + 2).to_string()));
    apply(doc, &writes, true).map(|_| ())
}

/// Takes the last middle point away, and the line goes straight there.
fn remove_point(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let held = middles(doc, page, id)?;
    if held == 0 {
        return Err(Problem::bad(format!("shape {id} has no middle point to remove")));
    }
    let writes = [
        // A point not in use stands on the end.
        write(page, id, control(held, "X"), "Width*1".to_owned()),
        write(page, id, control(held, "Y"), "Height*0.5".to_owned()),
        write(page, id, user(&format!("DiaCraftShare{held}")), "1".to_owned()),
        write(page, id, user("VertexCount"), (held + 1).to_string()),
    ];
    apply(doc, &writes, true).map(|_| ())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/lines/poly_line/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/stencil/hooks/lines/poly_line/kani_proofs.rs"]
mod kani_proofs;
