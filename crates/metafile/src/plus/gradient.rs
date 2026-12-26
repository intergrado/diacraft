//! The gradient brushes of EMF+: a linear one and a path one, read from the data of their brush objects.

mod ring;

use std::sync::Arc;

use super::{Brush, argb, f32_at, parse_path};
use crate::bytes::Bytes;
use crate::geom::{Op, P};
use crate::limits::Budget;
use crate::model::{Boundary, BoundaryPaint, Paint, RadialPaint};
use crate::xf::Xf;
use ring::Ring;

/// The most a focus scale counts for: at 1 the centre's colour would fill the whole boundary and leave no way out from it.
const MOST_FOCUS: f64 = 1.0 - 1.0e-6;

/// How the colours of a gradient run from its start to its end.
struct Run {
    stops: Stops,
    /// The share of the end's colour at each place; `None` when the stops are preset colours.
    factors: Option<Vec<(f64, f64)>>,
    /// Where the data after them begins.
    end: usize,
}

/// Colour stops: an offset and a colour each.
type Stops = Arc<[(f64, [u8; 4])]>;

/// A linear gradient, `d` at its flags. The vertical blend factors (flag 0x10) are not drawn.
pub(super) fn linear(b: Bytes, d: usize) -> Option<Brush> {
    let flags = b.u32(d)?;
    let rect = [b.f64_f32(d + 8)?, b.f64_f32(d + 12)?, b.f64_f32(d + 16)?, b.f64_f32(d + 20)?];
    let (start, end) = (argb(b.u32(d + 24)?), argb(b.u32(d + 28)?));
    let (transform, at) = transform(b, flags, d + 40)?;
    let stops = run(start, end, b, flags, at)?.stops;
    Some(Brush::Linear { rect, stops, transform, left_out: flags & 0x10 != 0 })
}

/// A path gradient, `d` at its flags: the centre's colour in the middle of the boundary's box and the surrounding colours on the boundary, one for
/// each of its points. A boundary that is an ellipse of one colour is played as a radial gradient, which is the same. So is one with
/// no area, or with a point or a focus scale that is no use, for want of better.
///
/// The centre is the middle of the box whatever point the centre field holds: a file can hold a corner of the boundary,
/// and the picture must still be light in the middle of its shape. The box is that of the boundary's stored points, a Bézier's control
/// points included, as for the radii. The field is used only when the boundary has no finite point, and so no middle.
///
/// The preset colours and the blend factors run from the boundary (0) to the centre (1), a radial fill the other way, so they are turned
/// round.
pub(super) fn path(b: Bytes, d: usize, budget: &mut Budget) -> Option<Brush> {
    let flags = b.u32(d)?;
    let center_color = argb(b.u32(d + 8)?);
    let stored = [b.f64_f32(d + 12)?, b.f64_f32(d + 16)?];
    let n = b.count(d + 20)?;
    if n == 0 || n > 4096 {
        return None;
    }
    let colors: Vec<[u8; 4]> = b.slice(d.checked_add(24)?, n * 4)?.as_chunks::<4>().0.iter().map(|c| argb(u32::from_le_bytes(*c))).collect();
    let (ops, at) = boundary(b, flags, d + 24 + n * 4, budget)?;
    let (transform, at) = transform(b, flags, at)?;
    // With no colours of its own the ramp is the surrounding colour at 0 and the centre's at 1.
    let run = run(*colors.first()?, center_color, b, flags, at)?;
    let nearest = ellipse_in_the_box(&ops, stored, run.stops.iter().rev().map(|&(p, c)| (1.0 - p, c)).collect());
    let focus = if flags & 0x40 != 0 { focus_scales(b, run.end) } else { Some([0.0; 2]) };
    let ring = Ring::of(&ops, &colors).filter(|ring| ring.has_an_area(nearest.center));
    let (paint, left_out) = match (ring, focus) {
        (Some(ring), Some(focus)) if focus != [0.0; 2] || !ring.is(&nearest) || run.factors.is_some() && !ring.is_of_one_color() => {
            let blend = run.factors.map(|f| f.iter().rev().map(|&(p, share)| (1.0 - p, 1.0 - share)).collect());
            let boundary = Boundary { points: ring.points, colors: ring.colors, nearest, center_color, focus, blend };
            (Paint::Boundary(Arc::new(BoundaryPaint { boundary: Arc::new(boundary), basis: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] })), ring.thinned)
        }
        (_, focus) => (Paint::Radial(Arc::new(nearest)), focus != Some([0.0; 2])),
    };
    Some(Brush::Path { paint, transform, left_out })
}

/// The boundary of a path gradient at `at`, a path (flag 0x1) or a list of points, and where the data after it begins. A point of a list may be no
/// number.
fn boundary(b: Bytes, flags: u32, at: usize, budget: &mut Budget) -> Option<(Vec<Op>, usize)> {
    let count = b.count(at)?;
    let at = at.checked_add(4)?;
    if flags & 0x1 != 0 {
        return Some((parse_path(b.sub(at, count)?, budget)?, at.checked_add(count)?));
    }
    let size = count.checked_mul(8)?;
    let raw = b.slice(at, size)?;
    // A list of more points than are left to keep is not made, and that is a cap reached.
    if !budget.has_points(count as u64) {
        return None;
    }
    let ops = raw.as_chunks::<8>().0.iter().map(|c| Op::L([f64::from(f32_at(c, 0)), f64::from(f32_at(c, 4))])).collect();
    Some((ops, at.checked_add(size)?))
}

/// The transform of a brush (flag 0x2) at `at`, none for one that cannot be turned round, and where the data after it begins.
fn transform(b: Bytes, flags: u32, at: usize) -> Option<(Xf, usize)> {
    if flags & 0x2 == 0 {
        return Some((Xf::IDENTITY, at));
    }
    let t = Xf::from_array(b.xform(at)?);
    Some((if t.is_usable() { t } else { Xf::IDENTITY }, at + 24))
}

/// The gradient as an ellipse in the box of the boundary's points, its colours from the centre out.
fn ellipse_in_the_box(ops: &[Op], stored: P, stops: Stops) -> RadialPaint {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut grow = |p: P| {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    };
    for op in ops {
        match *op {
            Op::M(p) | Op::L(p) => grow(p),
            Op::C(a, c, e) => [a, c, e].into_iter().for_each(&mut grow),
            Op::Z => {}
        }
    }
    let radii = [((hi[0] - lo[0]) / 2.0).max(1e-3), ((hi[1] - lo[1]) / 2.0).max(1e-3)];
    let radii = if radii.iter().all(|r| r.is_finite()) { radii } else { [1.0, 1.0] };
    let middle = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let center = if middle.iter().all(|v| v.is_finite()) { middle } else { stored };
    RadialPaint { center, basis: [radii[0], 0.0, 0.0, radii[1]], stops }
}

/// The two focus scales at `at`, or `None` when they are not there or not from 0 to 1.
fn focus_scales(b: Bytes, at: usize) -> Option<[f64; 2]> {
    let scales = [b.f64_f32(at.checked_add(4)?)?, b.f64_f32(at.checked_add(8)?)?];
    (b.u32(at)? == 2 && scales.iter().all(|s| (0.0..=1.0).contains(s))).then(|| scales.map(|s| s.min(MOST_FOCUS)))
}

/// The colours of a gradient from `start` to `end`, with what the brush says of them at `at`: preset colours, blend factors or nothing.
fn run(start: [u8; 4], end: [u8; 4], b: Bytes, flags: u32, at: usize) -> Option<Run> {
    if flags & 0xC == 0 {
        return Some(Run { stops: Arc::from([(0.0, start), (1.0, end)]), factors: Some(vec![(0.0, 0.0), (1.0, 1.0)]), end: at });
    }
    // A count, the places, then a colour for each (preset colours, flag 0x4), or a factor for each between the two colours (flag 0x8).
    let n = b.count(at)?;
    let data = at.checked_add(4)?;
    let end_of_data = data.checked_add(n.checked_mul(8)?)?;
    if n == 0 || n > 4096 || end_of_data > b.len() {
        return None;
    }
    let (places, second) = (places(b.slice(data, n * 4)?), data + n * 4);
    if flags & 0x4 != 0 {
        let colors: Vec<[u8; 4]> = (0..n).map(|i| b.u32(second + i * 4).map(argb)).collect::<Option<_>>()?;
        return Some(Run { stops: places.into_iter().zip(colors).collect(), factors: None, end: end_of_data });
    }
    let factors: Vec<f64> = (0..n).map(|i| b.f64_f32(second + i * 4)).collect::<Option<_>>()?;
    let factors: Vec<(f64, f64)> = places.into_iter().zip(factors).map(|(p, f)| (p, f.clamp(0.0, 1.0))).collect();
    Some(Run { stops: factors.iter().map(|&(p, f)| (p, lerp(start, end, f))).collect(), factors: Some(factors), end: end_of_data })
}

/// The places of a gradient's colours as every painter takes them: each held to 0 to 1, one below the place before it raised to it, and one that
/// is no number the same as the place before it.
fn places(raw: &[u8]) -> Vec<f64> {
    let mut last = 0.0f64;
    let place = |c: &[u8; 4]| {
        // The greater of a place and one that is no number is the place.
        last = last.max(f64::from(f32::from_le_bytes(*c))).min(1.0);
        last
    };
    raw.as_chunks::<4>().0.iter().map(place).collect()
}

fn lerp(a: [u8; 4], b: [u8; 4], t: f64) -> [u8; 4] {
    let mut c = [0u8; 4];
    for (i, v) in c.iter_mut().enumerate() {
        let (x, y) = (f64::from(a.get(i).copied().unwrap_or(0)), f64::from(b.get(i).copied().unwrap_or(0)));
        *v = (x + (y - x) * t.clamp(0.0, 1.0)).round().clamp(0.0, 255.0) as u8;
    }
    c
}
