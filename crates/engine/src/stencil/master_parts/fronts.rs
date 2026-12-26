//! **A part in front hides the edges of the part behind it**: [`hide`] takes out of the outline of a built-in master's part that lies behind another the piece that the other covers. A shape paints its fills
//! first and all its lines after them, so the edge of a card that lies behind would run through the card in front.
//!
//! The table `fronts/order.tsv` names each master, the part that draws its figure (`-` for the shape itself, else a member's name) and the `Geometry` sections of its parts, **from back to front**: each hides
//! what lies under it of those before it. A word `Outline.1` is the section 1 of another part, which has the same box. Parts with a comma
//! between them, as the faces of one block, hide nothing of each other.
//!
//! A section of which nothing is hidden stays as it is. Another holds what is seen of its outline and no more, in shares of the box, so a shape stays one shape, with its size, points, handles, menu and
//! theme. **An edge that two parts share is drawn by the one in front alone**: drawn twice, the dashes of one line fill the gaps of the other.
//!
//! **The body of such a figure goes once round all its parts** (`solid/bodies.tsv`), in a section of its own. The outlines are lines alone, for a cut one encloses nothing. And where two fills meet under a line
//! that is hidden now, a hair of the paper or of a shadow would show between them.
//!
//! **A cut outline takes no line ends.** It is an open path, and each open path has its two marks: an arrowhead that a person gives the shape would stand at every cut, where a whole outline shows
//! none. So the shape holds its two ends at 0 by a `GUARD`, and a format passes them over (`crates/engine/src/formatting/shape_cells.rs`).

use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Shape};
use kurbo::{BezPath, ParamCurve, ParamCurveNearest, PathEl, PathSeg, Point, Shape as _, Vec2};

use super::solid::{number, part_of, section_at};
use crate::stencil::families::tables::family_general::figure::share_of_side;
use crate::stencil::maths::SameMaths;
use crate::stencil::{MasterSpec, plain, put, row};

/// The table: a line for each figure, its columns parted by tabs, in the order of the masters' ids.
const ORDER: &str = include_str!("fronts/order.tsv");

/// How near the edge of a part, in shares of the box, a place lies on it.
const EDGE: f64 = 1.0e-7;

/// How near an ellipse is followed by curves, in shares of the box.
const NEAR: f64 = 1.0e-5;

/// How far inside a side its two ends are asked, as a share of the side.
const BESIDE_AN_END: f64 = 1.0e-4;

/// How many straight lines stand for a curve where it is asked what lies inside it: they run within a millionth of the box of a quarter of the widest oval.
const LINES: u32 = 512;

/// The most arcs of an oval: enough for one as wide as sixty boxes.
const MOST_ARCS: u32 = 14;

/// The places along a side at which it is asked whether it is hidden. A shorter piece than one of these steps is not found.
const STEPS: u32 = 128;

/// How often the step between a seen place and a hidden one is halved.
const HALVINGS: usize = 40;

/// A line of the table.
#[derive(Clone, Copy, Debug)]
struct Figure {
    master: &'static str,
    part: &'static str,
    order: &'static str,
}

/// One of the parts of a figure: the shape that draws it, by its name, the section, and the runs of its outline in shares of the box.
struct Layer {
    /// Its place from back to front, which the parts with a comma between them share.
    rank: usize,
    part: &'static str,
    section: u32,
    runs: Vec<BezPath>,
}

/// Hides the edges behind the front parts of the figures that the table names for `spec` on its built `shape`. Whether it has any.
pub(super) fn hide(spec: &MasterSpec, shape: &mut Shape) -> bool {
    let mut any = false;
    for figure in figures().filter(|figure| figure.master == spec.id) {
        any = true;
        let Some(layers) = layers_of(figure, shape) else {
            log::warn!("the master {} has no outline for each word of {:?}", spec.id, figure.order);
            continue;
        };
        for layer in &layers {
            if let Some(seen) = seen_of(&layer.runs, in_front_of(&layers, layer))
                && let Some(host) = part_of(shape, layer.part)
            {
                cut(&seen, layer.section, host);
            }
        }
    }
    any
}

/// The lines of the table.
fn figures() -> impl Iterator<Item = Figure> {
    ORDER.lines().filter(|line| !line.starts_with('#')).filter_map(|line| {
        let mut columns = line.split('\t');
        Some(Figure { master: columns.next()?, part: columns.next()?, order: columns.next()? })
    })
}

/// The parts that the words of `figure` name on `shape`, from back to front; `None` where one is missing.
fn layers_of(figure: Figure, shape: &mut Shape) -> Option<Vec<Layer>> {
    let layer = |(rank, word): (usize, &'static str)| {
        let (part, section) = word.split_once('.').unwrap_or((figure.part, word));
        let section = section.parse().ok()?;
        let runs = outline(section_at(&part_of(shape, part)?.sheet, section)?)?;
        Some(Layer { rank, part, section, runs })
    };
    let words = figure.order.split_whitespace().enumerate();
    words.flat_map(|(rank, word)| word.split(',').map(move |word| (rank, word))).map(layer).collect()
}

/// Those of `layers`, which go from back to front, that lie in front of `layer`.
fn in_front_of<'a>(layers: &'a [Layer], layer: &Layer) -> &'a [Layer] {
    layers.get(layers.partition_point(|other| other.rank <= layer.rank)..).unwrap_or_default()
}

/// The runs of the outline that `section` draws, in shares of the box; `None` for one with a row that says no share.
fn outline(section: &Section) -> Option<Vec<BezPath>> {
    let mut runs: Vec<BezPath> = Vec::new();
    for held in section.rows.iter() {
        let kind = held.row_type.as_deref()?;
        let to = place(held, "X", "Y")?;
        match kind {
            "MoveTo" | "RelMoveTo" => runs.push(BezPath::from_vec(vec![PathEl::MoveTo(to)])),
            "LineTo" | "RelLineTo" => runs.last_mut()?.line_to(to),
            "RelCubBezTo" => runs.last_mut()?.curve_to(place(held, "A", "B")?, place(held, "C", "D")?, to),
            "Ellipse" => {
                let (right, top) = (place(held, "A", "B")?, place(held, "C", "D")?);
                runs.push(oval(to, Vec2::new((right.x - to.x).abs(), (top.y - to.y).abs())));
            }
            _ => return None,
        }
    }
    Some(runs)
}

/// The oval round `centre` with the half axes `half`, in the arcs that `kurbo` makes of an ellipse followed as near as [`NEAR`]: they begin at the end of the longer axis, and their error falls with the
/// sixth power of their count. `kurbo` asks the system's maths library for them, and the numbers of a stencil never come from there (`stencil::maths`).
fn oval(centre: Point, half: Vec2) -> BezPath {
    let is_fine = |count: &u32| f64::from(count.saturating_pow(6)) * NEAR >= 1.1163 * half.x.max(half.y);
    let count = (4..MOST_ARCS).find(is_fine).unwrap_or(MOST_ARCS);
    let start = if half.x < half.y { FRAC_PI_2 } else { 0.0 };
    let step = TAU / f64::from(count);
    let arm = 4.0 / 3.0 * (step / 4.0).same_tan();
    // The place at the end of `arcs` arcs, and the way from it to the next control point.
    let end = |arcs: u32| {
        let (sine, cosine) = (start + f64::from(arcs) * step).same_sin_cos();
        (centre + Vec2::new(half.x * cosine, half.y * sine), Vec2::new(-half.x * sine, half.y * cosine) * arm)
    };
    let (mut from, mut way) = end(0);
    let mut path = BezPath::from_vec(vec![PathEl::MoveTo(from)]);
    for arcs in 1..=count {
        let (to, on) = end(arcs);
        path.curve_to(from + way, to - on, to);
        (from, way) = (to, on);
    }
    path
}

/// The place that the cells `x` and `y` of `held` say, in shares of the box.
fn place(held: &Row, x: &str, y: &str) -> Option<Point> {
    let shares = held.row_type.as_deref().is_some_and(|kind| kind.starts_with("Rel"));
    let along = |name: &str, side: &str| {
        let value = number(&held.cells, name);
        match held.cells.get(name)?.formula.text() {
            Some(text) => share_of_side(text, side),
            None => value.filter(|value| shares || *value == 0.0),
        }
    };
    Some(Point::new(along(x, "Width")?, along(y, "Height")?))
}

/// What is seen of `back` under the parts `fronts`, a run for each piece; `None` where nothing of it is hidden.
fn seen_of(back: &[BezPath], fronts: &[Layer]) -> Option<Vec<Vec<PathSeg>>> {
    let covers = |front: &BezPath, at: Point| front.contains(at) || front.segments().any(|side| side.nearest(at, EDGE).distance_sq <= EDGE * EDGE);
    let fronts: Vec<BezPath> = fronts.iter().flat_map(|front| &front.runs).map(straight).collect();
    let is_seen = |at: Point| !fronts.iter().any(|front| covers(front, at));
    let mut seen: Vec<Vec<PathSeg>> = Vec::new();
    let mut hidden = false;
    for run in back {
        let first = seen.len();
        // Whether the last piece ends where the next side begins.
        let mut goes_on = false;
        for side in run.segments() {
            let shown = seen_along(&side, is_seen);
            hidden |= !matches!(shown.as_slice(), [(from, to)] if *from == 0.0 && *to == 1.0);
            let ends_seen = shown.last().is_some_and(|(_, to)| *to == 1.0);
            for (from, to) in shown {
                let piece = side.subsegment(from..to);
                match seen.last_mut() {
                    Some(last) if goes_on && from == 0.0 => last.push(piece),
                    _ => seen.push(vec![piece]),
                }
            }
            goes_on = ends_seen;
        }
        join_ends(&mut seen, first);
    }
    hidden.then_some(seen)
}

/// `run` as straight lines. To say what lies inside a curve, `kurbo` solves a cubic equation for each arc. The first coefficient of an arc that is the same from both ends, as the lowest one of an oval, is
/// the noise of a rounding, and the answer comes in coarse steps: a cut ended beside the edge of the oval in front and not on it. The lines stand at even steps, for `kurbo::flatten` asks the system's
/// maths library how many it takes.
fn straight(run: &BezPath) -> BezPath {
    let mut lines = BezPath::new();
    for side in run.segments() {
        if lines.elements().is_empty() {
            lines.move_to(side.start());
        }
        match side {
            PathSeg::Line(line) => lines.line_to(line.p1),
            curve => (1..=LINES).for_each(|line| lines.line_to(curve.eval(f64::from(line) / f64::from(LINES)))),
        }
    }
    lines
}

/// Makes one run of the last piece of a closed outline and the first one, `first` in `seen`, where the outline begins in what is seen of it.
fn join_ends(seen: &mut Vec<Vec<PathSeg>>, first: usize) {
    let start = seen.get(first).and_then(|run| run.first()).map(ParamCurve::start);
    let end = seen.last().and_then(|run| run.last()).map(ParamCurve::end);
    if seen.len() > first.saturating_add(1) && start.zip(end).is_some_and(|(start, end)| start.distance(end) < EDGE) {
        let mut whole = seen.pop().unwrap_or_default();
        if let Some(run) = seen.get_mut(first) {
            whole.append(run);
            *run = whole;
        }
    }
}

/// The pieces of `side` that are seen, from 0 to 1 along it.
fn seen_along(side: &PathSeg, is_seen: impl Fn(Point) -> bool) -> Vec<(f64, f64)> {
    let mut pieces: Vec<(f64, f64)> = Vec::new();
    let mut before: Option<(f64, bool)> = None;
    for step in 0..=STEPS {
        // The two ends are asked a little inside the side: the end itself often stands on the edge of another part.
        let at = (f64::from(step) / f64::from(STEPS)).clamp(BESIDE_AN_END, 1.0 - BESIDE_AN_END);
        let seen = is_seen(side.eval(at));
        let turn = match before {
            None => 0.0,
            Some((_, was)) if was == seen => {
                before = Some((at, seen));
                continue;
            }
            Some((last, was)) => turn_between(last, at, |t| is_seen(side.eval(t)) == was),
        };
        if seen {
            pieces.push((turn, 1.0));
        } else if let Some(piece) = pieces.last_mut() {
            piece.1 = turn;
        }
        before = Some((at, seen));
    }
    pieces
}

/// Where between `from`, which is `alike`, and `to`, which is not, the likeness ends.
fn turn_between(from: f64, to: f64, alike: impl Fn(f64) -> bool) -> f64 {
    let (mut from, mut to) = (from, to);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(from, to);
        if alike(middle) { from = middle } else { to = middle }
    }
    to
}

/// Leaves the runs `seen` of the outline that the section `behind` of `host` draws.
fn cut(seen: &[Vec<PathSeg>], behind: u32, host: &mut Shape) {
    let sheet = Arc::make_mut(&mut host.sheet);
    for held in sheet.sections.iter_mut().filter(|held| held.name.as_str() == "Geometry" && held.ix == Some(behind)) {
        let section = Arc::make_mut(held);
        section.rows = seen.iter().flat_map(|run| rows_of(run)).zip(1_u32..).map(|(row, ix)| Arc::new(Row { ix: Some(ix), ..row })).collect();
        // The body is a section of its own.
        put(&mut section.cells, "NoFill", plain(1.0));
        if seen.is_empty() {
            put(&mut section.cells, "NoShow", plain(1.0));
        }
    }
    for end in ["BeginArrow", "EndArrow"] {
        put(&mut sheet.cells, end, Cell::with_formula("GUARD(0)", None));
    }
}

/// The rows of one run, in shares of the box.
fn rows_of(run: &[PathSeg]) -> Vec<Row> {
    // A cut stands on an edge whose shares have few places: the rest of its digits is noise of the search.
    let share = |n: f64| plain((n * 1.0e6).round() / 1.0e6);
    let made = |kind: &str, places: &[(&'static str, f64)]| {
        Arc::unwrap_or_clone(row(0, Some(kind), places.iter().map(|(name, n)| (*name, share(*n))).collect()))
    };
    let start = run.first().map(|side| made("RelMoveTo", &[("X", side.start().x), ("Y", side.start().y)]));
    let sides = run.iter().map(|side| match side {
        PathSeg::Line(line) => made("RelLineTo", &[("X", line.p1.x), ("Y", line.p1.y)]),
        curve => {
            let curve = curve.to_cubic();
            let (to, a, b) = (curve.p3, curve.p1, curve.p2);
            made("RelCubBezTo", &[("X", to.x), ("Y", to.y), ("A", a.x), ("B", a.y), ("C", b.x), ("D", b.y)])
        }
    });
    start.into_iter().chain(sides).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/master_parts/fronts/tests.rs"]
mod tests;
