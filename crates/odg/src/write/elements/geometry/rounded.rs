//! The outline of a shape with a `Rounding` as other programs are given it: its corners are drawn in the path (the bullet on flips, item 2), the same that the page shows.

use std::f64::consts::{FRAC_PI_2, TAU};

use diacraft_geom::corners::{Corner, Stretch, arc_segments, stretches};
use diacraft_geom::kurbo::{Arc, BezPath, CubicBez, Line, ParamCurve as _, PathEl, PathSeg, Point, QuadBez};

use super::run::Run;
use super::sec::Sec;
use super::{Body, Piece, Pt, VIEW};

/// Two places of the view box this close, and two directions this near, are one.
const SAME: f64 = 1.0e-9;

/// The runs of `sec` with their corners rounded by `radius` (inches), for a frame of this size in inches.
pub(super) fn round_section(sec: &mut Sec, radius: f64, size: (f64, f64)) {
    let Body::Runs(runs) = &mut sec.body else { return };
    for run in runs {
        if let Some(rounded) = rounded_run(run, radius, size) {
            *run = rounded;
            sec.reproduced = false;
        }
    }
}

/// The run with each corner rounded by `radius` (inches), or `None` for a run with no corner to round. It is worked in inches with y down the page, as in the view box: the mirror picture of a frame
/// has the same corners.
fn rounded_run(run: &Run, radius: f64, (w, h): (f64, f64)) -> Option<Run> {
    let to_view = |p: Point| (p.x / w * VIEW, p.y / h * VIEW);
    let segments = segments_of(run, (w, h))?;
    let stretches = stretches(segments.clone(), run.closed(), radius, |_| false)?;
    // A closed run starts where its first point's own corner ends, and a curve that runs on over that point where the corner beside it leaves it.
    let start = match (stretches.last(), stretches.first()) {
        (Some(Stretch::Corner(corner)), _) if run.closed() => to_view(corner.b),
        (_, Some(Stretch::Side { from: (share, at), .. })) if *share > 0.0 => to_view(*at),
        _ => run.start,
    };
    let mut pieces: Vec<Piece> = Vec::with_capacity(stretches.len());
    let mut pen = start;
    let line_to = |pieces: &mut Vec<Piece>, pen: Pt, to: Pt| {
        if (pen.0 - to.0).abs() > SAME || (pen.1 - to.1).abs() > SAME {
            pieces.push(Piece::Line(to));
        }
    };
    for stretch in stretches {
        match stretch {
            Stretch::Corner(corner) => {
                line_to(&mut pieces, pen, to_view(corner.a));
                pieces.extend(corner_pieces(&corner, (w, h)));
                pen = to_view(corner.b);
            }
            Stretch::Side { side, from, to } => {
                let piece = *run.pieces.get(side)?;
                let end = if to.0 < 1.0 { to_view(to.1) } else { piece.end() };
                match piece {
                    Piece::Line(_) => line_to(&mut pieces, pen, end),
                    // An arc is told by its ellipse and the rays through its two ends.
                    Piece::Arc { ccw, bx, .. } => pieces.push(Piece::Arc { ccw, bx, from: pen, to: end }),
                    Piece::Cubic { .. } | Piece::Quad { .. } if from.0 <= 0.0 && to.0 >= 1.0 => pieces.push(piece),
                    Piece::Cubic { .. } | Piece::Quad { .. } => {
                        // The segments stand in the order of the pieces.
                        let (_, whole) = segments.get(segments.partition_point(|(of, _)| *of < side))?;
                        pieces.push(match whole.subsegment(from.0..to.0) {
                            PathSeg::Line(_) => Piece::Line(end),
                            PathSeg::Quad(quad) => Piece::Quad { c: to_view(quad.p1), to: end },
                            PathSeg::Cubic(cubic) => Piece::Cubic { c1: to_view(cubic.p1), c2: to_view(cubic.p2), to: end },
                        });
                    }
                }
                pen = end;
            }
        }
    }
    Some(Run { start, pieces })
}

/// The segments of the run in inches, each with the number of its piece: an arc is as many cubics as follow it. `None` for a run with an arc that no number tells.
fn segments_of(run: &Run, (w, h): (f64, f64)) -> Option<Vec<(usize, PathSeg)>> {
    let inches = |p: Pt| Point::new(p.0 * w / VIEW, p.1 * h / VIEW);
    let mut out = Vec::with_capacity(run.pieces.len());
    let mut pen = inches(run.start);
    for (i, piece) in run.pieces.iter().enumerate() {
        let end = inches(piece.end());
        match *piece {
            Piece::Line(_) => out.push((i, PathSeg::Line(Line::new(pen, end)))),
            Piece::Cubic { c1, c2, .. } => out.push((i, PathSeg::Cubic(CubicBez::new(pen, inches(c1), inches(c2), end)))),
            Piece::Quad { c, .. } => out.push((i, PathSeg::Quad(QuadBez::new(pen, inches(c), end)))),
            Piece::Arc { ccw, bx: [left, top, right, bottom], .. } => {
                let (from, to) = (inches((left, top)), inches((right, bottom)));
                let (center, radii) = (from.midpoint(to), (to - from) / 2.0);
                let angle = |p: Point| ((p.y - center.y) / radii.y).atan2((p.x - center.x) / radii.x);
                // With y down the page a turn to the right as seen is one of rising angles.
                let round = (angle(end) - angle(pen)).rem_euclid(TAU);
                let sweep = if ccw { round - TAU } else { round };
                let pieces = arc_segments(pen, end, &Arc::new(center, radii, angle(pen), sweep, 0.0))?;
                out.extend(pieces.into_iter().map(|piece| (i, piece)));
            }
        }
        pen = end;
    }
    Some(out)
}

/// The arc of a corner: an `A` or a `W` for a right angle between sides along the frame's own axes, and else the cubics that follow it.
fn corner_pieces(corner: &Corner, (w, h): (f64, f64)) -> Vec<Piece> {
    let to_view = |p: Point| (p.x / w * VIEW, p.y / h * VIEW);
    let spoke = (corner.a - corner.center) / corner.radius;
    if (corner.turn - FRAC_PI_2).abs() < SAME && (spoke.x.abs() < SAME || spoke.y.abs() < SAME) {
        let (centre, rx, ry) = (to_view(corner.center), corner.radius / w * VIEW, corner.radius / h * VIEW);
        let bx = [centre.0 - rx, centre.1 - ry, centre.0 + rx, centre.1 + ry];
        // With y down the page a turn to the right as seen is one of rising angles.
        return vec![Piece::Arc { ccw: corner.sweep() < 0.0, bx, from: to_view(corner.a), to: to_view(corner.b) }];
    }
    let mut path = BezPath::new();
    path.move_to(corner.a);
    corner.draw(&mut path);
    let piece = |el: &PathEl| match *el {
        PathEl::CurveTo(c1, c2, to) => Some(Piece::Cubic { c1: to_view(c1), c2: to_view(c2), to: to_view(to) }),
        _ => None,
    };
    path.elements().iter().filter_map(piece).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/rounded/tests.rs"]
mod tests;
