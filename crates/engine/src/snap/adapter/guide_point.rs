//! The line guides nearest to a box that is placed, and a shape's own connection points pulled to one.
//!
//! The library pulls the box's edges and middles to a guide and the moving shapes' own places to the places of other shapes, and a place of one's own is never matched to a line.
//! So that a connection point of the shape lands on a line guide as an edge or a middle does, under the same option and strength, it is asked after the library's query: on each axis
//! the guide nearest to the box or to any of the points, within the pull of the guides, is put together with what the query found there. Of two hits on one axis the stronger kind wins
//! (the guides' kind outranks the alignment lines, the grid and the ruler), of one kind the nearer, and **an edge or a middle wins over a point at one distance**.

use craft_snap as cs;
use kurbo::Point;

use super::call::{along, other};
use super::{Axis, Call, Hit, Opts, P, Part, Query, Rect, Snapped, Subject, Target, Use, holds_of, rank_of, with_marks_of};
use crate::snap::{Anchor, GuideLine, MAX_OWN_POINTS, SnapMark};

/// How near two distances are to be one, in paper inches.
const SAME: f64 = 1.0e-9;

/// The guide of an axis nearest to the box, and the part of the box that is nearest to it.
#[derive(Clone, Copy)]
pub(super) struct Pulled {
    /// The guide's shape, and `None` for a guide of a background page, which holds nothing on this page.
    shape: Option<u32>,
    at: f64,
    /// An edge or the middle, or [`Anchor::Point`] for a connection point of the moving shapes.
    anchor: Anchor,
    /// How far the part moves to be on the guide.
    pub(super) by: f64,
    /// The part's place along the other axis.
    across: f64,
}

/// The nearest guide of the x axis and of the y axis; `None` where the page has no guide on the axis.
pub(super) type Pulls = [Option<Pulled>; 2];

impl Call<'_> {
    /// The guide of `axis` nearest to the box of `query` and the connection points of the moving shapes, however far it is: worked out once for the call.
    pub(super) fn nearest_guide(&mut self, query: &Query<'_>, axis: Axis) -> Option<Pulled> {
        let Subject::Box(region) = query.subject else { return None };
        let [x, y] = match self.pulls {
            Some(known) => known,
            None => {
                let made = [Axis::X, Axis::Y].map(|axis| self.weigh_guides(&region, (query.own_points, query.moving), axis));
                self.pulls = Some(made);
                made
            }
        };
        if axis == Axis::X { x } else { y }
    }

    /// One look at each pair of a guide of `axis` and a part of the box or one of the points `own`, at most `MAX_GUIDES` times three and `MAX_OWN_POINTS`.
    fn weigh_guides(&mut self, region: &Rect, (own, moving): (&[P], &[u32]), axis: Axis) -> Option<Pulled> {
        let (low, high) = along(region, axis);
        let sides = along(region, other(axis));
        let middle = (sides.0 + sides.1) / 2.0;
        let parts = [(Anchor::Low, low), (Anchor::Middle, (low + high) / 2.0), (Anchor::High, high)];
        let own: Vec<(f64, f64)> = own_places(own).map(|p| coordinate(&p, axis)).collect();
        let nearer = |by: f64, best: Option<Pulled>| by.is_finite() && best.is_none_or(|b| by.abs() < b.by.abs());
        let (mut edge, mut point): (Option<Pulled>, Option<Pulled>) = (None, None);
        let mut weighed = 0usize;
        let mut consider = |g: &GuideLine, shape: Option<u32>| {
            for (anchor, place) in parts {
                let by = g.at - place;
                if nearer(by, edge) {
                    edge = Some(Pulled { shape, at: g.at, anchor, by, across: middle });
                }
            }
            for (place, across) in &own {
                let by = g.at - *place;
                if nearer(by, point) {
                    point = Some(Pulled { shape, at: g.at, anchor: Anchor::Point, by, across: *across });
                }
            }
            weighed = weighed.saturating_add(parts.len()).saturating_add(own.len());
        };
        for g in self.page.guides.iter().filter(|g| g.axis == axis && !moving.contains(&g.id)) {
            consider(g, Some(g.id));
        }
        for g in self.page.back_guides.iter().filter(|g| g.axis == axis) {
            consider(g, None);
        }
        self.spent.guide_pairs = self.spent.guide_pairs.saturating_add(weighed);
        match (edge, point) {
            (Some(e), Some(p)) if p.by.abs() < e.by.abs() - SAME => Some(p),
            (e, p) => e.or(p),
        }
    }

    /// `out`, what the library found for `query`, with the pulls of the moving shapes' own connection points `own` to the line guides put in, and that of an edge or
    /// the middle as near, where the library left it out for the pull of the other axis. The points are where the subject is asked, before the snap. A place that was pulled to is
    /// left as it is.
    pub(super) fn with_guide_points(&mut self, query: &Query<'_>, opts: Opts, own: &[Point], mut out: Snapped) -> Snapped {
        let Subject::Box(region) = query.subject else { return out };
        let s = self.settings;
        let asked =
            s.snap && s.guides && !self.page.inhibit && query.using == Use::Place && !own.is_empty() && !matches!(opts.part, Part::Handles(_));
        if !asked || opts.nudge.is_some() || self.subject_frame().is_some() || out.hits.iter().any(Hit::is_place) {
            return out;
        }
        let pull = f64::from(s.strength.guides);
        let mut marks: Vec<(Axis, Pulled)> = Vec::new();
        for axis in free_axes(opts.constraint) {
            let Some(found) = self.nearest_guide(query, *axis).filter(|p| p.by.abs() * query.zoom <= pull) else { continue };
            let held = out.hits.iter().find(|h| h.axis == Some(*axis)).copied();
            let wins = held.is_none_or(|h| {
                let (stronger, same) = (rank_of(Target::Guide), rank_of(h.target));
                let moved = if *axis == Axis::X { out.dx } else { out.dy };
                stronger < same || (stronger == same && found.by.abs() < moved.abs() - SAME)
            });
            if !wins {
                continue;
            }
            out.hits.retain(|h| h.axis != Some(*axis));
            out.hits.push(Hit {
                target: Target::Guide,
                axis: Some(*axis),
                normal: None,
                line: found.at,
                at: None,
                anchor: found.anchor,
                shape: found.shape,
                point: None,
                span: None,
                gap: None,
                extension: None,
            });
            match axis {
                Axis::X => out.dx = found.by,
                Axis::Y => out.dy = found.by,
            }
            marks.push((*axis, found));
        }
        if marks.is_empty() {
            return out;
        }
        for (axis, found) in marks {
            // The line is drawn across the box where it lands and the point on the guide.
            let (low, high) = along(&region, other(axis));
            let shift = if axis == Axis::X { out.dy } else { out.dx };
            let line = line_mark(axis, found.at, (low + shift, high + shift), found.across + shift, (Target::Guide, found.shape));
            out.marks = with_marks_of(std::mem::take(&mut out.marks), &[line], axis);
        }
        out.hits.sort_by_key(|h| h.axis == Some(Axis::Y));
        out.holds = holds_of(&out.hits, (out.dx, out.dy), s, self.page, query);
        out
    }
}

/// The mark of the line at `at` that a box lies on from `low` to `high`, drawn on to the place `to` on the line. `on` is what the line is of: its kind and the shape or the guide.
pub(super) fn line_mark(axis: Axis, at: f64, (low, high): (f64, f64), to: f64, on: (Target, Option<u32>)) -> SnapMark {
    let end = |along: f64| if axis == Axis::X { (at, along) } else { (along, at) };
    let (target, shape) = on;
    SnapMark::Line { axis, normal: None, at, from: end(low.min(to)), to: end(high.max(to)), targets: vec![target], shape, count: 1, hit: true }
}

/// The connection points of the moving shapes that a call reads: those that are numbers, at most [`MAX_OWN_POINTS`].
pub(super) fn own_places(points: &[P]) -> impl Iterator<Item = Point> + '_ {
    points.iter().filter(|p| p.0.is_finite() && p.1.is_finite()).take(MAX_OWN_POINTS).map(|p| Point::new(p.0, p.1))
}

/// The axes a constraint leaves free; none for a constraint that is no pair of free axes (a ray, the keeping of proportions, a turn).
pub(super) fn free_axes(constraint: cs::Constraint) -> &'static [Axis] {
    match constraint {
        cs::Constraint::None => &[Axis::X, Axis::Y],
        cs::Constraint::Axis(cs::Axis::X) => &[Axis::X],
        cs::Constraint::Axis(cs::Axis::Y) => &[Axis::Y],
        _ => &[],
    }
}

fn coordinate(p: &Point, axis: Axis) -> (f64, f64) {
    match axis {
        Axis::X => (p.x, p.y),
        Axis::Y => (p.y, p.x),
    }
}
