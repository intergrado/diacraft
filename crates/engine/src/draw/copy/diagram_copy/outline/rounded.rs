//! The corners that `Rounding` rounds in an outline of a draw.io cell: the renderer's own (`diacraft_geom::corners`).

use diacraft_geom::corners::{Stretch, arc_segments, round, stretches};
use diacraft_geom::kurbo::{Arc, BezPath, CubicBez, Line, ParamCurve as _, PathEl, PathSeg, Point, QuadBez, Vec2};

use super::Step;
use crate::draw::copy::diagram_copy::scene::path::end_of;

/// The steps with each corner of every run rounded to `radius`. What a corner leaves of a side is drawn as the side was, an arc as an arc.
pub(in crate::draw::copy::diagram_copy) fn rounded(steps: Vec<Step>, radius: f64) -> Vec<Step> {
    if !(radius.is_finite() && radius > 0.0) {
        return steps;
    }
    let mut out = Vec::with_capacity(steps.len());
    let mut run: Vec<Step> = Vec::new();
    for step in steps {
        if matches!(step, Step::Move(_)) && !run.is_empty() {
            round_run(&mut run, radius, &mut out);
        }
        run.push(step);
    }
    round_run(&mut run, radius, &mut out);
    out
}

/// Moves the steps of one run to `out`, its corners rounded.
fn round_run(run: &mut Vec<Step>, radius: f64, out: &mut Vec<Step>) {
    if run.iter().all(|step| matches!(step, Step::Move(_) | Step::Line(_) | Step::Close)) {
        out.extend(of_lines(run, radius));
        run.clear();
        return;
    }
    let closed = matches!(run.last(), Some(Step::Close));
    let found = segments_of(run).and_then(|segments| Some((stretches(segments.clone(), closed, radius, |_| false)?, segments)));
    let Some((stretches, segments)) = found else {
        out.append(run);
        return;
    };
    let count = stretches.len();
    for (i, stretch) in stretches.into_iter().enumerate() {
        if i == 0 {
            out.push(Step::Move(match stretch {
                Stretch::Side { from, .. } => from.1,
                Stretch::Corner(corner) => corner.a,
            }));
        }
        match stretch {
            Stretch::Corner(corner) => {
                let mut arc = BezPath::new();
                arc.move_to(corner.a);
                corner.draw(&mut arc);
                out.extend(
                    arc.elements().iter().filter_map(|el| if let PathEl::CurveTo(a, b, to) = *el { Some(Step::Cubic(a, b, to)) } else { None }),
                );
            }
            Stretch::Side { side, from, to } => match run.get(side) {
                // The last line back to the start is the close itself.
                Some(Step::Line(_) | Step::Close) if closed && i + 1 == count => {}
                Some(Step::Line(_) | Step::Close) => out.push(Step::Line(to.1)),
                Some(Step::Arc { radii, rotation, sweep, .. }) => {
                    out.push(Step::Arc { to: to.1, radii: *radii, rotation: *rotation, sweep: sweep * (to.0 - from.0) });
                }
                Some(whole @ (Step::Quad(..) | Step::Cubic(..))) if from.0 <= 0.0 && to.0 >= 1.0 => out.push(*whole),
                Some(Step::Quad(..) | Step::Cubic(..)) => {
                    // The segments stand in the order of the steps.
                    let at = segments.partition_point(|(of, _)| *of < side);
                    out.extend(segments.get(at).map(|(_, segment)| match segment.subsegment(from.0..to.0) {
                        PathSeg::Line(line) => Step::Line(line.p1),
                        PathSeg::Quad(quad) => Step::Quad(quad.p1, quad.p2),
                        PathSeg::Cubic(cubic) => Step::Cubic(cubic.p1, cubic.p2, cubic.p3),
                    }));
                }
                Some(Step::Move(_)) | None => {}
            },
        }
    }
    if closed {
        out.push(Step::Close);
    }
    run.clear();
}

/// The steps of a run of straight lines with its corners rounded.
fn of_lines(run: &[Step], radius: f64) -> Vec<Step> {
    let mut path = BezPath::new();
    for step in run {
        match *step {
            Step::Move(p) => path.move_to(p),
            Step::Line(p) => path.line_to(p),
            Step::Close => path.close_path(),
            _ => {}
        }
    }
    let step = |el: &PathEl| match *el {
        PathEl::MoveTo(p) => Step::Move(p),
        PathEl::LineTo(p) => Step::Line(p),
        PathEl::QuadTo(c, p) => Step::Quad(c, p),
        PathEl::CurveTo(a, b, p) => Step::Cubic(a, b, p),
        PathEl::ClosePath => Step::Close,
    };
    round(&path, radius).elements().iter().map(step).collect()
}

/// The segments of a run, each with the number of its step: an arc is as many cubics as follow it, and the close is the line back to the start. `None` for a run with an arc that no number tells.
fn segments_of(run: &[Step]) -> Option<Vec<(usize, PathSeg)>> {
    let mut out: Vec<(usize, PathSeg)> = Vec::with_capacity(run.len());
    let start = run.first().and_then(end_of).unwrap_or(Point::ZERO);
    let mut pen = start;
    for (i, step) in run.iter().enumerate() {
        match *step {
            Step::Move(_) => {}
            Step::Line(to) => out.push((i, PathSeg::Line(Line::new(pen, to)))),
            Step::Close => out.push((i, PathSeg::Line(Line::new(pen, start)))),
            Step::Quad(c, to) => out.push((i, PathSeg::Quad(QuadBez::new(pen, c, to)))),
            Step::Cubic(a, b, to) => out.push((i, PathSeg::Cubic(CubicBez::new(pen, a, b, to)))),
            Step::Arc { to, radii, rotation, sweep } => {
                let pieces = arc_segments(pen, to, &around(pen, to, radii, rotation, sweep))?;
                out.extend(pieces.into_iter().map(|piece| (i, piece)));
            }
        }
        pen = end_of(step).unwrap_or(start);
    }
    Some(out)
}

/// The arc from one point to another with these radii, the axis of `radii.x` at `rotation`, that goes round its middle by `sweep`.
fn around(from: Point, to: Point, radii: Vec2, rotation: f64, sweep: f64) -> Arc {
    let (sin, cos) = rotation.sin_cos();
    // The two points as they stand to a circle of radius 1.
    let on_circle = |p: Point| Vec2::new((p.x * cos + p.y * sin) / radii.x, (p.y * cos - p.x * sin) / radii.y);
    let (a, b) = (on_circle(from), on_circle(to));
    let chord = b - a;
    let middle = (a + b) / 2.0 + Vec2::new(-chord.y, chord.x) / (2.0 * (sweep / 2.0).tan());
    let center = Point::new(middle.x * radii.x * cos - middle.y * radii.y * sin, middle.x * radii.x * sin + middle.y * radii.y * cos);
    Arc::new(center, radii, (a - middle).atan2(), sweep, rotation)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/outline/rounded/tests.rs"]
mod tests;
