//! Connection points (S-R31): a shape's `Connection` section, and the rows the reader adds for fixed ends.
//!
//! * **A shape has the four standard rows** of the `.odg` reader, **or one row for each point of `points=[[x, y], ...]`** in their
//!   place, **or none** for `points=[]` and `connectable=0`. The `points` text is read in one pass, up to what a section holds less a room for added rows. A point of the list
//!   turns with the shape's `direction` and may be mirrored by its flips ([`Posed`]); the four, the middles of the sides, stay as they are.
//! * **A row the reader adds** for a fixed end where no row is (within 0.5 px) goes after the others, as a share of the box so that a resize keeps it, with its
//!   direction **the inward normal of the nearest side** (ties in the order top, right, bottom, left), so that a right-angle route leaves the shape across that side. A row on the stem
//!   of a lifeline faces no way, since a message leaves a stem to either side ([`free_on_stem`]).
//! * **A grid finds the row** an end is at: built once for each shape that a fixed end names, in cells half a px across; a lookup visits nine cells and charges
//!   their rows before comparing them.

mod base;
mod cp;
mod grid;
mod posed;
pub(in crate::model) use base::{Base, MOST_POINTS};
pub(in crate::model) use cp::Cp;
pub(in crate::model) use grid::{Grid, WITHIN};
pub(in crate::model) use posed::Posed;
use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Value, round9};

use super::perimeter::Outline;
use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::read::geom::{PX_PER_IN, Pt};

/// A point the reader adds for a fixed end: where it is in the box, in px from the top-left corner (y down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Added {
    pub(in crate::model) at: Pt,
}

/// The model's `DirX` and `DirY` of a point that a connector leaves by the way `out`: the opposite, into the box. A box with no width or no height has no inside, and a point of it faces that way.
fn facing(out: (f64, f64), w: f64, h: f64) -> (f64, f64) {
    if w > 0.0 && h > 0.0 { (0.0 - out.0, 0.0 - out.1) } else { out }
}

/// The outward normal of the side of the box that `at` is nearest (y up): a tie of neighbouring sides goes in the order top, right, bottom, left, and
/// a point as near to two opposite sides as to any has none.
pub(in crate::model) fn outward(at: Pt, w: f64, h: f64) -> (f64, f64) {
    let (left, right, top, bottom) = (at.x, w - at.x, at.y, h - at.y);
    let mut best = ((0.0, 1.0), top);
    for (dir, gap) in [((1.0, 0.0), right), ((0.0, -1.0), bottom), ((-1.0, 0.0), left)] {
        // NaN is no nearer than anything: `<` is false for it.
        if gap < best.1 {
            best = (dir, gap);
        }
    }
    // The middle of a shape.
    let nearest = |gap: f64| (gap - best.1).abs() <= 1e-6;
    if nearest(top) && nearest(bottom) || nearest(left) && nearest(right) {
        return (0.0, 0.0);
    }
    best.0
}

/// The rows of a shape's own that a `Base` is, as the `Connection` section's rows (`IX` from 0). `w` and `h` are the box's size in inches.
pub(in crate::model) fn base_rows(forms: &mut Forms<'_>, base: &Base, w: f64, h: f64) -> Result<Vec<Arc<Row>>, DrawioError> {
    match base {
        Base::Standard => {
            let fixed = [(0.5, 1.0, (0.0, 1.0)), (0.0, 0.5, (-1.0, 0.0)), (0.5, 0.0, (0.0, -1.0)), (1.0, 0.5, (1.0, 0.0))];
            fixed
                .iter()
                .enumerate()
                .map(|(ix, (fx, fy, out))| {
                    let dir = facing(*out, w, h);
                    let cells = vec![
                        ("X", forms.share("Width", *fx, w)?),
                        ("Y", forms.share("Height", *fy, h)?),
                        ("DirX", Cell::number(dir.0)),
                        ("DirY", Cell::number(dir.1)),
                        ("Type", Cell::number(0.0)),
                    ];
                    Ok(Row::indexed(u32::try_from(ix).unwrap_or(u32::MAX), None, cells))
                })
                .collect()
        }
        Base::List(list) => list
            .iter()
            .enumerate()
            .map(|(ix, c)| {
                let (u, v) = c.shares(w * 100.0, h * 100.0);
                let at = Pt { x: u * w * 100.0 + c.dx, y: v * h * 100.0 + c.dy };
                let dir = facing(outward(at, w * 100.0, h * 100.0), w, h);
                let cells = vec![
                    ("X", shifted(forms, "Width", u, w, c.dx / 100.0)?),
                    ("Y", shifted(forms, "Height", 1.0 - v, h, -c.dy / 100.0)?),
                    ("DirX", Cell::number(dir.0)),
                    ("DirY", Cell::number(dir.1)),
                    ("Type", Cell::number(0.0)),
                ];
                Ok(Row::indexed(u32::try_from(ix).unwrap_or(u32::MAX), None, cells))
            })
            .collect(),
        Base::None => Ok(Vec::new()),
    }
}

/// The row the reader adds for a point `a` of a box of `w` by `h` inches, with the index `ix`: a share of the box in each direction, so that a resize keeps the point on it.
pub(in crate::model) fn added_row(forms: &mut Forms<'_>, ix: u32, a: &Added, w: f64, h: f64) -> Result<Arc<Row>, DrawioError> {
    let (wp, hp) = (w * 100.0, h * 100.0);
    let share = |p: f64, size: f64| if size > 0.0 { p / size } else { 0.0 };
    let (u, v) = (share(a.at.x, wp), share(a.at.y, hp));
    let x = if wp > 0.0 { shifted(forms, "Width", u, w, 0.0)? } else { Cell::inches(a.at.x / 100.0) };
    let y = if hp > 0.0 { shifted(forms, "Height", 1.0 - v, h, 0.0)? } else { Cell::inches(h - a.at.y / 100.0) };
    let dir = facing(outward(a.at, wp, hp), w, h);
    Ok(Row::indexed(ix, None, vec![("X", x), ("Y", y), ("DirX", Cell::number(dir.0)), ("DirY", Cell::number(dir.1)), ("Type", Cell::number(0.0))]))
}

/// The cell `of * share` (a share of `Width` or `Height`, which is `size` inches) plus `offset` inches: the constant for a share of 0, `of` bare for 1, and a sum when there is an offset.
/// A share is told to nine places, so that one worked out from a place in px is written as the one a `points` list gives.
pub(in crate::model) fn shifted(forms: &mut Forms<'_>, of: &str, share: f64, size: f64, offset: f64) -> Result<diacraft_doc::Cell, DrawioError> {
    let given = if share.is_finite() { share } else { 0.0 };
    let share = round9(given);
    let base = if share == 0.0 {
        None
    } else if share == 1.0 {
        Some(of.to_owned())
    } else if share < 0.0 {
        Some(format!("-{of}*{}", Value::number9(-share).text()))
    } else {
        Some(format!("{of}*{}", Value::number9(share).text()))
    };
    let total = given * size + offset;
    match (base, offset == 0.0) {
        (None, true) => Ok(Cell::inches(0.0)),
        (None, false) => Ok(Cell::inches(offset)),
        (Some(b), true) => forms.length(&b, total),
        (Some(b), false) => {
            let sign = if offset < 0.0 { '-' } else { '+' };
            forms.length(&format!("{b}{sign}{}", Value::number9(offset.abs()).text()), total)
        }
    }
}

/// The `Connection` section of a shape: its own rows and the rows the reader added, `IX` from 0. `None` when it has no row.
pub(in crate::model) fn section(forms: &mut Forms<'_>, base: &Base, added: &[Added], w: f64, h: f64) -> Result<Option<Arc<Section>>, DrawioError> {
    let mut rows = base_rows(forms, base, w, h)?;
    let first = u32::try_from(base.count()).unwrap_or(u32::MAX);
    for (k, a) in added.iter().enumerate() {
        rows.push(added_row(forms, first.saturating_add(u32::try_from(k).unwrap_or(u32::MAX)), a, w, h)?);
    }
    if rows.is_empty() {
        return Ok(None);
    }
    let mut section = Section::new("Connection", None);
    section.rows = rows.into();
    Ok(Some(Arc::new(section)))
}

/// Takes the direction from each row of `section` that is on the stem `stem` of a shape of `w` by `h` inches: every row the reader added there, and of the shape's `own` rows
/// those that lie between the stem's ends. An own row at its end is at a side of the box, and faces that way.
pub(in crate::model) fn free_on_stem(section: &mut Arc<Section>, own: usize, stem: &Outline, (w, h): (f64, f64)) {
    let on_stem = |row: &Row, n: usize| {
        let at = |cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(Value::number);
        let (Some(x), Some(y)) = (at("X"), at("Y")) else { return false };
        let inside = |v: f64, size: f64| v > 1.0e-6 && v < size - 1.0e-6;
        stem.stem_holds(Pt { x: x * PX_PER_IN, y: (h - y) * PX_PER_IN }) && (n >= own || inside(x, w) && inside(y, h))
    };
    let found: Vec<usize> = section.rows.iter().enumerate().filter(|(n, row)| on_stem(row, *n)).map(|(n, _)| n).collect();
    if found.is_empty() {
        return;
    }
    let section = Arc::make_mut(section);
    for n in found {
        if let Some(row) = section.rows.get_mut(n) {
            let row = Arc::make_mut(row);
            for cell in ["DirX", "DirY"] {
                row.cells.put(cell, Cell::number(0.0));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/points/tests.rs"]
mod tests;
