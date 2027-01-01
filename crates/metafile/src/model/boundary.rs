//! The boundary of a path-gradient brush, and the colour it gives each point of its plane.

use std::sync::Arc;

use super::RadialPaint;
use crate::geom::P;

/// How far past the boundary, as a share of the way to it, a point still counts as on it: rounding, no more.
const ON_IT: f64 = 1.0 + 1.0e-9;
/// How far past the ends of an edge, as a share of its length, a point still counts as on it.
const PAST_AN_END: f64 = 1.0e-9;

/// The boundary of a path gradient, in the space of its brush: a ring of points, each with a colour, and how the colours run from it to the
/// centre.
#[derive(Clone, Debug, PartialEq)]
pub struct Boundary {
    /// The points in order, all finite; the last is joined to the first. A curve is points along it.
    pub points: Vec<P>,
    /// The colour of each point: as many as there are points.
    pub colors: Vec<[u8; 4]>,
    /// The ellipse in the boundary's box, for what can draw no more: its centre is the gradient's centre, and its colours run from the centre to
    /// the colour of the first point.
    pub nearest: RadialPaint,
    pub center_color: [u8; 4],
    /// The size of the copy of the boundary, about the centre, that the centre's colour fills: a share across and a share down, each from 0 to
    /// less than 1.
    pub focus: [f64; 2],
    /// The share of the boundary's colour at places from the centre (0) to the boundary (1), rising. `None` is a gradient of preset colours:
    /// those of `nearest` hold, whatever the points' colours are.
    pub blend: Option<Arc<[(f64, f64)]>>,
}

/// Where a point lies against an edge of the boundary.
#[derive(Clone, Copy, Debug)]
struct Place {
    /// The numbers of the edge's two points.
    from: usize,
    to: usize,
    /// How far along the edge its way out meets it, from 0 to 1.
    along: f64,
    /// How far out it is: 0 at the centre's copy of the edge, 1 at the edge, more past it.
    out: f64,
}

impl Boundary {
    /// The colour at a point of the brush's space. The way from the centre to the point goes on to the boundary: the nearest edge at the point or
    /// past it gives its colour there, and how far out the point is gives the mixture with the centre's. Past the boundary its colour holds.
    #[must_use]
    pub fn colour_at(&self, at: P) -> [u8; 4] {
        let d = [at[0] - self.nearest.center[0], at[1] - self.nearest.center[1]];
        match self.place_of(d) {
            Some(place) => self.colour_of(place),
            // No way out from the centre passes here: the centre and its copy drawn to a line, or a point outside a ring that the centre is not in.
            None if d == [0.0, 0.0] || self.holds_the_centre() => self.colour_of(Place { from: 0, to: 0, along: 0.0, out: 0.0 }),
            None => self.colour_of(Place { from: 0, to: 0, along: 0.0, out: 1.0 }),
        }
    }

    /// About how many bytes it holds.
    pub(super) fn bytes(&self) -> u64 {
        let stops = self.nearest.stops.len() as u64 + self.blend.as_ref().map_or(0, |b| b.len() as u64);
        (self.points.len() as u64).saturating_mul(20).saturating_add(stops.saturating_mul(16)).saturating_add(256)
    }

    /// The edges, each as its two points' numbers and their places from the centre.
    fn edges(&self) -> impl Iterator<Item = (usize, usize, P, P)> + '_ {
        let c = self.nearest.center;
        let from_centre = move |p: &P| [p[0] - c[0], p[1] - c[1]];
        let mut before = self.points.last().map(|p| (self.points.len() - 1, from_centre(p)));
        self.points.iter().enumerate().filter_map(move |(to, p)| {
            let b = from_centre(p);
            before.replace((to, b)).map(|(from, a)| (from, to, a, b))
        })
    }

    fn place_of(&self, d: P) -> Option<Place> {
        let mut found: Option<Place> = None;
        for (from, to, a, b) in self.edges() {
            for (out, along) in crossings(a, b, d, self.focus).into_iter().flatten() {
                if found.is_none_or(|known| is_nearer(out, known.out)) {
                    found = Some(Place { from, to, along, out });
                }
            }
        }
        found
    }

    fn colour_of(&self, place: Place) -> [u8; 4] {
        let out = place.out.clamp(0.0, 1.0);
        let Some(blend) = &self.blend else {
            let (a, b, t) = stops_at(&self.nearest.stops, out).unwrap_or((self.center_color, self.center_color, 0.0));
            return rounded(mixed(wide(a), wide(b), t));
        };
        let color = |i: usize| wide(self.colors.get(i).copied().unwrap_or(self.center_color));
        let edge = mixed(color(place.from), color(place.to), place.along);
        let (a, b, t) = stops_at(blend, out).unwrap_or((0.0, 0.0, 0.0));
        rounded(mixed(wide(self.center_color), edge, a + (b - a) * t))
    }

    /// Whether the centre lies inside the ring, by the odd crossings of a ray to the right.
    fn holds_the_centre(&self) -> bool {
        let crossed = self.edges().filter(|(_, _, a, b)| (a[1] <= 0.0) != (b[1] <= 0.0) && a[0] - a[1] * (b[0] - a[0]) / (b[1] - a[1]) > 0.0);
        crossed.count() % 2 == 1
    }
}

/// Whether an edge that a point is `out` of the way to is the one it is seen against, rather than one it is `known` of the way to: the nearest
/// at the point or past it, else the last before it.
fn is_nearer(out: f64, known: f64) -> bool {
    match (out <= ON_IT, known <= ON_IT) {
        (true, true) => out > known,
        (false, false) => out < known,
        (within, _) => within,
    }
}

/// How far out the point `d` is on its ways to the edge from `a` to `b`, and where along the edge each way ends: at most two. All three are from the
/// centre, and `focus` is the size of the copy of the edge that the ways begin at.
///
/// `v` of the way out, the edge is the boundary's made `f + (1 - f) v` times as large, `f` being the focus of each way across and down. When the
/// two are the same, the ways are straight lines from the centre, and `d` is a mixture of `a` and `b`.
fn crossings(a: P, b: P, d: P, focus: P) -> [Option<(f64, f64)>; 2] {
    let turn = cross(a, b);
    if turn == 0.0 || !turn.is_finite() {
        // The edge is in line with the centre: no way out ends on it.
        return [None; 2];
    }
    if focus[0] != focus[1] {
        return stretched_crossings(a, b, d, focus);
    }
    let way = turn.signum();
    let (of_a, of_b) = (cross(d, b) * way, cross(a, d) * way);
    if !(of_a >= 0.0 && of_b >= 0.0 && of_a + of_b > 0.0) {
        return [None; 2];
    }
    let size = (of_a + of_b) / turn.abs();
    [Some(((size - focus[0]) / (1.0 - focus[0]), of_b / (of_a + of_b))), None]
}

/// [`crossings`] for a focus that is not the same across and down: `d` divided by the edge's size at `v` lies on the edge, which is an equation of
/// the second degree in `v`.
fn stretched_crossings(a: P, b: P, d: P, f: P) -> [Option<(f64, f64)>; 2] {
    let (e, turn) = ([b[0] - a[0], b[1] - a[1]], cross(a, b));
    let g = [1.0 - f[0], 1.0 - f[1]];
    let (across, down) = (d[0] * e[1], d[1] * e[0]);
    let square = -turn * g[0] * g[1];
    let line = across * g[1] - down * g[0] - turn * (f[0] * g[1] + f[1] * g[0]);
    let flat = across * f[1] - down * f[0] - turn * f[0] * f[1];
    let under = line * line - 4.0 * square * flat;
    if !(under >= 0.0 && square != 0.0) {
        return [None; 2];
    }
    // The root of the larger size first, and the other from their product, so that neither is a difference of near numbers.
    let half = -(line + under.sqrt().copysign(line)) / 2.0;
    [half / square, flat / half].map(|v| {
        let size = [f[0] + g[0] * v, f[1] + g[1] * v];
        if !(size[0] > 0.0 && size[1] > 0.0) {
            return None;
        }
        let k = usize::from((e[1] * size[1]).abs() > (e[0] * size[0]).abs());
        let along = (d.get(k)? / size.get(k)? - a.get(k)?) / e.get(k)?;
        (-PAST_AN_END..=1.0 + PAST_AN_END).contains(&along).then_some((v, along.clamp(0.0, 1.0)))
    })
}

fn cross(a: P, b: P) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The two stops round the place `at` and how far it is from the first to the second. The first and the last hold beyond the ends.
fn stops_at<T: Copy>(stops: &[(f64, T)], at: f64) -> Option<(T, T, f64)> {
    let next = stops.partition_point(|s| s.0 <= at);
    let a = stops.get(next.saturating_sub(1))?;
    let b = stops.get(next).unwrap_or(a);
    let t = if b.0 > a.0 { ((at - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
    Some((a.1, b.1, t))
}

fn wide(c: [u8; 4]) -> [f64; 4] {
    c.map(f64::from)
}

fn mixed(a: [f64; 4], b: [f64; 4], t: f64) -> [f64; 4] {
    let mut out = a;
    for (v, to) in out.iter_mut().zip(b) {
        *v += (to - *v) * t;
    }
    out
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a channel is held to 0 to 255 first")]
fn rounded(c: [f64; 4]) -> [u8; 4] {
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
