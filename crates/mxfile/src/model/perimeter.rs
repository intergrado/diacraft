//! The perimeter of a shape: where the line from a shape's centre toward a point crosses its outline, and the frame a shape's own places are
//! carried to the page through.
//!
//! **The outline is the shape's own** (the table): a box for the box-shaped, the stand-ins, the arrows, the curly bracket, the module, the folder, the cube and the frame (draw.io gives them no perimeter of their own), an ellipse for the ellipses (and a 6 px disc for a waypoint), and for the polygons
//! and the cylinders and the document the first path the outline module builds for it, its arcs and curves flattened to sixteen steps each (a cloud, a callout and a lifeline by the perimeter its style names). It is measured in the shape's own box, in px from its
//! top-left corner with y down, as the outline is built, and carried to the page by [`Xf`]: mirrored within the box (a flip of the shape's own, the outline of a group being mirrored when it is
//! built) and then turned about the box's centre, as draw.io draws it (S-R20). A crossing is worked out in the box and carried out, so a turned or mirrored shape needs no special case.
//!
//! The body of a callout and the stem of a lifeline are adapted from draw.io's `mxPerimeter.CalloutPerimeter` and `mxPerimeter.LifelinePerimeter`
//! (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): see `NOTICE` and `docs/provenance.md`.
//!
//! The nearest crossing on the ray wins. A deep notch can put the box centre outside the polygon. If the ray misses, use the nearest crossing behind the centre on the same line.

use super::groups::turn;
use super::outlines::{Ctx, Family, Seg, Spot, label_inset, paths};
use crate::geom::{PX_PER_IN, Pt, clamp_px};
use crate::style::{Key, Style};

/// The steps an arc of an outline is flattened to.
const ARC_STEPS: u32 = 16;

/// The radius of a `waypoint`'s disc, in px.
const WAYPOINT_RADIUS: f64 = 3.0;

/// How a point of a shape's own box is carried to the page, and back: the box's centre on the page, its size, the turn (degrees clockwise on the page) and the shape's own mirrors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Xf {
    pub(super) centre: Pt,
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) rotation: f64,
    pub(super) flip: (bool, bool),
}

impl Xf {
    /// A point of the box (px from its top-left corner, y down) on the page: mirrored within the box, then turned about its centre.
    pub(super) fn to_page(self, local: Pt) -> Pt {
        let (mut x, mut y) = (local.x - self.w * 0.5, local.y - self.h * 0.5);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        let r = turn(Pt { x, y }, self.rotation);
        Pt { x: clamp_px(self.centre.x + r.x), y: clamp_px(self.centre.y + r.y) }
    }

    /// A point of the page as a point of the box: [`Xf::to_page`] undone.
    pub(super) fn to_local(self, page: Pt) -> Pt {
        let r = turn(Pt { x: page.x - self.centre.x, y: page.y - self.centre.y }, -self.rotation);
        let (mut x, mut y) = (r.x, r.y);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        Pt { x: x + self.w * 0.5, y: y + self.h * 0.5 }
    }

    /// A direction of the box (y down) turned to the page: mirrored, then turned. A direction is a vector, so it has no centre to turn about.
    pub(super) fn dir_to_page(&self, dx: f64, dy: f64) -> (f64, f64) {
        let (x, y) = (if self.flip.0 { -dx } else { dx }, if self.flip.1 { -dy } else { dy });
        let r = turn(Pt { x, y }, self.rotation);
        (r.x, r.y)
    }
}

/// An outline in the shape's own box: px from its top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Outline {
    /// The whole box.
    Rect,
    /// A part of the box, a box itself: its top-left corner and its size. An end aims from its middle, not from the box's.
    Part { x: f64, y: f64, w: f64, h: f64 },
    /// A line from a point to a point, which an end lies on where it is nearest to what it aims at.
    Stem { from: Pt, to: Pt },
    /// An ellipse about the box's centre with these half-axes.
    Ellipse { rx: f64, ry: f64 },
    /// A closed polygon: its corners, the last joined to the first.
    Poly(Vec<Pt>),
}

impl Outline {
    /// How many pieces the outline has: the steps a crossing walks, charged by the caller.
    pub(super) fn size(&self) -> usize {
        match self {
            Outline::Rect | Outline::Part { .. } | Outline::Stem { .. } | Outline::Ellipse { .. } => 4,
            Outline::Poly(points) => points.len(),
        }
    }
}

/// The outline of a shape of `family` with `style` in a box of `w` by `h` px; `flip` mirrors it (a group's outline is built mirrored, a shape's mirror is its cell's).
pub(super) fn outline(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    match family {
        Family::Box | Family::Image | Family::Stencil | Family::Stand | Family::Swimlane | Family::Process | Family::PartialRect | Family::Line => {
            Outline::Rect
        }
        // draw.io gives its arrows, its curly bracket, its module, its folder, its cube and its frame no perimeter of their own: a connector stops on the box.
        Family::SingleArrow | Family::DoubleArrow | Family::CurlyBracket | Family::Module | Family::Folder | Family::Cube | Family::UmlFrame => {
            Outline::Rect
        }
        Family::Ellipse | Family::DoubleEllipse => Outline::Ellipse { rx: w * 0.5, ry: h * 0.5 },
        Family::Waypoint => Outline::Ellipse { rx: WAYPOINT_RADIUS, ry: WAYPOINT_RADIUS },
        Family::Rhombus
        | Family::Triangle
        | Family::Hexagon
        | Family::Parallelogram
        | Family::Trapezoid
        | Family::Step
        | Family::Note
        | Family::Card
        | Family::Cylinder
        | Family::Document => first_path(family, style, w, h, flip),
        // A cloud's perimeter is the one its style names, as in draw.io: the outline it paints for `cloudPerimeter`, an ellipse for the `ellipse` older files begin their style
        // with, and the box for any other.
        Family::Cloud => match style.text(Key::Perimeter) {
            Some("cloudPerimeter") => first_path(family, style, w, h, flip),
            Some("ellipsePerimeter") => Outline::Ellipse { rx: w * 0.5, ry: h * 0.5 },
            _ => Outline::Rect,
        },
        // A callout's `calloutPerimeter` is its body, where its label is. draw.io takes the line of the tail for some right-angle ends, which the body has here too.
        Family::Callout if style.text(Key::Perimeter) == Some("calloutPerimeter") => {
            label_inset(family, &built_from(style, w, h), flip).map_or(Outline::Rect, |inset| {
                let [left, top, right, bottom] = inset.values(w / PX_PER_IN, h / PX_PER_IN).map(|side| side * PX_PER_IN);
                Outline::Part { x: left, y: top, w: (w - left - right).max(0.0), h: (h - top - bottom).max(0.0) }
            })
        }
        // A lifeline's `lifelinePerimeter` is its stem, so that a message leaves it level. draw.io moves the end off the line's middle by half the line's weight, which this does not.
        Family::Lifeline if style.text(Key::Perimeter) == Some("lifelinePerimeter") => {
            match paths(family, &built_from(style, w, h), flip).last().map(|path| path.segs.as_slice()) {
                Some([Seg::MoveAt(from), Seg::LineAt(to)]) => Outline::Stem { from: placed(from, w, h), to: placed(to, w, h) },
                _ => Outline::Rect,
            }
        }
        Family::Callout | Family::Lifeline => Outline::Rect,
    }
}

/// What the outline of a shape of `style` in a box of `w` by `h` px is built from.
fn built_from(style: &Style, w: f64, h: f64) -> Ctx<'_> {
    Ctx { style, w, h, direction: style.direction(), body_filled: false }
}

/// Where a point of lengths is in a box of `w` by `h` px, in px.
fn placed(p: &Spot, w: f64, h: f64) -> Pt {
    let (x, y) = p.at(w / PX_PER_IN, h / PX_PER_IN);
    Pt { x: x * PX_PER_IN, y: y * PX_PER_IN }
}

/// The first path the outline module builds for a shape of `family`, as a polygon.
fn first_path(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    let first = paths(family, &built_from(style, w, h), flip).into_iter().next();
    first.map_or(Outline::Rect, |path| polygon(&path.segs, w, h))
}

/// The point of a cubic curve at `t`, from `p0` pulled by `c1` and `c2` to `p3`.
fn cubic_at(p0: (f64, f64), c1: (f64, f64), c2: (f64, f64), p3: (f64, f64), t: f64) -> (f64, f64) {
    let s = 1.0 - t;
    let (a, b, c, d) = (s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t);
    (a * p0.0 + b * c1.0 + c * c2.0 + d * p3.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p3.1)
}

/// The corners of a path of the outline module, in px: its lines as they are, each arc flattened to [`ARC_STEPS`] points of the half ellipse that joins its two ends through `via`,
/// and each cubic curve to [`ARC_STEPS`] of its points. A point of lengths is where it is in the box, and a corner's arc the two lines through its middle.
fn polygon(segs: &[Seg], w: f64, h: f64) -> Outline {
    let mut points: Vec<Pt> = Vec::with_capacity(segs.len().saturating_add(2 * ARC_STEPS as usize));
    let mut pen = (0.0f64, 0.0f64);
    for seg in segs {
        match *seg {
            Seg::Move(x, y) | Seg::Line(x, y) => {
                points.push(Pt { x: x * w, y: y * h });
                pen = (x, y);
            }
            Seg::Arc { to, via, .. } => {
                // A half ellipse: its ends are opposite ends of one axis, and `via` is the end of the other half-axis.
                let c = ((pen.0 + to.0) * 0.5, (pen.1 + to.1) * 0.5);
                let a = (pen.0 - c.0, pen.1 - c.1);
                let b = (via.0 - c.0, via.1 - c.1);
                for i in 1..=ARC_STEPS {
                    let t = std::f64::consts::PI * f64::from(i) / f64::from(ARC_STEPS);
                    let (sin, cos) = t.sin_cos();
                    points.push(Pt { x: (c.0 + a.0 * cos + b.0 * sin) * w, y: (c.1 + a.1 * cos + b.1 * sin) * h });
                }
                pen = to;
            }
            Seg::Cubic { c1, c2, to } => {
                for i in 1..=ARC_STEPS {
                    let p = cubic_at(pen, c1, c2, to, f64::from(i) / f64::from(ARC_STEPS));
                    points.push(Pt { x: p.0 * w, y: p.1 * h });
                }
                pen = to;
            }
            Seg::MoveAt(ref p) | Seg::LineAt(ref p) => points.push(placed(p, w, h)),
            Seg::CornerAt { ref via, ref to } => points.extend([placed(via, w, h), placed(to, w, h)]),
            Seg::Ellipse(_) | Seg::EllipseAt { .. } => {}
        }
    }
    if points.len() < 3 { Outline::Rect } else { Outline::Poly(points) }
}

/// Where the ray from the centre of a box of `w` by `h` px toward `toward` (a point of the box's own frame) leaves `outline`: the box's own frame again. The centre when the box has
/// no size or `toward` is the centre.
pub(super) fn crossing(outline: &Outline, w: f64, h: f64, toward: Pt) -> Pt {
    if let Outline::Part { x, y, w, h } = *outline {
        let local = crossing(&Outline::Rect, w, h, Pt { x: toward.x - x, y: toward.y - y });
        return Pt { x: local.x + x, y: local.y + y };
    }
    if let Outline::Stem { from, to } = *outline {
        return nearest(from, to, toward);
    }
    let c = Pt { x: w * 0.5, y: h * 0.5 };
    let (dx, dy) = (toward.x - c.x, toward.y - c.y);
    if !(dx.is_finite() && dy.is_finite()) || (dx.abs() < 1.0e-12 && dy.abs() < 1.0e-12) {
        return c;
    }
    let t = match outline {
        Outline::Rect | Outline::Part { .. } | Outline::Stem { .. } => rect_t(w, h, dx, dy),
        Outline::Ellipse { rx, ry } => ellipse_t(*rx, *ry, dx, dy),
        Outline::Poly(_) if w == 0.0 || h == 0.0 => rect_t(w, h, dx, dy),
        Outline::Poly(points) => match poly_t(points, c, dx, dy) {
            Some(t) => Some(t),
            // No side crosses the line, even behind the centre. A vertex still belongs to the outline.
            None => return points.first().copied().unwrap_or(c),
        },
    };
    match t {
        Some(t) if t.is_finite() => Pt { x: c.x + dx * t, y: c.y + dy * t },
        _ => c,
    }
}

/// Where an end of a loop is on the page: on the right side of the box of `xf`, or of the part of it `outline` is, by its upper quarter, or by its lower one for `lower`; for a stem, the
/// nearest of its points to that place, or the place itself when both ends would be one point of it (a stem that lies level).
pub(super) fn loop_end(outline: &Outline, xf: Xf, lower: bool) -> Pt {
    let (centre, w, h) = match *outline {
        Outline::Part { x, y, w, h } => (xf.to_page(Pt { x: x + w * 0.5, y: y + h * 0.5 }), w, h),
        _ => (xf.centre, xf.w, xf.h),
    };
    let side = |share: f64| Pt { x: clamp_px(centre.x + w * 0.5), y: clamp_px(centre.y + h * share) };
    let (above, below) = (side(-0.25), side(0.25));
    let at = if lower { below } else { above };
    if !matches!(outline, Outline::Stem { .. }) {
        return at;
    }
    let on_stem = |p: Pt| xf.to_page(crossing(outline, xf.w, xf.h, xf.to_local(p)));
    let (top, bottom) = (on_stem(above), on_stem(below));
    match (top.x - bottom.x).hypot(top.y - bottom.y) < 1.0 {
        true => at,
        false if lower => bottom,
        false => top,
    }
}

/// The point of the line from `a` to `b` that is the nearest to `p`: `a` for a line of no length and for a point that is nowhere.
fn nearest(a: Pt, b: Pt, p: Pt) -> Pt {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let t = ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy);
    if !t.is_finite() {
        return a;
    }
    let t = t.clamp(0.0, 1.0);
    Pt { x: a.x + dx * t, y: a.y + dy * t }
}

/// The share of `(dx, dy)` that reaches the sides of a box of `w` by `h` from its centre.
fn rect_t(w: f64, h: f64, dx: f64, dy: f64) -> Option<f64> {
    let tx = if dx == 0.0 { f64::INFINITY } else { (w * 0.5) / dx.abs() };
    let ty = if dy == 0.0 { f64::INFINITY } else { (h * 0.5) / dy.abs() };
    let t = tx.min(ty);
    t.is_finite().then_some(t)
}

/// The share of `(dx, dy)` that reaches an ellipse of half-axes `rx` and `ry` from its centre.
fn ellipse_t(rx: f64, ry: f64, dx: f64, dy: f64) -> Option<f64> {
    if rx <= 0.0 || ry <= 0.0 {
        return None;
    }
    let k = (dx / rx).powi(2) + (dy / ry).powi(2);
    (k > 0.0).then(|| 1.0 / k.sqrt())
}

/// The first crossing from the box centre along the ray. Keep the closest crossing behind it in the same walk in case the forward ray misses.
fn poly_t(points: &[Pt], c: Pt, dx: f64, dy: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    let mut behind: Option<f64> = None;
    for (i, p) in points.iter().enumerate() {
        let Some(q) = points.get((i + 1) % points.len().max(1)) else { continue };
        let (ex, ey) = (q.x - p.x, q.y - p.y);
        let det = dx * ey - dy * ex;
        if det.abs() < 1.0e-12 {
            continue;
        }
        let (px, py) = (p.x - c.x, p.y - c.y);
        let t = (px * ey - py * ex) / det;
        let s = (px * dy - py * dx) / det;
        if (-1.0e-9..=1.0 + 1.0e-9).contains(&s) {
            if t > 1.0e-12 {
                best = Some(best.map_or(t, |b| b.min(t)));
            } else {
                behind = Some(behind.map_or(t, |b| b.max(t)));
            }
        }
    }
    best.or(behind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    fn near(a: Pt, b: Pt) -> bool {
        (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
    }

    #[test]
    fn a_point_of_the_box_goes_to_the_page_turned_and_comes_back() {
        let xf = Xf { centre: pt(250.0, 225.0), w: 100.0, h: 50.0, rotation: 90.0, flip: (false, false) };
        // The right middle (100, 25), 50 px right of the centre, is 50 px below it once the box is turned a quarter clockwise.
        assert!(near(xf.to_page(pt(100.0, 25.0)), pt(250.0, 275.0)));
        for flip in [(false, false), (true, false), (false, true), (true, true)] {
            let xf = Xf { flip, rotation: 33.0, ..xf };
            let p = pt(17.0, 9.0);
            let back = xf.to_local(xf.to_page(p));
            assert!((back.x - p.x).abs() < 1e-9 && (back.y - p.y).abs() < 1e-9, "{flip:?}: {back:?}");
        }
        let mirrored = Xf { centre: pt(0.0, 0.0), w: 10.0, h: 10.0, rotation: 0.0, flip: (true, false) };
        assert!(near(mirrored.to_page(pt(0.0, 0.0)), pt(5.0, -5.0)));
    }

    #[test]
    fn a_ray_from_the_centre_meets_a_box_an_ellipse_and_a_polygon() {
        let rect = crossing(&Outline::Rect, 100.0, 50.0, pt(150.0, 25.0));
        assert!(near(rect, pt(100.0, 25.0)));
        let diag = crossing(&Outline::Rect, 100.0, 100.0, pt(200.0, 200.0));
        assert!(near(diag, pt(100.0, 100.0)));
        let disc = crossing(&Outline::Ellipse { rx: 50.0, ry: 50.0 }, 100.0, 100.0, pt(100.0, 100.0));
        let half = 50.0 * std::f64::consts::FRAC_1_SQRT_2;
        assert!(near(disc, pt(50.0 + half, 50.0 + half)));
        let rhombus = Outline::Poly(vec![pt(50.0, 0.0), pt(100.0, 50.0), pt(50.0, 100.0), pt(0.0, 50.0)]);
        assert!(near(crossing(&rhombus, 100.0, 100.0, pt(100.0, 100.0)), pt(75.0, 75.0)));
        // Nothing to aim at, or no box: the centre.
        assert!(near(crossing(&Outline::Rect, 100.0, 50.0, pt(50.0, 25.0)), pt(50.0, 25.0)));
        assert!(near(crossing(&Outline::Rect, 0.0, 0.0, pt(5.0, 5.0)), pt(0.0, 0.0)));
        assert!(near(crossing(&Outline::Rect, 100.0, 50.0, pt(f64::NAN, 1.0)), pt(50.0, 25.0)));
        // A stem: the nearest of its points, and its first where there is none.
        let stem = Outline::Stem { from: pt(50.0, 40.0), to: pt(50.0, 300.0) };
        assert!(near(crossing(&stem, 100.0, 300.0, pt(400.0, 120.0)), pt(50.0, 120.0)));
        assert!(near(crossing(&stem, 100.0, 300.0, pt(50.0, 150.0)), pt(50.0, 150.0)), "the centre of the box is on it");
        assert!(near(crossing(&stem, 100.0, 300.0, pt(400.0, f64::NAN)), pt(50.0, 40.0)));
        let none = Outline::Stem { from: pt(50.0, 300.0), to: pt(50.0, 300.0) };
        assert!(near(crossing(&none, 100.0, 300.0, pt(400.0, 120.0)), pt(50.0, 300.0)));
    }
}
