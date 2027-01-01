//! A guide in reach of a box that is placed goes before every place of another shape.
//!
//! The library puts a place before every line. So a box with a guide in reach is first asked by the guides and the other lines alone. Where a guide took one axis, a handle in reach
//! still gives the other its place, and with none the lines do; an outline gives nothing beside a guide. A guide point takes both axes and goes before a line guide. The guides are
//! weighed against the box by arithmetic before anything is asked, so a call with none in reach makes the queries it would make on a page with no guide.

use craft_snap as cs;
use kurbo::Point;

use super::call::{ON_POINT, along, mark_axis, other, take_axis, to_frame, to_turned};
use super::guide_point::{free_axes, line_mark, own_places};
use super::{Axis, Call, DEFAULT_ZOOM, Hit, Opts, Part, Query, Rect, Snapped, Subject, Target, Use, axis_of, holds_of};
use crate::snap::{Anchor, takes_zoom};

/// How far past the guides' strength a guide may be, in screen pixels, and still be asked about: the library has the last word on what is in reach.
const SLACK: f64 = 1.0e-6;

impl Call<'_> {
    /// The answer for a box with a guide in reach on an axis that `constraint` leaves free; `None` for any other subject, and where no guide pulls it.
    pub(super) fn guides_first(&mut self, query: &Query<'_>, constraint: cs::Constraint) -> Option<Snapped> {
        let Subject::Box(region) = query.subject else { return None };
        let s = self.settings;
        if ![region.x0, region.y0, region.x1, region.y1].iter().all(|v| v.is_finite()) {
            return None;
        }
        if !(self.policy.guides_first && s.snap && s.guides && !self.page.inhibit && query.using == Use::Place) {
            return None;
        }
        if !free_axes(constraint).iter().any(|axis| self.line_near(query, *axis)) && !self.point_near(query, &region) {
            return None;
        }
        let mut out = self.run(query, Opts { constraint, part: Part::Lines, ..Opts::new() });
        if !out.hits.iter().any(|h| h.target == Target::Guide) {
            return None;
        }
        if let Some(axis) = axis_beside(&out.hits, constraint) {
            self.fill_axis(query, &region, axis, &mut out);
        }
        Some(out)
    }

    /// Gives `out`, whose other axis a guide took, its place on `axis`: that of a second guide in reach, else of a handle, else of the lines.
    fn fill_axis(&mut self, query: &Query<'_>, region: &Rect, axis: Axis, out: &mut Snapped) {
        let guide = self.line_near(query, axis);
        // The lines are asked already where they hit on the axis, unless a guide there was left out for the pull of the first (the library takes no two pulls that together reach
        // past the larger strength). Those of a turned box are solved with its own sides, all at once.
        let known = self.subject_frame().is_some() || (!guide && out.hits.iter().any(|h| h.axis == Some(axis)));
        let handles = self.settings.snap_handles && !guide;
        if (known && !handles) || !self.queries_left() {
            return;
        }
        let opts = if handles {
            Opts { part: Part::Handles(axis), ..Opts::new() }
        } else {
            Opts { constraint: cs::Constraint::Axis(axis_of(axis)), part: Part::Lines, ..Opts::new() }
        };
        let asked = self.run(query, opts);
        out.truncated |= asked.truncated;
        if let Some(handle) = asked.hits.iter().find(|h| h.is_place()) {
            take_handle(out, &asked, handle, region, axis);
        } else if !known {
            take_axis(out, &asked, axis);
        }
        out.hits.sort_by_key(|h| h.axis == Some(Axis::Y));
        out.holds = holds_of(&out.hits, (out.dx, out.dy), self.settings, self.page, query);
    }

    /// Whether a line guide of `axis` may be in reach of the box or of a connection point of the moving shapes.
    fn line_near(&mut self, query: &Query<'_>, axis: Axis) -> bool {
        self.nearest_guide(query, axis).is_some_and(|pulled| self.guides_reach(query, pulled.by))
    }

    /// Whether a guide point of this page or of a background page may be in reach of a place of the box or of a connection point of the moving shapes.
    fn point_near(&mut self, query: &Query<'_>, region: &Rect) -> bool {
        let count = self.page.points.len().saturating_add(self.page.back_points.len());
        if count == 0 {
            return false;
        }
        let frame = self.subject_frame().map_or_else(|| to_frame(region), to_turned);
        let places: Vec<Point> = nine_places(&frame).into_iter().chain(own_places(query.own_points)).collect();
        self.spent.guide_pairs = self.spent.guide_pairs.saturating_add(count.saturating_mul(places.len()));
        self.page
            .points
            .iter()
            .chain(self.page.back_points.iter())
            .any(|g| places.iter().any(|p| self.guides_reach(query, (Point::new(g.at.0, g.at.1) - *p).hypot())))
    }

    /// Whether the guides may pull from `distance` paper inches.
    fn guides_reach(&self, query: &Query<'_>, distance: f64) -> bool {
        let zoom = if takes_zoom(query.zoom) { query.zoom } else { DEFAULT_ZOOM };
        distance.abs() * zoom <= f64::from(self.settings.strength.guides) + SLACK
    }
}

/// The free axis beside the one axis a line guide took. `None` where guides took both, and for a guide point, which pulls along no one axis.
fn axis_beside(hits: &[Hit], constraint: cs::Constraint) -> Option<Axis> {
    let guides: Vec<Option<Axis>> = hits.iter().filter(|h| h.target == Target::Guide).map(|h| h.axis).collect();
    match (guides.as_slice(), free_axes(constraint)) {
        ([Some(taken)], [_, _]) => Some(other(*taken)),
        _ => None,
    }
}

/// Gives `out` on `axis` the place of the handle `hit` that `from` found: the box goes along the axis as far as the handle pulled it, and a line is drawn from the box to the handle.
fn take_handle(out: &mut Snapped, from: &Snapped, hit: &Hit, region: &Rect, axis: Axis) {
    let Some(at) = hit.at else { return };
    let (line, across, by) = if axis == Axis::X { (at.0, at.1, from.dx) } else { (at.1, at.0, from.dy) };
    let (low, high) = along(region, axis);
    let anchor = [(Anchor::Low, low), (Anchor::Middle, (low + high) / 2.0), (Anchor::High, high)]
        .into_iter()
        .find(|(_, place)| (place + by - line).abs() <= ON_POINT)
        .map_or(Anchor::Point, |(anchor, _)| anchor);
    // What else the first answer pulled the box to, and drew, is where the box no longer is.
    out.hits.retain(|h| h.axis == Some(other(axis)));
    out.marks.retain(|m| mark_axis(m) == Some(other(axis)));
    out.hits.push(Hit {
        target: hit.target,
        axis: Some(axis),
        normal: None,
        line,
        at: None,
        anchor,
        shape: hit.shape,
        point: None,
        span: None,
        gap: None,
        extension: None,
    });
    let shift = match axis {
        Axis::X => {
            out.dx = by;
            out.dy
        }
        Axis::Y => {
            out.dy = by;
            out.dx
        }
    };
    let (start, end) = along(region, other(axis));
    out.marks.push(line_mark(axis, line, (start + shift, end + shift), across, (hit.target, hit.shape)));
}

/// The nine places of a box: its corners, the middles of its sides and its centre.
fn nine_places(frame: &cs::TurnedBox) -> [Point; 9] {
    let [a, b, c, d] = frame.corners();
    [a, b, c, d, a.midpoint(b), b.midpoint(c), c.midpoint(d), d.midpoint(a), frame.centre]
}
