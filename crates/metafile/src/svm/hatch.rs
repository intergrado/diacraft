//! A hatch (126): hairlines of one to three sets, cut at the polypolygon.

use crate::clip::{self, ClipError};
use crate::geom::{self, Op, P};
use crate::model::{Fill, Paint};

use super::clipping::meet;
use super::color::old_color;
use super::cursor::Cursor;
use super::player::{Player, hairline};
use super::polygon;

/// The most lines a hatch may have: past them the area is filled.
const MOST_LINES: f64 = 100_000.0;

/// What the hatch block says.
struct Hatch {
    /// The turns of the sets, in radians.
    angles: Vec<f64>,
    color: [u8; 4],
    distance: f64,
}

impl Hatch {
    /// The lines in the units of the actions, over the box of the polygons and no further than the frame; `None` when there are too many.
    fn lines(&self, p: &Player, polygons: &[Vec<P>]) -> Option<Vec<Op>> {
        let Some(bbox) = bounds_of(polygons.iter().flatten().copied()) else { return Some(Vec::new()) };
        let Some(back) = p.to_frame().inverse() else { return Some(Vec::new()) };
        let seen = bounds_of(corners(p.frame_box()).map(|q| back.apply(q)))?;
        let mut ops = Vec::new();
        let mut total = 0.0;
        for angle in &self.angles {
            let (sin, cos) = angle.sin_cos();
            // e tells the line a point is on, s where on the line it is.
            let e = |q: P| q[0] * sin + q[1] * cos;
            let s = |q: P| q[0] * cos - q[1] * sin;
            let base = corners(bbox).map(e).fold(f64::INFINITY, f64::min);
            let span = |of: [f64; 4], f: &dyn Fn(P) -> f64| {
                corners(of).map(f).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let (boxed, framed) = (span(bbox, &e), span(seen, &e));
            let first = ((framed.0 - base) / self.distance).ceil().max(1.0);
            // A line on the far edge is drawn, whatever the rounding of its place.
            let last = ((boxed.1.min(framed.1) - base) / self.distance + 1.0e-6).floor();
            let count = (last - first + 1.0).max(0.0);
            total += count;
            if total > MOST_LINES {
                return None;
            }
            let along = span(bbox, &s);
            let mut k = first;
            while k <= last {
                let place = base + k * self.distance;
                let at = |s: f64| [place * sin + s * cos, place * cos - s * sin];
                ops.push(Op::M(at(along.0)));
                ops.push(Op::L(at(along.1)));
                k += 1.0;
            }
        }
        Some(ops)
    }
}

/// Plays a hatch; `None` for a broken one.
pub(super) fn draw(p: &mut Player, c: &mut Cursor) -> Option<()> {
    let polygons = polygon::polygons(c)?;
    let hatch = read(c)?;
    let ops: Vec<Op> = polygons.iter().flat_map(|points| geom::poly(points, true)).collect();
    let frame = geom::transformed(&ops, &p.to_frame());
    let Some(color) = p.ink(hatch.color) else { return Some(()) };
    let Some(lines) = hatch.lines(p, &polygons) else {
        p.cv.budget.note_cap("hatch lines");
        p.frame_path(&frame, Some(Fill { paint: Paint::Solid(color), even_odd: true }), None);
        return Some(());
    };
    let before = p.state.clip.clone();
    let area = clip::part_of(&frame, true).map(clip::single).ok_or(ClipError::Cannot);
    meet(p, &area.unwrap_or_else(|_| clip::nothing()));
    p.path(&lines, None, Some(hairline(color)));
    p.state.clip = before;
    Some(())
}

fn read(c: &mut Cursor) -> Option<Hatch> {
    let (_, mut body) = c.block()?;
    let style = body.u16()?;
    let [r, g, b] = old_color(&mut body)?;
    let distance = f64::from(body.i32()?);
    let angle = (f64::from(body.u16()?) / 10.0).to_radians();
    // One set, a second across it, a third between them.
    let turns: &[f64] = match style {
        0 => &[0.0],
        1 => &[0.0, 90.0],
        2 => &[0.0, 90.0, 45.0],
        _ => return None,
    };
    let angles = turns.iter().map(|t| angle + t.to_radians()).collect();
    (distance > 0.0).then_some(Hatch { angles, color: [r, g, b, 255], distance })
}

fn corners([l, t, r, b]: [f64; 4]) -> impl Iterator<Item = P> {
    [[l, t], [r, t], [r, b], [l, b]].into_iter()
}

fn bounds_of(points: impl Iterator<Item = P>) -> Option<[f64; 4]> {
    let ops: Vec<Op> = points.map(Op::L).collect();
    geom::bounds(&ops)
}
