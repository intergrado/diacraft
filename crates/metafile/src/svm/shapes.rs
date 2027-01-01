//! The filled shapes and pixels of a metafile.

use crate::geom::{self, ArcKind, Op, P};
use crate::model::{Fill, Paint};

use super::color::color;
use super::cursor::Cursor;
use super::player::{Player, hairline};
use super::polygon;

/// Plays a shape action; `None` for a broken one.
pub(super) fn draw(p: &mut Player, kind: u16, version: u16, c: &mut Cursor) -> Option<()> {
    match kind {
        100 => {
            let at = c.point()?;
            let color = color(c)?;
            pixel(p, at, color);
        }
        101 => {
            let at = c.point()?;
            let line = p.state.line;
            pixel(p, at, line);
        }
        103 => p.shape(&rectangle(c.rect()?)),
        104 => p.shape(&rounded(c)?),
        105 => {
            if let Some([l, t, r, b]) = normalized(c.rect()?) {
                p.shape(&geom::ellipse(l, t, r, b));
            }
        }
        106..=108 => arc(p, kind, c)?,
        110 => p.shape(&closed(polygon_of(version, c)?)),
        111 => p.shape(&several(version, c)?),
        142 => transparent(p, c)?,
        _ => {}
    }
    Some(())
}

/// The rectangle with its edges in order; `None` for one of no width or height, which draws nothing.
pub(super) fn normalized([left, top, right, bottom]: [f64; 4]) -> Option<[f64; 4]> {
    let out = [left.min(right), top.min(bottom), left.max(right), top.max(bottom)];
    (out[0] < out[2] && out[1] < out[3]).then_some(out)
}

fn rectangle(r: [f64; 4]) -> Vec<Op> {
    normalized(r).map_or_else(Vec::new, |[l, t, r, b]| geom::rect(l, t, r, b))
}

/// A rectangle with corners that are quarter ellipses of two radii.
fn rounded(c: &mut Cursor) -> Option<Vec<Op>> {
    let rect = c.rect()?;
    let (across, down) = (f64::from(c.u32()?), f64::from(c.u32()?));
    Some(normalized(rect).map_or_else(Vec::new, |[l, t, r, b]| geom::round_rect(l, t, r, b, 2.0 * across, 2.0 * down)))
}

/// An arc (a line only), a pie or a chord: counter-clockwise from the ray to the first point to the ray to the second.
fn arc(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    let rect = c.rect()?;
    let (start, end) = (c.point()?, c.point()?);
    let Some([l, t, r, b]) = normalized(rect) else { return Some(()) };
    let shape = match kind {
        106 => ArcKind::Arc,
        107 => ArcKind::Pie,
        _ => ArcKind::Chord,
    };
    let ops = geom::arc_shape(l, t, r, b, start, end, shape);
    if shape == ArcKind::Arc {
        let line = p.state.line.and_then(|color| p.ink(color));
        p.path(&ops, None, line.map(hairline));
    } else {
        p.shape(&ops);
    }
    Some(())
}

/// The outline of the polygon of action 110: from version 2 on a curved one may replace it.
fn polygon_of(version: u16, c: &mut Cursor) -> Option<Vec<Op>> {
    let points = polygon::polygon(c)?;
    if version >= 2 && c.flag()? {
        return polygon::curved(c);
    }
    Some(if points.len() < 2 { Vec::new() } else { polygon::outline(&points) })
}

/// The outlines of a polypolygon, each closed: from version 2 on a curved polygon may replace one of them.
fn several(version: u16, c: &mut Cursor) -> Option<Vec<Op>> {
    let mut outlines: Vec<Vec<Op>> =
        polygon::polygons(c)?.iter().map(|points| if points.len() < 2 { Vec::new() } else { polygon::outline(points) }).collect();
    if version >= 2 {
        let count = usize::from(c.u16()?);
        for _ in 0..c.counted(count, 2)? {
            let index = usize::from(c.u16()?);
            let curve = polygon::curved(c)?;
            if let Some(outline) = outlines.get_mut(index) {
                *outline = curve;
            }
        }
    }
    Some(outlines.into_iter().flat_map(closed).collect())
}

fn closed(mut ops: Vec<Op>) -> Vec<Op> {
    if !ops.is_empty() {
        ops.push(Op::Z);
    }
    ops
}

/// A polypolygon at the opacity of 100 less the percent.
fn transparent(p: &mut Player, c: &mut Cursor) -> Option<()> {
    let ops: Vec<Op> = polygon::polygons(c)?.iter().filter(|points| points.len() >= 2).flat_map(|points| closed(polygon::outline(points))).collect();
    let percent = c.u16()?;
    if percent >= 100 {
        return Some(());
    }
    let fade = |[r, g, b, a]: [u8; 4]| {
        let a = u8::try_from(u16::from(a) * (100 - percent) / 100).unwrap_or(a);
        [r, g, b, a]
    };
    let (fill, line) = (p.state.fill, p.state.line);
    p.state.fill = fill.map(fade);
    p.state.line = line.map(fade);
    p.shape(&ops);
    p.state.fill = fill;
    p.state.line = line;
    Some(())
}

/// One device pixel of `color` at a point.
fn pixel(p: &mut Player, at: P, color: Option<[u8; 4]>) {
    let Some(color) = color.and_then(|color| p.ink(color)) else { return };
    let [x, y] = p.to_frame().apply(at);
    p.frame_path(&geom::rect(x, y, x + 1.0, y + 1.0), Some(Fill { paint: Paint::Solid(color), even_odd: false }), None);
}
