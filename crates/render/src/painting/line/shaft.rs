//! How the shaft of a line is stroked: the pen with the dashes of its pattern, and the bands of a compound line. The line and its shadow are both drawn
//! by it, so that a shadow is the line as it is drawn.

use std::ops::Range;

use kurbo::{Arc, BezPath, Cap, ParamCurveArclen, PathEl, Point, Stroke, StrokeOpts, Vec2};

use crate::cells::style::LineLook;
use crate::frames::limits::{MAX_ROUND_BAND_DASHES, WORK_PER_DASH};
use crate::painting::line::dash::{self, Band, StrokePlan, Widths};
use crate::painting::line::points::without_points;

/// The length below which an open subpath is taken to close on itself.
const SAME_END: f64 = 1.0e-9;

/// How the shaft of a line is stroked: its pen with the dashes of its pattern, and the bands of a compound line.
pub(crate) struct Shaft {
    pub plan: StrokePlan,
    /// The bands of a compound line; none for a single line.
    pub bands: Vec<Band>,
    /// How long the path is that the pattern lies on, in paper inches: 0 for a solid line, which is not measured.
    pub length: f64,
}

impl Shaft {
    /// The shaft of `line`, as wide as `widths` say, along `path` (paper inches).
    pub(crate) fn of(line: &LineLook, widths: Widths, path: &BezPath, px_per_inch: f64) -> Shaft {
        let length = if line.pattern > 1 { path.segments().map(|seg| seg.arclen(1.0e-3)).sum() } else { 0.0 };
        let plan = match line.dash {
            Some(style) => dash::plan_style(widths, style, line.cap, length, px_per_inch),
            None => dash::plan(widths, line.pattern, line.cap, length, px_per_inch),
        };
        Shaft { plan, bands: dash::bands(line.compound, widths.drawn), length }
    }

    /// The work of the dashes, each counted in every band.
    pub(crate) fn dash_work(&self) -> u64 {
        self.dashes_drawn().saturating_mul(WORK_PER_DASH)
    }

    /// The work of offsetting the bands along `path`, with the arcs and the half discs a solid round compound line adds.
    pub(crate) fn path_work(&self, path: &BezPath) -> u64 {
        let pen = &self.plan.stroke;
        let solid = pen.dash_pattern.is_empty() && !self.plan.solid_for_count;
        let round_join = solid && pen.join == kurbo::Join::Round && !self.bands.is_empty();
        let round_ends = solid && pen.start_cap == Cap::Round && !self.bands.is_empty();
        dash::offset_work_with(path, self.bands.len(), round_join, round_ends)
    }

    /// The bands of a compound line along `path`, each path with the pen it is stroked with, or with none where it is filled, by the winding rule. **A dash of a line with a round cap
    /// ends in one round cap over the whole width**, so those bands are one path to fill. The paths are as true as `tolerance`.
    pub(crate) fn bands_along(&self, path: &BezPath, tolerance: f64) -> Vec<(BezPath, Option<Stroke>)> {
        if self.bands.is_empty() {
            return Vec::new();
        }
        let pen = &self.plan.stroke;
        let solid = pen.dash_pattern.is_empty() && !self.plan.solid_for_count;
        let round = pen.start_cap == Cap::Round && !solid && !pen.dash_pattern.is_empty();
        // The dashes begin again on every subpath, and a dash holds the points of the path it lies on, so the path's pieces count in each band beside the dashes its length gives.
        let points = u64::try_from(path.elements().len().saturating_mul(self.bands.len())).unwrap_or(u64::MAX);
        let drawn = if round && self.dashes_drawn().saturating_add(points) <= MAX_ROUND_BAND_DASHES {
            vec![(self.round_dashes(path, tolerance), None)]
        } else if solid && pen.start_cap == Cap::Round {
            self.round_solid(path, tolerance)
        } else if solid && pen.start_cap == Cap::Square {
            self.square_solid(path, tolerance)
        } else {
            let band = |band: &Band| (dash::offset_path(path, band.offset, tolerance), Some(Stroke { width: band.width, ..pen.clone() }));
            self.bands.iter().map(band).collect()
        };
        drawn.into_iter().filter(|(path, _)| !path.is_empty()).collect()
    }

    /// The solid bands of a compound line with a round cap: the bands with flat ends, round at their outer corners, and one whole half disc at each end of each open subpath. With a disc they are
    /// one path to fill, so that no seam shows where a band meets it and a see-through line is as dark everywhere.
    fn round_solid(&self, path: &BezPath, tolerance: f64) -> Vec<(BezPath, Option<Stroke>)> {
        let pen = &self.plan.stroke;
        let flat = |band: &Band| Stroke { width: band.width, ..pen.clone() }.with_caps(Cap::Butt);
        let sides: Vec<(Band, BezPath)> = self
            .bands
            .iter()
            .filter_map(|band| {
                let side = dash::offset_path_round(path, band.offset, tolerance);
                (!side.is_empty()).then_some((*band, side))
            })
            .collect();
        let discs = end_discs(path, pen.width / 2.0, tolerance);
        if !discs.is_empty() {
            let mut out = BezPath::new();
            for (band, side) in &sides {
                out.extend(kurbo::stroke(side.iter(), &flat(band), &StrokeOpts::default(), tolerance));
            }
            out.extend(discs.iter());
            return vec![(out, None)];
        }
        sides.into_iter().map(|(band, side)| (side, Some(flat(&band)))).collect()
    }

    /// The solid bands of a compound line with a square cap: each open subpath longer by half the full thickness at both ends along its tangent, and each band stroked flat.
    fn square_solid(&self, path: &BezPath, tolerance: f64) -> Vec<(BezPath, Option<Stroke>)> {
        let pen = &self.plan.stroke;
        let longer = extend_ends(path, pen.width / 2.0);
        self.bands
            .iter()
            .map(|band| {
                let side = dash::offset_path(&longer, band.offset, tolerance);
                let flat = Stroke { width: band.width, ..pen.clone() }.with_caps(Cap::Butt);
                (side, Some(flat))
            })
            .collect()
    }

    /// How many dashes are drawn, those of every band counted.
    fn dashes_drawn(&self) -> u64 {
        self.plan.dashes.saturating_mul(u64::try_from(self.bands.len().max(1)).unwrap_or(1))
    }

    /// Every dash of every band, cut flat, with its share of the round cap at the dash's two ends. The pieces of a dash meet edge to edge and wind the same way, so no seam shows in the
    /// one path they are.
    fn round_dashes(&self, path: &BezPath, tolerance: f64) -> BezPath {
        let pen = &self.plan.stroke;
        let dashed: BezPath = kurbo::dash(without_points(path).iter(), pen.dash_offset, &pen.dash_pattern).collect();
        let mut out = BezPath::new();
        for dash in dashed.elements().chunk_by(|_, next| !matches!(next, PathEl::MoveTo(_))) {
            let Some([start, end]) = tips(dash) else { continue };
            let dash = BezPath::from_vec(dash.to_vec());
            for band in &self.bands {
                let flat = Stroke::new(band.width).with_caps(Cap::Butt).with_join(pen.join).with_miter_limit(pen.miter_limit);
                let side = dash::offset_path(&dash, band.offset, tolerance);
                out.extend(kurbo::stroke(side.iter(), &flat, &StrokeOpts::default(), tolerance));
                let (right, left) = (band.offset - band.width / 2.0, band.offset + band.width / 2.0);
                // The way out at the start is against the line's own, so left and right change places there.
                part_of_cap(&mut out, end, pen.width / 2.0, (right, left), tolerance);
                part_of_cap(&mut out, start, pen.width / 2.0, (-left, -right), tolerance);
            }
        }
        out
    }
}

/// The ranges of `path`'s elements that make one subpath, each with whether it is closed.
fn subpaths(path: &BezPath) -> Vec<(Range<usize>, bool)> {
    let elements = path.elements();
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (k, el) in elements.iter().enumerate() {
        if matches!(el, PathEl::MoveTo(_))
            && let Some(from) = start.replace(k)
            && let Some(range) = elements.get(from..k)
        {
            out.push((from..k, subpath_closed(range)));
        }
    }
    if let Some(from) = start
        && let Some(range) = elements.get(from..elements.len())
    {
        out.push((from..elements.len(), subpath_closed(range)));
    }
    out
}

/// Whether `elements` close their subpath: a `ClosePath`, or two or more segments that come back to the point they began at.
fn subpath_closed(elements: &[PathEl]) -> bool {
    let mut first = None;
    let mut last = Point::ZERO;
    let mut segments = 0_usize;
    for el in elements {
        match *el {
            PathEl::MoveTo(p) => {
                if first.is_none() {
                    first = Some(p);
                }
                last = p;
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                last = p;
                segments = segments.saturating_add(1);
            }
            PathEl::ClosePath => return true,
        }
    }
    segments > 1 && first.is_some_and(|p| (last - p).hypot() <= SAME_END)
}

/// `path` with each open subpath longer by `half` at both ends along its tangent.
fn extend_ends(path: &BezPath, half: f64) -> BezPath {
    if !(half.is_finite() && half > 0.0) {
        return path.clone();
    }
    let elements = path.elements();
    let mut out = BezPath::new();
    for (range, closed) in subpaths(path) {
        let Some(sub) = elements.get(range) else { continue };
        if closed {
            out.extend(sub.iter().copied());
            continue;
        }
        let Some([start, end]) = tips(sub) else {
            out.extend(sub.iter().copied());
            continue;
        };
        let [(from, out_start), (to, out_end)] = [start, end];
        out.move_to(from + out_start * half);
        out.line_to(from);
        for el in sub.iter().skip(1) {
            out.push(*el);
        }
        out.line_to(to + out_end * half);
    }
    out
}

/// The whole half disc of the line's full thickness at each end of each open subpath of `path`.
fn end_discs(path: &BezPath, half: f64, tolerance: f64) -> BezPath {
    let mut out = BezPath::new();
    let elements = path.elements();
    for (range, closed) in subpaths(path) {
        if closed {
            continue;
        }
        let Some(sub) = elements.get(range) else { continue };
        let Some([start, end]) = tips(sub) else { continue };
        part_of_cap(&mut out, start, half, (-half, half), tolerance);
        part_of_cap(&mut out, end, half, (-half, half), tolerance);
    }
    out
}

/// The two ends of a dash, each a point and the way out of the dash there, a vector of length 1. `None` for a dash that has no direction.
fn tips(dash: &[PathEl]) -> Option<[(Point, Vec2); 2]> {
    let mut points = Vec::new();
    for el in dash {
        match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => points.push(p),
            PathEl::QuadTo(a, p) => points.extend([a, p]),
            PathEl::CurveTo(a, b, p) => points.extend([a, b, p]),
            PathEl::ClosePath => {}
        }
    }
    let (first, last) = (*points.first()?, *points.last()?);
    Some([way_out(first, points.iter())?, way_out(last, points.iter().rev())?])
}

/// The end of a dash and the way out of the dash there: from the first of the points `along` it that is not the end itself, which is on the tangent at the end.
fn way_out<'p>(end: Point, along: impl Iterator<Item = &'p Point>) -> Option<(Point, Vec2)> {
    let way = along.map(|p| end - *p).find(|way| way.hypot() > 0.0)?;
    Some((end, way / way.hypot()))
}

/// Adds to `out` the part of a round cap of radius `half` that lies from `right` to `left` of the way out of the line at its `tip` (distances to the left, `right` the smaller): a strip as
/// wide as a band, straight at the line's end and round at the other.
fn part_of_cap(out: &mut BezPath, (tip, way): (Point, Vec2), half: f64, (right, left): (f64, f64), tolerance: f64) {
    if !(half > 0.0 && half.is_finite() && left > right) {
        return;
    }
    let (right, left) = (right.clamp(-half, half), left.clamp(-half, half));
    let side = way.turn_90();
    let edge = |across: f64| tip + side * across;
    let turn = |across: f64| (across / half).asin();
    out.move_to(edge(right));
    out.line_to(edge(right) + way * (half * half - right * right).max(0.0).sqrt());
    out.extend(Arc::new(tip, (half, half), way.atan2() + turn(right), turn(left) - turn(right), 0.0).append_iter(tolerance));
    out.line_to(edge(left));
    out.close_path();
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/shaft/tests.rs"]
mod tests;
