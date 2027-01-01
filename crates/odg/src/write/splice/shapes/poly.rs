//! A one-dimensional shape whose geometry is not the plain line, written as the polyline it draws.
//!
//! A segment whose geometry is its own (a `Fixed1D` master's zigzag or loop, which a reroute leaves alone) is written as the outline it draws, a
//! `draw:polyline`, or a `draw:path` when a row is a curve, with the segment's line style. [`segs_of`] takes the rows to the page by the shape's own
//! map (`own::local_to_parent`, the renderer's) and the groups round it; [`placed`] gives the box, the `svg:viewBox` and the whole-number data in
//! hundredths of a millimetre from the page's top left, of the paper in a drawing that is larger there than it is. Arcs and Freeform splines are
//! cubics cut where they turn on the page ([`spline_pieces`]), and a closed section that fills is a `draw:path` closed with `Z`. A segment
//! glued at an end is a `draw:connector` of type `line` on these points (`Editor::connector_text`). Any other geometry (several sections, a row of
//! another kind, a second move, an open section that fills, a box of no width or height) stays a `draw:line`, its geometry in DiaCraft's data, which carries the
//! segment's frame (`native::Frame::Segment`).
mod conjugate;
mod page_ellipse;
mod way;

use std::f64::consts::{FRAC_PI_4, PI, TAU};

use diacraft_doc::{Row, Section, Sheet, Value, connector_block};
use diacraft_geom::kurbo::{CubicBez, ParamCurveExtrema, Point, Rect, Size};
use diacraft_geom::{ArcFallback, Bound, DrawStep, GeomRow, Nurbs, build_row_draws, circular_arc, elliptical_arc, is_closed};

use super::super::super::elements::own;
use super::route::{Seg, control_points, hundredths};
use crate::read::Affine;
use conjugate::Conjugate;
use page_ellipse::PageEllipse;
use way::Way;
pub(crate) use way::way_of;

/// The cells a plain outline's section holds: its five flags. A section with any other cell of its own is not one whose form a polyline says whole.
const FLAGS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

/// The most radians one cubic of an arc covers: an eighth of a turn, which leaves the exact arc by at most 4.2E-6 of its radius (2.7E-4 for a quarter turn, falling with the sixth power of
/// the angle), below the hundredth of a millimetre the file holds for any arc under 2 metres across.
const MOST_PIECE: f64 = FRAC_PI_4;

/// The most cubics one arc row is written as: a full turn is eight eighths, and the four turns of its box cut at most four of them again.
const MOST_PIECES: usize = 16;

/// The most pieces an outline holds once the splines in it are cut: a Freeform stroke fits at most 2,000 cubics, and each is cut a few times.
const MOST_SPLINE_PIECES: usize = 16_000;

/// How far, in inches, a control point of a cubic may pass the box of its two ends before the cubic is cut again: under half the hundredth of a millimetre the file's numbers hold.
const PAST_ITS_BOX: f64 = 1.0e-4;

/// The most times a piece of a cubic is halved to bring its control points into the box of its ends: each halving takes them several times nearer.
const MOST_HALVINGS: u32 = 12;

/// An outline of a segment, on the page: its segments, and whether it is a closed area that fills (a `draw:path` closed with `Z`). See the module documentation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Outline {
    pub segs: Vec<Seg>,
    /// The path closes with `Z`: the section fills (`NoFill` 0) and the outline is closed, its last point its first; or it is a full ellipse, which has no ends.
    pub filled: bool,
}

/// An outline placed on a page: its box and its data, in whole steps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    /// How many steps make a hundredth of a millimetre of the drawing: one, or more in a drawing that is larger on paper than it is ([`crate::paper::steps_in_a_hundredth`]).
    pub steps: u32,
    /// The box's left and top edges, from the page's top left.
    pub left: i64,
    pub top: i64,
    /// The box's size: both more than 0.
    pub width: i64,
    pub height: i64,
    /// `draw:points` (a polyline), or `svg:d` (a path), in the view box: from the corner of the box, each coordinate a whole number.
    pub data: String,
    /// `svg:viewBox`: `0 0 <width> <height>`.
    pub view_box: String,
    /// The data is a path's: a row was a curve, or the outline has more lines than one.
    pub path: bool,
    /// How many lines the outline has: one for each move.
    pub runs: usize,
}

/// A cubic on the page: its first point, its two control points and its last point.
type Cubic = [(f64, f64); 4];

impl Placed {
    /// The box as `svg:x`, `svg:y`, `svg:width` and `svg:height` say it, in inches.
    #[expect(clippy::cast_precision_loss, reason = "a placed coordinate is checked against MOST_PATH_NUMBER (1e12), exact in f64")]
    pub(crate) fn frame(&self) -> [(&'static str, f64); 4] {
        let inches = |steps: i64| steps as f64 / (super::route::HUNDREDTHS_PER_INCH * f64::from(self.steps));
        [("x", inches(self.left)), ("y", inches(self.top)), ("width", inches(self.width)), ("height", inches(self.height))]
    }
}

/// The number a flag of `section` holds (`false` for none): `None` for a cell that is no flag of the five, or that holds no number.
fn flag(section: &Section, name: &str) -> Option<bool> {
    match section.cells.get(name) {
        None => Some(false),
        Some(cell) => cell.value.as_ref()?.number().filter(|n| n.is_finite()).map(|n| n == 1.0),
    }
}

/// Whether the section is a stroked outline that is shown, and whether it fills: `NoLine` and `NoShow` 0 (or none), and no cell of its own but the flags. `Some(true)` for `NoFill` 0 (or
/// none: a section fills unless it says not), `Some(false)` for `NoFill` 1.
fn plain_flags(section: &Section) -> Option<bool> {
    if section.cells.keys().any(|name| !FLAGS.contains(&name.as_str())) {
        return None;
    }
    // (A flag that is not a number is none: `flag` is `None`.)
    let (no_fill, line, shown) = (flag(section, "NoFill")?, flag(section, "NoLine")?, flag(section, "NoShow")?);
    (!line && !shown && flag(section, "NoSnap").is_some() && flag(section, "NoQuickDrag").is_some()).then_some(!no_fill)
}

/// The outline of the segment whose own sheet is `sheet`, on the page (inches, y up), as segments of a path: the rows of its one `Geometry` section taken through the map of the shape's frame
/// and of `outer`, the groups around it. `None` for a geometry this writer does not say (the module documentation). Each row is a step of `steps`, counted before it is looked at.
///
/// An `ArcTo`, an `EllipticalArcTo` and a lone `Ellipse` are the arcs the renderer draws ([`diacraft_geom::circular_arc`],
/// [`diacraft_geom::elliptical_arc`], with its fall-backs to the chord), written as cubics of at most an eighth of a turn ([`MOST_PIECE`]), cut at
/// their leftmost, rightmost, lowest and highest points, so that the box of the control points is the box of the curve, which is where another
/// program puts the frame.
pub(crate) fn segs_of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    outline_of(sheet, outer, steps).map(|outline| outline.segs)
}

/// The frame's size, which the fall-backs of an arc read (an `ArcTo` whose chord is rounding noise, an `EllipticalArcTo` of ratio 0 on a frame of no height).
fn frame_size(sheet: &Sheet) -> Option<Size> {
    Some(Size::new(own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?))
}

/// The first point and the pen, in the shape's own frame: an arc is worked out there, as the renderer works it out. `in_pairs` lets a section hold more lines than one: a pair of lines along a
/// route. Any other section with a second move is one that a connector says better, which joins the dashes of one line ([`super::route::without_hops`]).
fn outline_rows(
    section: &Section,
    in_pairs: bool,
    size: Size,
    map: &Affine,
    out: &mut Vec<Seg>,
    steps: &mut u64,
) -> Option<(Point, Point, bool, bool)> {
    let (mut first, mut pen) = (Point::ZERO, Point::ZERO);
    let mut closed = false;
    let mut whole_ellipse = false;
    for (i, row) in section.rows.iter().enumerate() {
        let at = |name: &str| number_of(row, name);
        let end = Point::new(at("X")?, at("Y")?);
        match (row.row_type.as_deref(), i) {
            (Some("MoveTo"), 0) => {
                out.push(Seg::Move(map.apply(end.x, end.y)));
                first = end;
            }
            // The second of a pair of lines: nothing of it fills.
            (Some("MoveTo"), 1..) if in_pairs && flag(section, "NoFill") == Some(true) => out.push(Seg::Move(map.apply(end.x, end.y))),
            (Some("LineTo"), 1..) => out.push(Seg::Line(map.apply(end.x, end.y))),
            (Some("NURBSTo"), 1..) => match control_points(row) {
                // One cubic in the segment's own lengths, as a curved route holds it.
                Some([x1, y1, x2, y2]) => out.push(Seg::Curve(map.apply(x1, y1), map.apply(x2, y2), map.apply(end.x, end.y))),
                // A composite of cubics, as a Freeform stroke is.
                None => spline_pieces(row, (pen, end), size, map, out, steps)?,
            },
            (Some("ArcTo"), 1..) => match circular_arc(pen, end, at("A")?, size) {
                Ok(arc) => {
                    let circle = Conjugate { centre: arc.center, u: (arc.radius, 0.0), v: (0.0, arc.radius) };
                    arc_pieces(&circle.on(map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), out)?;
                }
                // (A sum that overflows is drawn as the chord with a warning: no outline says that.)
                Err(ArcFallback::Overflow) => return None,
                Err(_) => out.push(Seg::Line(map.apply(end.x, end.y))),
            },
            (Some("EllipticalArcTo"), 1..) => {
                let (mid, angle, ratio) = (Point::new(at("A")?, at("B")?), at("C")?, at("D")?);
                match elliptical_arc(pen, mid, end, angle, ratio) {
                    Ok(arc) => {
                        let (sin, cos) = arc.rotation.sin_cos();
                        let ellipse =
                            Conjugate { centre: arc.center, u: (cos * arc.radii.x, sin * arc.radii.x), v: (-sin * arc.radii.y, cos * arc.radii.y) };
                        arc_pieces(&ellipse.on(map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), out)?;
                    }
                    Err(ArcFallback::Overflow) => return None,
                    // A ratio of 0 on a frame of no width or no height is the way to the middle point and on to the end; on any other frame the chord.
                    Err(ArcFallback::Ratio) if ratio == 0.0 && (size.width == 0.0 || size.height == 0.0) => {
                        out.push(Seg::Line(map.apply(mid.x, mid.y)));
                        out.push(Seg::Line(map.apply(end.x, end.y)));
                    }
                    Err(_) => out.push(Seg::Line(map.apply(end.x, end.y))),
                }
            }
            // A lone `Ellipse` is a closed path of its own, from its first point toward its second, a full turn.
            (Some("Ellipse"), 0) if section.rows.len() == 1 => {
                let (a, c) = (Point::new(at("A")?, at("B")?), Point::new(at("C")?, at("D")?));
                let ellipse = Conjugate { centre: end, u: (a.x - end.x, a.y - end.y), v: (c.x - end.x, c.y - end.y) };
                let start = map.apply(a.x, a.y);
                out.push(Seg::Move(start));
                arc_pieces(&ellipse.on(map), (0.0, TAU), (start, start), out)?;
                closed = true;
                whole_ellipse = true;
                continue;
            }
            _ => return None,
        }
        pen = end;
    }
    Some((first, pen, closed, whole_ellipse))
}

/// The last point of a filled outline is its first, and a full ellipse has no ends: it is closed whether it fills or not.
fn finish_outline(mut out: Vec<Seg>, fills: bool, first: Point, pen: Point, closed: bool, whole_ellipse: bool) -> Option<Outline> {
    let closed = closed || (out.len() >= 2 && is_closed(first, pen));
    if fills && !closed {
        return None;
    }
    if fills {
        // The last point is the first, to the last digit, so that the closing `Z` draws no side of its own and the reader adds no row for it.
        let start = match out.first() {
            Some(Seg::Move(p)) => *p,
            _ => return None,
        };
        match out.last_mut() {
            Some(Seg::Line(p) | Seg::Curve(_, _, p)) => *p = start,
            _ => return None,
        }
    }
    // (A full ellipse has no ends: it is closed whether it fills or not.)
    (out.len() >= 2).then_some(Outline { segs: out, filled: fills || whole_ellipse })
}

/// The one section that the segment of `sheet` draws: its only one, or the outline of a connector that is drawn along its route.
fn drawn_section(sheet: &Sheet) -> Option<&Section> {
    if let Some(outline) = connector_block::outline_section(sheet) {
        return Some(outline);
    }
    let mut found = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && !s.del);
    let only = found.next()?;
    (found.next().is_none() && only.ix == Some(0)).then_some(only)
}

/// [`segs_of`] with whether the outline is a closed area that fills ([`Outline::filled`]): the last point of a filled one is its first, exactly.
pub(crate) fn outline_of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Outline> {
    let Way { segs, fills, first, pen, closed, whole_ellipse } = Way::of(sheet, outer, steps)?;
    finish_outline(segs, fills, first, pen, closed, whole_ellipse)
}

/// The curves of a `NURBSTo` row that is a composite of cubics (degree 3 and every weight 1: the row the Freeform tool writes), from the pen `from` to the row's end `to`, added to `out`:
/// the Bezier pieces the renderer cuts it into, **each cut again where it turns on the page** ([`cubic_pieces`]). `None` for any other spline. Each control point is a step of `steps`.
pub(super) fn spline_pieces(row: &Row, (from, to): (Point, Point), size: Size, map: &Affine, out: &mut Vec<Seg>, steps: &mut u64) -> Option<()> {
    let cell = row.cells.get("E")?;
    let text = cell.formula.text().or_else(|| cell.value.as_ref().map(Value::text))?;
    let nurbs = Nurbs::from_text(text).ok()?;
    let (last_weight, first_weight) = (number_of(row, "B")?, number_of(row, "D")?);
    if nurbs.degree != 3.0 || last_weight != 1.0 || first_weight != 1.0 || nurbs.points.iter().any(|p| p.weight != 1.0) {
        return None;
    }
    *steps = steps.saturating_add(nurbs.points.len() as u64);
    let curve = GeomRow::NurbsTo {
        x: to.x,
        y: to.y,
        second_last_knot: number_of(row, "A")?,
        last_weight,
        first_knot: number_of(row, "C")?,
        first_weight,
        nurbs: Some(nurbs),
    };
    let drawn = build_row_draws(&[GeomRow::MoveTo { x: from.x, y: from.y }, curve], size, Bound::default()).ok()?;
    let on_page = |p: Point| map.apply(p.x, p.y);
    let mut pen = from;
    let mut drew = false;
    for step in drawn.rows.iter().filter(|r| r.first > 0).flat_map(|r| r.steps.iter()) {
        match *step {
            DrawStep::Line(p) => {
                out.push(Seg::Line(on_page(p)));
                pen = p;
            }
            DrawStep::Cubic(c1, c2, p) => {
                cubic_pieces([on_page(pen), on_page(c1), on_page(c2), on_page(p)], out)?;
                pen = p;
            }
            // A quadratic piece is not of a cubic spline, and a jump is a curve that does not begin on the pen.
            DrawStep::Quad(..) | DrawStep::Jump(_) => return None,
        }
        drew = true;
    }
    drew.then_some(())
}

/// A cubic on the page, added to `out`: **cut where it turns** (where its derivative in x or in y is 0), and a piece whose control point still passes the box of its ends halved until it does
/// not. So the box of the control points is the box of the curve, which is the box another program puts at the frame, as for the arcs ([`arc_pieces`]).
fn cubic_pieces(points: Cubic, out: &mut Vec<Seg>) -> Option<()> {
    if !points.iter().all(|p| p.0.is_finite() && p.1.is_finite()) {
        return None;
    }
    let mut cuts: Vec<f64> = Vec::with_capacity(4);
    for axis in [points.map(|p| p.0), points.map(|p| p.1)] {
        let [a, b, c, d] = axis;
        // A third of the derivative is `(b - a)(1 - t)^2 + 2(c - b)(1 - t)t + (d - c)t^2`.
        let (u, v, w) = (b - a, c - b, d - c);
        roots(u - 2.0 * v + w, 2.0 * (v - u), u, &mut cuts);
    }
    // (A root that is no number fails both tests.)
    cuts.retain(|t| *t > 1.0e-9 && *t < 1.0 - 1.0e-9);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1.0e-9);
    let (mut rest, mut done) = (points, 0.0);
    for t in cuts {
        let (head, tail) = split(rest, (t - done) / (1.0 - done));
        held_in_its_box(head, 0, out)?;
        (rest, done) = (tail, t);
    }
    held_in_its_box(rest, 0, out)
}

/// The numbers `t` at which `a t^2 + b t + c` is 0, added to `out`.
fn roots(a: f64, b: f64, c: f64, out: &mut Vec<f64>) {
    if a.abs() <= 1.0e-12 * b.abs().max(c.abs()) {
        if b != 0.0 {
            out.push(-c / b);
        }
        return;
    }
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return;
    }
    // The two roots in the form that loses no digits to cancellation.
    let q = -0.5 * (b + discriminant.sqrt().copysign(b));
    out.push(q / a);
    if q != 0.0 {
        out.push(c / q);
    }
}

/// The two cubics a cubic is at the parameter `t` (de Casteljau).
fn split([a, b, c, d]: Cubic, t: f64) -> (Cubic, Cubic) {
    let mix = |p: (f64, f64), q: (f64, f64)| (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
    let (ab, bc, cd) = (mix(a, b), mix(b, c), mix(c, d));
    let (abc, bcd) = (mix(ab, bc), mix(bc, cd));
    let middle = mix(abc, bcd);
    ([a, ab, abc, middle], [middle, bcd, cd, d])
}

/// A piece that goes one way in x and in y, added to `out` once its control points are in the box of its ends: halved while they pass it by more than [`PAST_ITS_BOX`], and then held in it.
fn held_in_its_box(piece: Cubic, halvings: u32, out: &mut Vec<Seg>) -> Option<()> {
    let [a, c1, c2, b] = piece;
    let (low, high) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
    let past = |p: (f64, f64)| (low.0 - p.0).max(p.0 - high.0).max(low.1 - p.1).max(p.1 - high.1);
    if halvings < MOST_HALVINGS && past(c1).max(past(c2)) > PAST_ITS_BOX {
        let (head, tail) = split(piece, 0.5);
        held_in_its_box(head, halvings + 1, out)?;
        return held_in_its_box(tail, halvings + 1, out);
    }
    if out.len() >= MOST_SPLINE_PIECES {
        return None;
    }
    out.try_reserve(1).ok()?;
    // (Not `clamp`, which panics on a bound that is no number.)
    let within = |p: (f64, f64)| (p.0.max(low.0).min(high.0), p.1.max(low.1).min(high.1));
    out.push(Seg::Curve(within(c1), within(c2), b));
    Some(())
}

/// The number the cell `name` of `row` holds, when it is a finite one.
fn number_of(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).filter(|v| v.is_finite())
}

/// The cubics of the arc of `ellipse` from the parameter `from` through `sweep` radians into `out`, from `first` (the pen, on the page) to `last` (the row's end), which they leave and reach
/// exactly. **The arc is cut where it turns on the page** (where the derivative of x or of y is 0), and each piece again into equal ones of at most [`MOST_PIECE`]; each is the cubic whose
/// arms are `4/3 tan(angle / 4)` of the tangent at its ends. `None` for numbers that are not finite.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the sweep is checked to at most one turn and the piece count clamped to MOST_PIECES (16), so count and k are exact in f64"
)]
fn arc_pieces(ellipse: &PageEllipse, (from, sweep): (f64, f64), (first, last): ((f64, f64), (f64, f64)), out: &mut Vec<Seg>) -> Option<()> {
    if !(from.is_finite() && sweep.is_finite() && sweep.abs() <= TAU + 1e-9) {
        return None;
    }
    let to = from + sweep;
    let (lo, hi) = (from.min(to), from.max(to));
    // The parameters at which x, and y, turn: `-u sin t + v cos t = 0`, at `atan2(v, u)` and half a turn on.
    let mut cuts: Vec<f64> = Vec::with_capacity(8);
    for base in [ellipse.v.0.atan2(ellipse.u.0), ellipse.v.1.atan2(ellipse.u.1)] {
        if !base.is_finite() {
            return None;
        }
        for half in [0.0, PI] {
            let turn = base + half;
            // The first `turn + k 2 pi` above `lo`, then each one on while it is below `hi` (a sweep of at most a turn holds at most two).
            let mut t = turn + ((lo - turn) / TAU).ceil() * TAU;
            for _ in 0..3 {
                if t > lo + 1e-12 && t < hi - 1e-12 {
                    cuts.push(t);
                }
                t += TAU;
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    if sweep < 0.0 {
        cuts.reverse();
    }
    let mut stops: Vec<f64> = Vec::with_capacity(cuts.len() + 2);
    stops.push(from);
    stops.extend(cuts.iter().copied().filter(|t| (t - from).abs() > 1e-12 && (t - to).abs() > 1e-12));
    stops.push(to);
    stops.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    // Each stretch between two stops, in equal pieces of at most `MOST_PIECE`.
    let mut params: Vec<f64> = Vec::with_capacity(MOST_PIECES + 1);
    params.push(from);
    for pair in stops.windows(2) {
        let [a, b] = [*pair.first()?, *pair.get(1)?];
        let count = ((b - a).abs() / MOST_PIECE).ceil().clamp(1.0, MOST_PIECES as f64) as usize;
        for k in 1..=count {
            params.push(a + (b - a) * k as f64 / count as f64);
        }
    }
    if params.len() > MOST_PIECES + 1 {
        return None;
    }
    out.try_reserve(params.len()).ok()?;
    let mut at = first;
    let pieces = params.len().saturating_sub(1);
    for (k, pair) in params.windows(2).enumerate() {
        let [t0, t1] = [*pair.first()?, *pair.get(1)?];
        let arm = 4.0 / 3.0 * ((t1 - t0) / 4.0).tan();
        let next = if k + 1 == pieces { last } else { ellipse.point(t1) };
        let (d0, d1) = (ellipse.tangent(t0), ellipse.tangent(t1));
        let c1 = (at.0 + d0.0 * arm, at.1 + d0.1 * arm);
        let c2 = (next.0 - d1.0 * arm, next.1 - d1.1 * arm);
        if ![c1.0, c1.1, c2.0, c2.1, next.0, next.1].iter().all(|v| v.is_finite()) {
            return None;
        }
        out.push(Seg::Curve(c1, c2, next));
        at = next;
    }
    Some(())
}

/// The outline `route` (inches, y up) placed on a page `height` inches high, **a `draw:path` closed with `Z` when `closed`** (an area that fills: [`Outline::filled`]). `None` for a route that
/// does not begin with a move, for a point that cannot be written (not a number, or past what a path can hold), and for a box with no width or no height. **The box is that of what the outline
/// draws, a curve's by its extremes and not by its control points**: a program that reads the file puts the box of the path itself at the shape's corner, so that a wider view box would
/// move the shape.
pub(crate) fn placed(route: &[Seg], closed: bool, height: f64) -> Option<Placed> {
    if route.len() < 2 || !matches!(route.first(), Some(Seg::Move(_))) {
        return None;
    }
    // Every point in order, the control points of a curve among them.
    let mut points: Vec<(i64, i64)> = Vec::new();
    points.try_reserve(route.len().saturating_mul(3)).ok()?;
    let mut path = closed;
    let steps = crate::paper::steps_in_a_hundredth();
    let fine = f64::from(steps);
    let whole = |p: (f64, f64)| hundredths((p.0 * fine, p.1 * fine), height * fine);
    for (i, seg) in route.iter().enumerate() {
        match *seg {
            // A move with no line after it draws nothing, and no outline has one.
            Seg::Move(_) if matches!(route.get(i + 1), None | Some(Seg::Move(_))) => return None,
            Seg::Move(p) => {
                // A polyline is one line; a path has as many as it has moves.
                path |= i > 0;
                points.push(whole(p)?);
            }
            Seg::Line(p) => points.push(whole(p)?),
            Seg::Curve(a, b, p) => {
                path = true;
                for q in [a, b, p] {
                    points.push(whole(q)?);
                }
            }
        }
    }
    let (lo, hi) = drawn_box(route, &points)?;
    let (width, box_height) = (hi.0.checked_sub(lo.0)?, hi.1.checked_sub(lo.1)?);
    if width <= 0 || box_height <= 0 {
        return None;
    }
    // Each point from the corner of the box.
    let mut next = points.iter().map(|p| Some((p.0.checked_sub(lo.0)?, p.1.checked_sub(lo.1)?)));
    let mut data = String::new();
    if path {
        for seg in route {
            let mut take = || next.next().flatten();
            match seg {
                Seg::Move(_) => {
                    let p = take()?;
                    data.push_str(&format!("{}M {} {}", if data.is_empty() { "" } else { " " }, p.0, p.1));
                }
                Seg::Line(_) => {
                    let p = take()?;
                    data.push_str(&format!(" L {} {}", p.0, p.1));
                }
                Seg::Curve(..) => {
                    let (a, b, p) = (take()?, take()?, take()?);
                    data.push_str(&format!(" C {} {} {} {} {} {}", a.0, a.1, b.0, b.1, p.0, p.1));
                }
            }
        }
        if closed {
            data.push_str(" Z");
        }
    } else {
        for item in next {
            let p = item?;
            if !data.is_empty() {
                data.push(' ');
            }
            data.push_str(&format!("{},{}", p.0, p.1));
        }
    }
    let runs = route.iter().filter(|seg| matches!(seg, Seg::Move(_))).count();
    Some(Placed { steps, left: lo.0, top: lo.1, width, height: box_height, data, view_box: format!("0 0 {width} {box_height}"), path, runs })
}

/// The least box of whole numbers that holds what `route` draws through `points`, its points in order as the data has them, control points among them: the upper left and the lower right corner.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "a placed coordinate is checked against MOST_PATH_NUMBER (1e12), exact in f64, and the box lies within the points"
)]
fn drawn_box(route: &[Seg], points: &[(i64, i64)]) -> Option<((i64, i64), (i64, i64))> {
    let mut next = points.iter().map(|p| Point::new(p.0 as f64, p.1 as f64));
    let mut at = next.next()?;
    let mut around = Rect::from_points(at, at);
    for seg in route.iter().skip(1) {
        around = match seg {
            Seg::Move(_) | Seg::Line(_) => {
                at = next.next()?;
                around.union_pt(at)
            }
            Seg::Curve(..) => {
                let curve = CubicBez::new(at, next.next()?, next.next()?, next.next()?);
                at = curve.p3;
                around.union(curve.bounding_box())
            }
        };
    }
    // (A millionth of a step inward first, so that the rounding in an extreme's own arithmetic widens nothing.)
    let (left, top) = ((around.x0 + 1e-6).floor(), (around.y0 + 1e-6).floor());
    let (right, bottom) = ((around.x1 - 1e-6).ceil(), (around.y1 - 1e-6).ceil());
    Some(((left as i64, top as i64), (right as i64, bottom as i64)))
}

/// The box of what `route` draws, a curve's by its extremes and not by its control points (the box of the element written for it), in the route's own units: `[left, bottom, right, top]` (the least and
/// the greatest of each coordinate), or `None` for a route with no point, one that begins with a curve, and one that holds a point that is no number.
pub(crate) fn extent(route: &[Seg]) -> Option<[f64; 4]> {
    let finite = |(x, y): (f64, f64)| (x.is_finite() && y.is_finite()).then(|| Point::new(x, y));
    let (mut at, mut found): (Option<Point>, Option<Rect>) = (None, None);
    for seg in route {
        let drawn = match *seg {
            Seg::Move(p) | Seg::Line(p) => {
                let end = finite(p)?;
                at = Some(end);
                Rect::from_points(end, end)
            }
            Seg::Curve(a, b, p) => {
                let curve = CubicBez::new(at?, finite(a)?, finite(b)?, finite(p)?);
                at = Some(curve.p3);
                curve.bounding_box()
            }
        };
        found = Some(found.map_or(drawn, |found| found.union(drawn)));
    }
    found.map(|around| [around.x0, around.y0, around.x1, around.y1])
}

/// The end of each segment of `route`: the point a move or a line goes to, and the one a curve ends at.
pub(crate) fn ends_of(route: &[Seg]) -> Vec<(f64, f64)> {
    route
        .iter()
        .map(|seg| match seg {
            Seg::Move(p) | Seg::Line(p) | Seg::Curve(_, _, p) => *p,
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/poly/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/write/splice/shapes/poly/kani_proofs.rs"]
mod kani_proofs;
