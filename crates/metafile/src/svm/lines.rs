//! The lines and polylines of a metafile: only the line colour draws, and nothing is filled.

mod line_info;

use crate::geom::{self, Op, P};

use super::cursor::Cursor;
use super::player::{Player, hairline};
use super::polygon;
use line_info::LineInfo;

/// Plays a line (102) or a polyline (109); `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, version: u16, c: &mut Cursor) -> Option<()> {
    let points = if kind == 102 { vec![c.point()?, c.point()?] } else { polygon::polygon(c)? };
    let style = if version >= 2 { Some(LineInfo::read(c)?) } else { None };
    let mut ops = if points.len() < 2 { Vec::new() } else { polygon::outline(&points) };
    if kind == 109 && version >= 3 && c.flag()? {
        ops = polygon::curved(c)?;
    }
    let Some(color) = p.state.line.and_then(|color| p.ink(color)) else {
        p.cv.budget.work(geom::point_count(&ops));
        return Some(());
    };
    // A line whose last point is its first joins there.
    if ops.len() > 2 && ends_of(&ops).is_some_and(|(first, last)| first == last) {
        ops.push(Op::Z);
    }
    let stroke = match style {
        Some(style) => {
            let scale = p.header_scale();
            let frame = geom::transformed(&ops, &p.to_frame());
            style.stroke(color, (scale[0] * scale[1]).sqrt(), || visible_length(&frame, p.diagonal()))
        }
        None => hairline(color),
    };
    p.path(&ops, None, Some(stroke));
    Some(())
}

fn ends_of(ops: &[Op]) -> Option<(P, P)> {
    let end = |op: &Op| match *op {
        Op::M(q) | Op::L(q) | Op::C(_, _, q) => Some(q),
        Op::Z => None,
    };
    Some((end(ops.first()?)?, end(ops.last()?)?))
}

/// About how long the outline is where it can show: no piece counts for more than `most`.
fn visible_length(ops: &[Op], most: f64) -> f64 {
    let mut at: Option<P> = None;
    let mut all = 0.0;
    for op in ops {
        let to = match *op {
            Op::M(q) => {
                at = Some(q);
                continue;
            }
            Op::L(q) | Op::C(_, _, q) => q,
            Op::Z => continue,
        };
        if let Some(from) = at {
            all += (to[0] - from[0]).hypot(to[1] - from[1]).min(most);
        }
        at = Some(to);
    }
    all
}
