//! The polygons of a StarView metafile: straight ones, lists of them, and curved ones with a flag for each point.

use crate::geom::{Op, P};

use super::cursor::Cursor;

/// The flag of a point that is a handle of a curve.
const CONTROL: u8 = 2;

/// A polygon: a 16-bit count and points.
pub(super) fn polygon(c: &mut Cursor) -> Option<Vec<P>> {
    let n = usize::from(c.u16()?);
    let n = c.counted(n, 8)?;
    (0..n).map(|_| c.point()).collect()
}

/// A polypolygon: a 16-bit count and polygons.
pub(super) fn polygons(c: &mut Cursor) -> Option<Vec<Vec<P>>> {
    let n = usize::from(c.u16()?);
    let n = c.counted(n, 2)?;
    (0..n).map(|_| polygon(c)).collect()
}

/// A curved polygon, a block of points and their flags, as an open outline.
pub(super) fn curved(c: &mut Cursor) -> Option<Vec<Op>> {
    let (_, mut body) = c.block()?;
    let points = polygon(&mut body)?;
    let flags = if body.flag()? { body.take(points.len())? } else { &[] };
    Some(outline_of(&points, flags))
}

/// The open outline through `points`.
pub(super) fn outline(points: &[P]) -> Vec<Op> {
    outline_of(points, &[])
}

/// The open outline through points with flags: two handles between two points are a cubic curve. A single handle between two points
/// is passed over (a straight line), and handles with no point after them are points of the outline.
fn outline_of(points: &[P], flags: &[u8]) -> Vec<Op> {
    let control = |i: usize| flags.get(i) == Some(&CONTROL);
    let mut ops = Vec::with_capacity(points.len());
    let mut at = 0;
    while let Some(&point) = points.get(at) {
        if ops.is_empty() {
            ops.push(Op::M(point));
            at += 1;
        } else if !control(at) {
            ops.push(Op::L(point));
            at += 1;
        } else if let (Some(&second), Some(&end), true, false) = (points.get(at + 1), points.get(at + 2), control(at + 1), control(at + 2)) {
            ops.push(Op::C(point, second, end));
            at += 3;
        } else if points.len() > at + 1 && !control(at + 1) {
            at += 1;
        } else {
            ops.push(Op::L(point));
            at += 1;
        }
    }
    ops
}
