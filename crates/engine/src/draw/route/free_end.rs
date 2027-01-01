//! The route of a line with a free end, or with two (item 6). A free end stands as a box of no size at its place and has no way out of its
//! own: the line reaches it by one bend, or, with a style that has a flow, by the four points of a line between two shapes.

use super::facing::four_points;
use super::turn::{ON_EDGE, Stand, Turning};
use super::{Axis, Dir, Lengths, P, ZlegEnd, across, dot, run_of, step, sub};
use crate::draw::route_clear::{Quad, extent, holds};
use crate::draw::slant_glue::is_upright_first;
use crate::draw::style::RouteStyle;

/// The end of a line that has a way out: its place, the way, the box of its shape, and whether it is on the whole of the shape.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held<'a> {
    pub(super) at: P,
    pub(super) way: Dir,
    pub(super) quad: Option<&'a Quad>,
    pub(super) is_whole: bool,
    /// The other end of the line is glued to the centre of this end's own shape.
    pub(super) is_to_centre: bool,
}

/// A route with what is tried in its place where a shape stands in its way.
pub(super) type WithOther = (Vec<P>, Option<Vec<P>>);

/// The route between the held end and the free place `free`, which is the line's end, or its begin where `is_begin_free`. `None` for an end on a shape with no box that has the free place behind
/// it.
pub(super) fn from_held(held: &Held<'_>, free: P, is_begin_free: bool, turning: &Turning, lengths: &Lengths) -> Option<WithOther> {
    let run = run_of(held.way);
    let ahead = dot(sub(free, held.at), held.way.vector());
    let ordered = |mut points: Vec<P>| {
        if is_begin_free {
            points.reverse();
        }
        points
    };
    if ahead <= ON_EDGE {
        return behind(held, free, turning, lengths).map(|points| (ordered(points), None));
    }
    if beside(held.at, free, run) < ON_EDGE || (held.is_whole && !turning.is_curved && matches!(turning.style, RouteStyle::Tree(_))) {
        return Some((ordered(vec![held.at, free]), None));
    }
    // One bend, at the free place: on the line that the held end leaves by, level or upright with the free place.
    let corner = if run == Axis::X { (free.0, held.at.1) } else { (held.at.0, free.1) };
    let bend = Some((ordered(vec![held.at, corner, free]), None));
    let stand = Stand::of(held.quad.unwrap_or(&[held.at; 4]), &[free; 4], run);
    let is_from_point = !is_begin_free && !held.is_whole;
    let near = match turning.flow() {
        Some(flow) if turning.is_close(ahead) && (!held.is_whole || flow == run) => return bend,
        Some(flow) if !held.is_whole && turning.bends_beside(run, flow, stand, is_begin_free) => return bend,
        Some(flow) => turning.near_free(run, flow, stand, is_from_point),
        // The row that these two styles have between two whole shapes, one beside the other or over it.
        None if held.is_whole && matches!(turning.style, RouteStyle::SimpleLevelFirst | RouteStyle::SimpleUprightFirst) && stand.room < -ON_EDGE => {
            turning.near(run, stand, true)
        }
        None if matches!(turning.style, RouteStyle::Tree(_)) => None,
        None => return bend,
    };
    // A flowchart's line from a point never keeps its turn before the free place: it turns near the point.
    let stand = (!(is_from_point && turning.is_flowchart())).then_some(stand);
    let (b, u, e) = if is_begin_free { (free, held.way.opposite(), held.at) } else { (held.at, held.way, free) };
    Some(with_other(b, u, e, near, stand, turning, lengths))
}

/// The route between two free places.
pub(super) fn between_free(b: P, e: P, turning: &Turning, lengths: &Lengths) -> WithOther {
    let d = sub(e, b);
    if d.0.abs() < ON_EDGE || d.1.abs() < ON_EDGE {
        return (vec![b, e], None);
    }
    // The bend whose first leg runs along `first`.
    let bend = |first: Axis| vec![b, if first == Axis::X { (e.0, b.1) } else { (b.0, e.1) }, e];
    let (level, upright) = (across(turning.upright), turning.upright);
    let size = |axis: Axis| if axis == Axis::X { d.0.abs() } else { d.1.abs() };
    let way = |run: Axis| Dir::from_vector(if run == Axis::X { d.0 } else { 0.0 }, if run == Axis::X { 0.0 } else { d.1 }).unwrap_or(Dir::Right);
    let first = match turning.style {
        RouteStyle::SimpleLevelFirst => level,
        RouteStyle::SimpleUprightFirst => upright,
        // A tree's line runs along the longer way, half way across.
        RouteStyle::Tree(_) => {
            let run = if size(Axis::X) >= size(Axis::Y) { Axis::X } else { Axis::Y };
            return with_other(b, way(run), e, None, None, turning, lengths);
        }
        _ => match turning.flow() {
            Some(flow) if turning.is_close(size(flow)) => return (bend(flow), None),
            Some(flow) => {
                let stand = Stand::of(&[b; 4], &[e; 4], flow);
                return with_other(b, way(flow), e, turning.near_free(flow, flow, stand, false), Some(stand), turning, lengths);
            }
            None if is_upright_first(size(level), size(upright), turning.per_inch) => upright,
            None => level,
        },
    };
    (bend(first), Some(bend(across(first))))
}

/// [`four_points`], and, for a style that has a flow, the same with the leg near the end where it does not stand there already.
fn with_other(b: P, u: Dir, e: P, near: Option<ZlegEnd>, stand: Option<Stand>, turning: &Turning, lengths: &Lengths) -> WithOther {
    let has_other = turning.flow().is_some() && near != Some(ZlegEnd::End);
    let other = has_other.then(|| four_points(b, u, e, Some(ZlegEnd::End), stand, turning, lengths));
    (four_points(b, u, e, near, stand, turning, lengths), other)
}

/// The route from the held end to a free place behind it: out by a standoff, and round the shape of the held end a standoff off its sides, by the shorter way. The free place is reached level,
/// or upright where its height lies between the bottom and the top of the shape, and a flowchart's line that leaves level reaches a place over or under the shape upright too. The glued centre of the
/// shape is reached from below ([`into_centre`]), and any other place in it by the side that the line left ([`into_shape`]).
fn behind(held: &Held<'_>, free: P, turning: &Turning, lengths: &Lengths) -> Option<Vec<P>> {
    let quad = held.quad?;
    let (left, bottom, right, top) = extent(quad);
    // The route is worked out as if the frame stood upright on the page.
    let lies = turning.upright == Axis::X;
    let turned = |p: P| if lies { (p.1, p.0) } else { p };
    let ((x0, x1), (y0, y1)) = if lies { ((bottom, top), (left, right)) } else { ((left, right), (bottom, top)) };
    let off = turned(lengths.jog);
    let (from, to, out) = (turned(held.at), turned(free), turned(step(held.at, held.way, lengths.standoff(held.way))));
    let is_beside = to.1 > y0 && to.1 < y1;
    let leaves_level = turning.upright != run_of(held.way);
    let past = |by: P| ((x0 - by.0, x1 + by.0), (y0 - by.1, y1 + by.1));
    let points = if is_beside && to.0 > x0 && to.0 < x1 && holds(quad, free) {
        let way = turned(held.way.vector());
        if held.is_to_centre {
            into_centre(from, way, to, out, past(off))
        } else {
            let out = turned(step(held.at, held.way, lengths.node_of(held.way)));
            into_shape(from, way, to, out, past(turned(lengths.node)))
        }
    } else if leaves_level && is_beside {
        let line = shorter((from.1, to.1), (y0 - off.1, y1 + off.1));
        vec![from, out, (out.0, line), (to.0, line), to]
    } else if leaves_level {
        // Over or under the shape, with room for a last leg of a standoff between the two.
        let line = if to.1 <= y0 { to.1 + off.1 } else { to.1 - off.1 };
        let has_room = line <= y0 - lengths.clearance + ON_EDGE || line >= y1 + lengths.clearance - ON_EDGE;
        if turning.is_flowchart() && to.0 >= x0 && to.0 <= x1 && has_room {
            vec![from, out, (out.0, line), (to.0, line), to]
        } else {
            vec![from, out, (out.0, to.1), to]
        }
    } else if is_beside && (to.0 - from.0).abs() >= ON_EDGE {
        vec![from, out, (to.0, out.1), to]
    } else {
        let line = shorter((from.0, to.0), (x0 - off.0, x1 + off.0));
        vec![from, out, (line, out.1), (line, to.1), to]
    };
    Some(super::tidy(points.into_iter().map(turned).collect()))
}

/// The way to the centre `to` of a shape from its point `from`, which the line leaves by the way `way` to `out`, all as if the frame stood upright on the page: a standoff outside the shape all the way
/// round, on the lines `xs` beside it and `ys` under and over it, and in from below. From a point at the bottom straight under the centre it is one leg: out and in again would run over itself.
fn into_centre(from: P, way: P, to: P, out: P, (xs, ys): (P, P)) -> Vec<P> {
    let under = ys.0.min(out.1);
    let beside = |side: f64| vec![(side, from.1), (side, under), (to.0, under)];
    let between = if way.0 > 0.0 {
        beside(xs.1.max(out.0))
    } else if way.0 < 0.0 {
        beside(xs.0.min(out.0))
    } else if way.1 > 0.0 {
        let (side, over) = (shorter((from.0, to.0), xs), ys.1.max(out.1));
        vec![(from.0, over), (side, over), (side, under), (to.0, under)]
    } else if (to.0 - from.0).abs() < ON_EDGE {
        Vec::new()
    } else {
        vec![(from.0, under), (to.0, under)]
    };
    [vec![from], between, vec![to]].concat()
}

/// The way to the place `to` in a shape from its point `from`, which the line leaves by the way `way` to `out`, as if the frame stood upright on the page: out past the side of the point to the line of
/// `xs` or `ys` beside it, along the side, and straight in again. It is one leg where the two are in line: out and in again would run over itself.
fn into_shape(from: P, way: P, to: P, out: P, (xs, ys): (P, P)) -> Vec<P> {
    let is_level = way.0 != 0.0;
    let beside = if is_level { to.1 - from.1 } else { to.0 - from.0 };
    if beside.abs() < ON_EDGE {
        vec![from, to]
    } else if is_level {
        let x = if way.0 > 0.0 { xs.1.max(out.0) } else { xs.0.min(out.0) };
        vec![from, (x, from.1), (x, to.1), to]
    } else {
        let y = if way.1 > 0.0 { ys.1.max(out.1) } else { ys.0.min(out.1) };
        vec![from, (from.0, y), (to.0, y), to]
    }
}

/// Which of the two lines `low` and `high` past a shape is passed on the shorter way from `a` to `b`: the greater one of two as short.
fn shorter((a, b): (f64, f64), (low, high): (f64, f64)) -> f64 {
    let way = |line: f64| (line - a).abs() + (b - line).abs();
    if way(high) <= way(low) + ON_EDGE { high } else { low }
}

/// How far `b` lies beside a line from `a` along `run`.
fn beside(a: P, b: P, run: Axis) -> f64 {
    let d = sub(b, a);
    if run == Axis::X { d.1.abs() } else { d.0.abs() }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/route/free_end/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/route/free_end/kani_proofs.rs"]
mod kani_proofs;
