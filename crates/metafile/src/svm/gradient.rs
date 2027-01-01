//! A gradient block and the paint it makes of a box.

use std::sync::Arc;

use crate::geom::{self, P};
use crate::model::{Boundary, BoundaryPaint, Fill, LinearPaint, Paint, RadialPaint};

use super::color::old_color;
use super::cursor::Cursor;
use super::player::Player;
use super::polygon;

/// The styles.
const LINEAR: u16 = 0;
const AXIAL: u16 = 1;
const RADIAL: u16 = 2;
const ELLIPTICAL: u16 = 3;
const SQUARE: u16 = 4;
const RECTANGULAR: u16 = 5;
/// The half axes of the ellipse that holds a box, as shares of its sides.
const AROUND: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The points of an ellipse that a boundary stands for.
const RING: u32 = 64;
/// The most stripes a gradient is cut into.
const MOST_STEPS: u16 = 256;
/// The most of the way to the boundary that the centre's colour fills.
const MOST_FOCUS: f64 = 0.999;

/// What a gradient block says.
pub(super) struct Gradient {
    style: u16,
    start: [u8; 3],
    end: [u8; 3],
    /// Counter-clockwise on the screen, in radians.
    angle: f64,
    border: f64,
    /// The middle of the other four styles, as shares of the box's sides from its middle.
    center: [f64; 2],
    steps: u16,
}

impl Gradient {
    /// Reads the block; the colours come out as multiplied by their intensities.
    pub fn read(c: &mut Cursor) -> Option<Gradient> {
        let (_, mut body) = c.block()?;
        let style = body.u16()?;
        let (start, end) = (old_color(&mut body)?, old_color(&mut body)?);
        let angle = body.u16()?;
        let angle = if angle > 3600 { f64::from(i16::from_le_bytes(angle.to_le_bytes())) } else { f64::from(angle) };
        let border = f64::from(body.u16()?.min(100)) / 100.0;
        let center = [f64::from(body.u16()?) / 100.0 - 0.5, f64::from(body.u16()?) / 100.0 - 0.5];
        let (strong_start, strong_end) = (body.u16()?, body.u16()?);
        let steps = body.u16()?.min(MOST_STEPS);
        if style > RECTANGULAR {
            return None;
        }
        Some(Gradient {
            style,
            start: strengthened(start, strong_start),
            end: strengthened(end, strong_end),
            angle: (angle / 10.0).to_radians(),
            border,
            center,
            steps,
        })
    }

    /// The two colours, opaque.
    pub fn colors(&self) -> [[u8; 4]; 2] {
        [self.start, self.end].map(|[r, g, b]| [r, g, b, 255])
    }

    /// The paint over the box `[left, top, right, bottom]` of frame pixels, from `start` to `end`.
    pub fn paint(&self, [left, top, right, bottom]: [f64; 4], start: [u8; 4], end: [u8; 4]) -> Paint {
        let (w, h) = (right - left, bottom - top);
        let middle = [(left + right) / 2.0, (top + bottom) / 2.0];
        let stops = self.stops(start, end);
        if start == end {
            return Paint::Solid(start);
        }
        // The share of the way that the border leaves.
        let inside = (1.0 - self.border).max(1.0 - MOST_FOCUS);
        let (sin, cos) = self.angle.sin_cos();
        match self.style {
            LINEAR | AXIAL => {
                let length = w * sin.abs() + h * cos.abs();
                let to = |k: f64| [middle[0] + sin * length * k, middle[1] + cos * length * k];
                if self.style == LINEAR {
                    Paint::Linear(Arc::new(LinearPaint { start: to(0.5 - inside), end: to(0.5), stops }))
                } else {
                    let half = inside / 2.0;
                    Paint::Linear(Arc::new(LinearPaint { start: to(-half), end: to(half), stops: mirrored(&stops) }))
                }
            }
            _ => {
                let center = [middle[0] + self.center[0] * w, middle[1] + self.center[1] * h];
                self.centred(center, [w, h], inside, &stops)
            }
        }
    }

    /// The paint of the four styles whose start colour is outside and end colour in the middle. `stops` run from start to end.
    fn centred(&self, center: P, [w, h]: [f64; 2], inside: f64, stops: &Arc<[(f64, [u8; 4])]>) -> Paint {
        // From the middle out: the end colour first.
        let out: Arc<[(f64, [u8; 4])]> = stops.iter().rev().map(|&(t, c)| (1.0 - t, c)).collect();
        let (sin, cos) = self.angle.sin_cos();
        match self.style {
            RADIAL => {
                let radius = w.hypot(h) / 2.0 * inside;
                Paint::Radial(Arc::new(RadialPaint { center, basis: [radius, 0.0, 0.0, radius], stops: out }))
            }
            ELLIPTICAL => {
                let (a, b) = (AROUND * w * inside, AROUND * h * inside);
                if (a - b).abs() < 0.1 * a.max(b) {
                    let basis = [a * cos, -a * sin, b * sin, b * cos];
                    return Paint::Radial(Arc::new(RadialPaint { center, basis, stops: out }));
                }
                let ring = (0..RING).map(|i| {
                    let (s, c) = (f64::from(i) / f64::from(RING) * std::f64::consts::TAU).sin_cos();
                    [a * c, b * s]
                });
                self.boundary(center, ring.collect(), [a, b], out)
            }
            _ => {
                let (w, h) = if self.style == SQUARE { (w.max(h), w.max(h)) } else { (w, h) };
                let half = [(w * cos).abs() + (h * sin).abs(), (w * sin).abs() + (h * cos).abs()].map(|side| side * inside / 2.0);
                let [x, y] = half;
                self.boundary(center, vec![[-x, -y], [x, -y], [x, y], [-x, y]], half, out)
            }
        }
    }

    /// A gradient whose shape is `ring` about `center`, turned by the angle, that shrinks by the same length across and down.
    fn boundary(&self, center: P, ring: Vec<P>, half: [f64; 2], out: Arc<[(f64, [u8; 4])]>) -> Paint {
        let [start, end] = [out.last().map_or([0; 4], |s| s.1), out.first().map_or([0; 4], |s| s.1)];
        let short = half[0].min(half[1]);
        let focus = half.map(|side| if side > 0.0 { (1.0 - short / side).clamp(0.0, MOST_FOCUS) } else { 0.0 });
        let nearest = RadialPaint { center: [0.0, 0.0], basis: [half[0], 0.0, 0.0, half[1]], stops: Arc::clone(&out) };
        // The share of the boundary's colour at each place from the middle out.
        let blend = self
            .stripes()
            .map_or_else(|| vec![(0.0, 0.0), (1.0, 1.0)], |stripes| stripes.iter().rev().map(|&(t, share)| (1.0 - t, 1.0 - share)).collect());
        let boundary = Boundary { colors: vec![start; ring.len()], points: ring, nearest, center_color: end, focus, blend: Some(blend.into()) };
        let (sin, cos) = self.angle.sin_cos();
        let basis = [cos, -sin, sin, cos, center[0], center[1]];
        Paint::Boundary(Arc::new(BoundaryPaint { boundary: Arc::new(boundary), basis }))
    }

    /// With two steps or more, the stripes: at each place of the way from start to end, the share of the end colour.
    fn stripes(&self) -> Option<Vec<(f64, f64)>> {
        let n = self.steps;
        (n >= 2).then(|| {
            (0..n)
                .flat_map(|i| {
                    let share = f64::from(i) / f64::from(n - 1);
                    [(f64::from(i) / f64::from(n), share), (f64::from(i + 1) / f64::from(n), share)]
                })
                .collect()
        })
    }

    /// The colours from start to end.
    fn stops(&self, start: [u8; 4], end: [u8; 4]) -> Arc<[(f64, [u8; 4])]> {
        match self.stripes() {
            Some(stripes) => stripes.into_iter().map(|(t, share)| (t, between(start, end, share))).collect(),
            None => Arc::from([(0.0, start), (1.0, end)]),
        }
    }
}

/// A gradient over a rectangle (125) or a polypolygon (148).
pub(super) fn draw(p: &mut Player, kind: u16, c: &mut Cursor) -> Option<()> {
    let ops = if kind == 125 {
        let [l, t, r, b] = c.rect()?;
        geom::rect(l, t, r, b)
    } else {
        polygon::polygons(c)?.iter().flat_map(|points| geom::poly(points, true)).collect()
    };
    let gradient = Gradient::read(c)?;
    let frame = geom::transformed(&ops, &p.to_frame());
    let Some(bbox) = geom::bounds(&frame) else { return Some(()) };
    let [start, end] = gradient.colors();
    let (Some(start), Some(end)) = (p.ink(start), p.ink(end)) else { return Some(()) };
    let paint = gradient.paint(bbox, start, end);
    p.frame_path(&frame, Some(Fill { paint, even_odd: true }), None);
    Some(())
}

fn strengthened(color: [u8; 3], percent: u16) -> [u8; 3] {
    color.map(|v| u8::try_from((u32::from(v) * u32::from(percent) / 100).min(255)).unwrap_or(v))
}

fn between(start: [u8; 4], end: [u8; 4], share: f64) -> [u8; 4] {
    let mut out = start;
    for (v, to) in out.iter_mut().zip(end) {
        let mixed = f64::from(*v) + (f64::from(to) - f64::from(*v)) * share;
        *v = rounded(mixed);
    }
    out
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a channel is held to 0 to 255 first")]
fn rounded(v: f64) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

/// The stops of a gradient that runs from its start colour in the middle to its end colour both ways.
fn mirrored(stops: &[(f64, [u8; 4])]) -> Arc<[(f64, [u8; 4])]> {
    let back = stops.iter().rev().map(|&(t, c)| ((1.0 - t) / 2.0, c));
    back.chain(stops.iter().map(|&(t, c)| ((1.0 + t) / 2.0, c))).collect()
}
