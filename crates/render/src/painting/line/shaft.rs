//! How the shaft of a line is stroked: the pen with the dashes of its pattern, and the bands of a compound line. The line and its shadow are both drawn
//! by it, so that a shadow is the line as it is drawn.

use kurbo::{Arc, BezPath, Cap, ParamCurveArclen, PathEl, Point, Stroke, StrokeOpts, Vec2};

use crate::cells::style::LineLook;
use crate::frames::limits::{MAX_ROUND_BAND_DASHES, WORK_PER_DASH};
use crate::painting::line::dash::{self, Band, StrokePlan, Widths};
use crate::painting::line::points::without_points;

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

    /// The bands of a compound line along `path`, each path with the pen it is stroked with, or with none where it is filled, by the winding rule. **A dash of a line with a round cap
    /// ends in one round cap over the whole width**, so those bands are one path to fill. The paths are as true as `tolerance`.
    pub(crate) fn bands_along(&self, path: &BezPath, tolerance: f64) -> Vec<(BezPath, Option<Stroke>)> {
        let pen = &self.plan.stroke;
        let round = pen.start_cap == Cap::Round && !pen.dash_pattern.is_empty();
        // The dashes begin again on every subpath, and a dash holds the points of the path it lies on, so the path's pieces count in each band beside the dashes its length gives.
        let points = u64::try_from(path.elements().len().saturating_mul(self.bands.len())).unwrap_or(u64::MAX);
        let drawn = if round && self.dashes_drawn().saturating_add(points) <= MAX_ROUND_BAND_DASHES {
            vec![(self.round_dashes(path, tolerance), None)]
        } else {
            let band = |band: &Band| (dash::offset_path(path, band.offset, tolerance), Some(Stroke { width: band.width, ..pen.clone() }));
            self.bands.iter().map(band).collect()
        };
        drawn.into_iter().filter(|(path, _)| !path.is_empty()).collect()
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
