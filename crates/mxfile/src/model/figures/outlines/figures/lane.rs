//! The outline of a `swimlane`: the header, a box `startSize` px tall at the top (wide at the left with `horizontal=0`); the whole box with no fill, outlining the
//! body; and, when the body takes the fill and the header leaves room, the body's fill past the header with no line. `rounded=1` makes the four corners of the box arcs of a circle,
//! whose radius goes by the header.

use super::super::{Path, Seg, Spot};
use super::round_box::arc_middle;
use crate::model::figures::lengths::Len;
use crate::read::geom::PX_PER_IN;
use crate::style::{Key, Style};

/// What a lane's `arcSize` is when the style gives none, and when it gives none beside `absoluteArcSize=1`.
const ARC: (f64, f64) = (15.0, 20.0);

/// How much of the header one unit of `arcSize` rounds: the radius is 0.03 times `arcSize` times `startSize`.
const SHARE: f64 = 0.03;

/// A lane in its own two directions: `u` runs along the header and `v` across it from its outer side.
struct Frame {
    /// The side along the header.
    along: Len,
    /// The side across it.
    across: Len,
    horizontal: bool,
}

impl Frame {
    fn of(style: &Style, (w, h): &(Len, Len)) -> Frame {
        let horizontal = style.flag(Key::Horizontal);
        let (along, across) = if horizontal { (w, h) } else { (h, w) };
        Frame { along: along.clone(), across: across.clone(), horizontal }
    }

    fn at(&self, u: &Len, v: &Len) -> Spot {
        if self.horizontal { Spot::new(u, v) } else { Spot::new(v, u) }
    }

    fn move_to(&self, u: &Len, v: &Len) -> Seg {
        Seg::MoveAt(self.at(u, v))
    }

    fn line_to(&self, u: &Len, v: &Len) -> Seg {
        Seg::LineAt(self.at(u, v))
    }

    /// An arc from the pen to `to` through `via`.
    fn arc(&self, via: (&Len, &Len), to: (&Len, &Len)) -> Seg {
        Seg::CornerAt { via: self.at(via.0, via.1), to: self.at(to.0, to.1) }
    }

    /// A closed box from `top` to `bottom` across the header, walked from its top left corner to the right first, as a box's outline is.
    fn box_of(&self, top: &Len, bottom: &Len) -> Vec<Seg> {
        let (zero, b) = (&Len::ZERO, &self.along);
        let (second, fourth) = if self.horizontal { ((b, top), (zero, bottom)) } else { ((zero, bottom), (b, top)) };
        vec![
            self.move_to(zero, top),
            self.line_to(second.0, second.1),
            self.line_to(b, bottom),
            self.line_to(fourth.0, fourth.1),
            self.line_to(zero, top),
        ]
    }
}

/// The radius of a lane's corners (and of a table with a title), a length: `None` for a lane whose style rounds none. It is at most the header, at most what the header leaves of the box
/// and at most half the box along the header. With `swimlaneCorners=1` a lane's corner may pass its header: it is at least what a share of the box asks, and at most half either side.
pub(in crate::model::figures::outlines) fn radius(style: &Style, sides: &(Len, Len)) -> Option<Len> {
    let n = style.header_size().max(0.0);
    let absolute = style.flag(Key::AbsoluteArcSize);
    let arc = style.num(Key::ArcSize).unwrap_or(if absolute { ARC.1 } else { ARC.0 }).max(0.0);
    let corners = style.flag(Key::SwimlaneCorners);
    if !style.flag(Key::Rounded) || arc == 0.0 || (n == 0.0 && !corners) {
        return None;
    }
    let frame = Frame::of(style, sides);
    let past = frame.across.minus(&Len::px(n)).max(&Len::ZERO);
    if !corners {
        let corner = if absolute { arc / 2.0 } else { SHARE * arc * n };
        return Some(Len::px(corner.min(n)).min(&past).min(&frame.along.times(0.5)));
    }
    let least = Len::px(20.0).min(&sides.0.times(1.0 / 3.0)).min(&sides.1.times(1.0 / 3.0));
    let base = Len::px(n).max(&least);
    let corner = if absolute { Len::px(arc / 2.0) } else { base.times(SHARE * arc) };
    Some(corner.min(&past).min(&frame.along.times(0.5)).min(&frame.across.times(0.5)))
}

/// The share of a corner that its depth leaves: 1 at the outer side and 0 at the corner's centre.
fn share_at(r: f64, v: f64) -> f64 {
    if r <= 0.0 {
        return 1.0;
    }
    let s = (v / r).clamp(0.0, 2.0);
    1.0 - (s * (2.0 - s)).max(0.0).sqrt()
}

/// The rows of the header, of the whole box and of the body of a lane in a box of the sides `sides`, in that order.
fn rows(style: &Style, sides: &(Len, Len), (w, h): (f64, f64)) -> [Vec<Seg>; 3] {
    let lane = Frame::of(style, sides);
    let n = &Len::px(style.header_size().max(0.0)).min(&lane.across);
    let (zero, b, l) = (&Len::ZERO, &lane.along, &lane.across);
    match radius(style, sides) {
        None => {
            if style.header_size().max(0.0) == 0.0 {
                [Vec::new(), lane.box_of(zero, l), lane.box_of(n, l)]
            } else {
                [lane.box_of(zero, n), lane.box_of(zero, l), lane.box_of(n, l)]
            }
        }
        Some(r) => {
            let q = &arc_middle(&r);
            let (right, low, high) = (&b.minus(&r), &l.minus(&r), &r);
            let (far, deep) = (&b.minus(q), &l.minus(q));
            let outline = vec![
                lane.move_to(zero, high),
                lane.arc((q, q), (&r, zero)),
                lane.line_to(right, zero),
                lane.arc((far, q), (b, high)),
                lane.line_to(b, low),
                lane.arc((far, deep), (right, l)),
                lane.line_to(&r, l),
                lane.arc((q, deep), (zero, low)),
                lane.line_to(zero, high),
            ];
            let (wi, hi) = (w / PX_PER_IN, h / PX_PER_IN);
            let (nv, rv) = (n.value(wi, hi), r.value(wi, hi));
            if rv > nv + 1.0e-9 {
                let p = n.max(&r);
                let (k1, k2, k3) = (share_at(rv, nv), share_at(rv, nv / 2.0), share_at(rv, (nv + rv) / 2.0));
                let half = n.times(0.5);
                let (k1r, k2r, k3r) = (r.times(k1), r.times(k2), r.times(k3));
                let middle = n.plus(&p).times(0.5);
                let header = if style.header_size().max(0.0) == 0.0 {
                    vec![lane.move_to(&r, zero), lane.line_to(&b.minus(&r), zero)]
                } else {
                    vec![
                        lane.move_to(&k1r, n),
                        lane.arc((&k2r, &half), (&r, zero)),
                        lane.line_to(&b.minus(&r), zero),
                        lane.arc((&b.minus(&k2r), &half), (&b.minus(&k1r), n)),
                        lane.line_to(&k1r, n),
                    ]
                };
                let fill = vec![
                    lane.move_to(&k1r, n),
                    lane.line_to(&b.minus(&k1r), n),
                    lane.arc((&b.minus(&k3r), &middle), (b, &p)),
                    lane.line_to(b, low),
                    lane.arc((far, deep), (right, l)),
                    lane.line_to(&r, l),
                    lane.arc((q, deep), (zero, low)),
                    lane.line_to(zero, &p),
                    lane.arc((&k3r, &middle), (&k1r, n)),
                ];
                return [header, outline, fill];
            }
            let header = vec![
                lane.move_to(zero, n),
                lane.line_to(zero, high),
                lane.arc((q, q), (&r, zero)),
                lane.line_to(right, zero),
                lane.arc((far, q), (b, high)),
                lane.line_to(b, n),
                lane.line_to(zero, n),
            ];
            let fill = vec![
                lane.move_to(zero, n),
                lane.line_to(b, n),
                lane.line_to(b, low),
                lane.arc((far, deep), (right, l)),
                lane.line_to(&r, l),
                lane.arc((q, deep), (zero, low)),
                lane.line_to(zero, n),
            ];
            [header, outline, fill]
        }
    }
}

/// The sections of a lane in a box of the sides `sides`, which is `frame` px: the header, the whole box and, when `body` takes the fill and the header leaves room, the body's.
pub(in crate::model::figures::outlines) fn swimlane(style: &Style, sides: &(Len, Len), (w, h): (f64, f64), body: bool) -> Vec<Path> {
    let [header, outline, fill] = rows(style, sides, (w, h));
    let room = style.header_size().max(0.0) < if style.flag(Key::Horizontal) { h } else { w };
    let mut paths = Vec::new();
    if !header.is_empty() {
        paths.push(Path::new(true, style.flag(Key::SwimlaneLine), header));
    }
    paths.push(Path::new(false, true, outline));
    if body && room {
        paths.push(Path::new(true, false, fill));
    }
    paths
}

/// The sections of a table whose fill reaches the title alone (`title`) or the body alone: that part, filled with no line, and the box with no fill.
pub(in crate::model::figures::outlines) fn table_part(style: &Style, sides: &(Len, Len), (w, h): (f64, f64), title: bool) -> Vec<Path> {
    let [header, outline, fill] = rows(style, sides, (w, h));
    vec![Path::new(true, false, if title { header } else { fill }), Path::new(false, true, outline)]
}
