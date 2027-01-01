//! Line ends.
//!
//! **The marks.** The specification gives each number's kind, its size class and a box (how far back from the vertex it reaches, how wide it
//! spreads, where the shaft stops); for 38 of the numbers the outline is DiaCraft's own (and the asset rules of `AGENTS.md`). All 45 boxes are measured.
//! Each mark is drawn from plain pieces (a triangle, an open head, a disc, a bar) as shapes it, in those
//! boxes, so the canvas and a saved `.odg` draw the same shape in the same box. The outlines of 5, 6, 7, 8, 17, 18 and 19 are arcs
//! of circles, drawn as measured on a drawing of our own by the owner's ruling, and are `diacraft-geom`'s ([`diacraft_geom::line_end_outline`]).
//! A mark's unit `S` is a base for its size class ([`SIZE_BASE`]) plus the line's weight, on paper and not scaled by the drawing.
//! A solid part is filled in the line's colour, a hollow one is an outline of one line weight ([`Ends::hollow`]), and an open mark
//! has no closed part. [`plan`] places the marks and cuts the shaft, along the curve where the line ends in one ([`aim`]); a custom end (254,
//! `custom_end.rs`) comes to it as a [`CustomEnd`].

mod aim;
mod art;
mod end_part;
mod form;
mod seat;
mod stretch;
mod tips;

pub use art::Art;
pub use form::Form;

use diacraft_doc::line_end_sizes::BASES_PT;
use diacraft_geom::{LineEndOutline, line_end_outline};
pub(crate) use end_part::EndPart;
use kurbo::{Affine, BezPath, ParamCurve, PathEl, PathSeg, Point, Shape as _, Vec2};
use seat::{seat, seat_custom};
use stretch::{cut_shaft, push_line};
pub(super) use stretch::{lines, segments};
pub(crate) use tips::Tips;

/// Base of each size class in paper inches: 1.44, 1.8, 2.52, 3.24, 3.96 and 9 points. A class outside 0 to 6 is drawn as class 2.
const SIZE_BASE: [f64; 6] = [BASES_PT[0] / 72.0, BASES_PT[1] / 72.0, BASES_PT[2] / 72.0, BASES_PT[3] / 72.0, BASES_PT[4] / 72.0, BASES_PT[5] / 72.0];

/// Base of class 6: 18 points, twice class 5's. No source measures a class 6; the rule is DiaCraft's own.
const COLOSSAL_BASE: f64 = BASES_PT[6] / 72.0;

/// The shortest vector that has a direction: a segment whose every control point lies within this of its start has none.
const NO_LENGTH: f64 = 1.0e-12;

/// How a closed form is painted: filled in the line's colour, or an outline of one line weight with nothing inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    /// Filled in the line's colour.
    Solid,
    /// An outline with nothing inside.
    Ring,
}

/// A piece of a mark.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    /// A closed form, painted solid (filled) or as a ring (outlined).
    Closed(Form, Paint),
    /// Open strokes.
    Open(Vec<(f64, f64)>),
    /// An open stroke of straight sides and arcs of circles (7).
    Bent(LineEndOutline),
}

/// A custom end, drawn and sized: the master's drawing in paper inches with **its pin on the origin and its x axis along the way the end points**, so that it is put
/// on a line's end by one transform. The sections that paint a fill are one ring to be filled by the odd-crossings rule, the sections that paint an outline are strokes of the line's weight.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CustomEnd {
    pub fill: BezPath,
    pub strokes: BezPath,
    /// The shapes of a DiaCraft line end (`custom_end.rs`), each with its own width and colours; empty for any other master.
    pub parts: Vec<EndPart>,
    /// The end keeps the page's orientation (`PatternFlags` 256) and does not trim the line.
    pub upright: bool,
    /// How far behind the pin the shaft is cut, in paper inches: where the drawing's back is for an end that turns with the line, and 0 for an upright one.
    pub trim: f64,
}

/// What the line ends add to a stroke.
pub(crate) struct Ends {
    /// The stroke path with each shaft shortened.
    pub shaft: BezPath,
    /// The solid pieces, to be filled.
    pub fill: BezPath,
    /// The strokes: open pieces and the outlines of hollow ones, to be stroked at the line weight.
    pub strokes: BezPath,
    /// The closed parts of the hollow pieces, one path each (paper inches), the same outlines as in [`Ends::strokes`]: the frame paints the shape's fill in each, its colour,
    /// transparency, pattern or gradient, before the outline is stroked. A shape with no fill leaves the inside transparent.
    /// Never more than two for a mark (34, 38 and 40 have two closed parts). A custom end has none.
    pub hollow: Vec<BezPath>,
    /// The sections of a custom end that are filled, to be filled by the odd-crossings rule as a shape's fill is (a hole in a section stays a hole).
    pub fill_even_odd: BezPath,
    /// The shapes of DiaCraft line ends, placed, to be drawn one after the other after the rest.
    pub parts: Vec<EndPart>,
}

/// What [`plan`] made of a stroke's path.
pub(crate) struct Plan {
    /// The stroke with its marks, or `None` when no path got a mark and the stroke is drawn as it was.
    pub ends: Option<Ends>,
    /// How many open paths had no direction anywhere (every segment of no length), so that no mark could be turned to face one. Their
    /// stroke is unchanged and they got no marks.
    pub directionless: usize,
}

/// The two ends of the line in `begin`/`end` numbers and size classes.
pub(crate) struct Request {
    pub begin: i64,
    pub end: i64,
    pub begin_size: i64,
    pub end_size: i64,
    /// The line's weight in paper inches.
    pub weight: f64,
    /// Whether the line is see-through (the shaft stops exactly at the back then).
    pub see_through: bool,
    /// A custom end drawn in place of the number at the begin or the end (`begin` or `end` is then 0).
    pub begin_custom: Option<CustomEnd>,
    pub end_custom: Option<CustomEnd>,
    /// Where the marks may sit; `None` for both ends of every open line.
    pub tips: Option<Tips>,
}

/// The two ends of an open path: the vertex and the direction pointing back along the path from it.
pub(super) struct OpenEnds {
    begin: Point,
    begin_back: Vec2,
    end: Point,
    end_back: Vec2,
}

/// What kind of path a subpath is, for its line ends.
pub(super) enum Course {
    /// It starts and ends at different points, and has a direction at both: the marks go on its two ends.
    Open(OpenEnds),
    /// It comes back to where it began: no marks.
    Closed,
    /// Every segment has no length, so there is no direction anywhere to turn a mark by.
    Directionless,
}

/// How far behind its tip the figures of one of DiaCraft's line ends reach, in line widths, without the width of a stroke; the line stops there.
pub fn line_end_trim(id: &str) -> Option<f64> {
    Some(match id {
        "reed-spear" => 12.0,
        "silt-delta" => 7.0,
        "gull-fork" => 6.8785,
        "barbed-tern" => 11.0,
        "mica-seed" => 13.0,
        "kelp-eye" => 11.5,
        "salt-pearl" => 8.0,
        "tide-halo" => 8.25,
        "folio-stop" => 8.0,
        "reed-window" => 8.0,
        "pier-gate" => 7.0,
        "firth-crowfoot" => 12.625,
        "quill-barb" => 8.298,
        "low-skeg" => 9.5,
        "needle-twin" => 10.0,
        "mooring-pin" => 10.5,
        "xylem-cross" => 6.989,
        "anchor-tee" => 1.5,
        "shell-crescent" => 7.0,
        "slip-hook" => 7.125,
        "lentil-pair" => 13.5,
        "cove-socket" => 5.875,
        "bracken-fan" => 12.0,
        "salt-lantern" => 10.5,
        "stair-beak" => 11.0,
        "twill-knot" => 14.5,
        "harbor-cleat" => 4.5,
        "pebble-nest" => 9.375,
        "furled-sail" => 7.5,
        "cutwater-tip" => 11.0,
        _ => return None,
    })
}

fn solid(form: Form) -> Piece {
    Piece::Closed(form, Paint::Solid)
}

fn ring(form: Form) -> Piece {
    Piece::Closed(form, Paint::Ring)
}

fn triangle(len: f64) -> Form {
    Form::Poly(vec![(0.0, 0.0), (len, 1.0), (len, -1.0)])
}

fn open_head(from: f64, len: f64) -> Piece {
    Piece::Open(vec![(from + len, 1.0), (from, 0.0), (from + len, -1.0)])
}

fn bar(x: f64) -> Piece {
    Piece::Open(vec![(x, 0.75), (x, -0.75)])
}

/// The shaft run along the axis from the vertex to `to`, where the line of a mark must show between its parts (the `spine`).
fn spine(to: f64) -> Piece {
    Piece::Open(vec![(0.0, 0.0), (to, 0.0)])
}

fn fork() -> Piece {
    Piece::Open(vec![(0.0, 0.75), (1.5, 0.0), (0.0, -0.75)])
}

fn diamond(from: f64) -> Form {
    Form::Poly(vec![(from, 0.0), (from + 2.25, 1.12), (from + 4.5, 0.0), (from + 2.25, -1.12)])
}

fn disc(x: f64) -> Form {
    Form::Disc(x, 0.75)
}

/// The art of a number: the pieces in the boxes of the table, and where the shaft stops.
fn art(number: i64) -> Option<Art> {
    let make = |pieces: Vec<Piece>, stop: f64| Some(Art { pieces, stop });
    // A disc at the tip, solid or hollow, with these crossbars behind it (31 to 33 hollow, 35 to 37 solid and a tenth larger).
    let disc_and_bars = |number: i64, bars: &[f64]| {
        let first = if number < 35 { ring(disc(0.75)) } else { solid(Form::Disc(0.75, 0.825)) };
        make(std::iter::once(first).chain(bars.iter().map(|x| bar(*x))).collect(), 1.5)
    };
    // A mark with arcs: the outline is the geometry's, here is how it is painted.
    let arcs = |paint: fn(LineEndOutline) -> Piece, stop: f64| line_end_outline(number).and_then(|outline| make(vec![paint(outline)], stop));
    let solid_arcs: fn(LineEndOutline) -> Piece = |outline| solid(Form::Outline(outline));
    let ring_arcs: fn(LineEndOutline) -> Piece = |outline| ring(Form::Outline(outline));
    match number {
        1 => make(vec![open_head(0.0, 1.0)], 0.0),
        2 => make(vec![solid(triangle(1.0))], 0.8),
        3 => make(vec![open_head(0.0, 2.0)], 0.0),
        4 => make(vec![solid(triangle(2.0))], 1.75),
        5 => arcs(solid_arcs, 1.514),
        6 => arcs(solid_arcs, 1.986),
        7 => arcs(Piece::Bent, 0.0),
        8 => arcs(solid_arcs, 1.55),
        9 => make(vec![Piece::Open(vec![(-1.0, -1.0), (1.0, 1.0)])], 0.0),
        10 => make(vec![solid(disc(0.0))], 0.0),
        11 => make(vec![solid(Form::Square(0.0, 0.75))], 0.0),
        12 => make(vec![open_head(0.0, 3.0)], 0.0),
        13 => make(vec![solid(triangle(3.0))], 2.75),
        14 => make(vec![ring(triangle(3.0))], 3.0),
        15 => make(vec![ring(triangle(1.0))], 1.0),
        16 => make(vec![ring(triangle(2.0))], 2.0),
        17 => arcs(ring_arcs, 1.764),
        18 => arcs(ring_arcs, 2.236),
        19 => arcs(ring_arcs, 1.8),
        20 => make(vec![ring(disc(0.0))], 0.75),
        21 => make(vec![ring(Form::Square(0.0, 0.75))], 0.75),
        22 => make(vec![ring(diamond(0.0))], 4.35),
        23 => make(vec![Piece::Open(vec![(1.0, 1.0), (3.0, -1.0)])], 0.0),
        24 => make(vec![bar(1.5)], 0.0),
        25 => make(vec![bar(1.5), bar(2.25)], 0.0),
        26 => make(vec![bar(1.5), bar(2.25), bar(3.0)], 0.0),
        27 => make(vec![fork()], 0.0),
        28 => make(vec![fork(), bar(2.25)], 0.0),
        29 => make(vec![fork(), spine(1.5), ring(disc(2.25))], 3.0),
        30 => make(vec![bar(0.75), spine(1.5), ring(disc(2.25))], 3.0),
        31 | 35 => disc_and_bars(number, &[2.25]),
        32 | 36 => disc_and_bars(number, &[2.25, 3.0]),
        33 | 37 => disc_and_bars(number, &[2.25, 3.0, 3.75]),
        34 => make(vec![ring(disc(0.75)), ring(diamond(1.5))], 5.85),
        38 => make(vec![solid(disc(0.75)), ring(diamond(1.5))], 5.85),
        39 | 40 => {
            let (first, second) = (triangle(2.0), Form::Poly(vec![(2.0, 0.0), (4.0, 1.0), (4.0, -1.0)]));
            let paint = |form: Form| if number == 40 { ring(form) } else { solid(form) };
            make(vec![paint(first), paint(second)], if number == 40 { 4.0 } else { 3.75 })
        }
        41 => make(vec![ring(disc(0.75))], 1.5),
        42 => make(vec![solid(disc(0.75))], 0.75),
        43 => make(vec![open_head(0.0, 2.0), open_head(2.0, 2.0)], 0.0),
        44 => make(vec![open_head(0.0, 2.0), bar(3.0)], 0.0),
        45 => make(vec![open_head(0.0, 2.0), open_head(2.0, 2.0), bar(5.0)], 0.0),
        _ => None,
    }
}

/// The pieces of line end `number` and where the shaft stops, as the page draws them; `None` for a number that is not 1 to 45. A tile and a menu
/// picture draw from it, so they cannot differ from the page.
pub fn line_end_art(number: i64) -> Option<Art> {
    art(number)
}

/// Whether a mark is drawn for a number (1 to 45): the art there is, so the same table says what is drawn and what the frame reports on.
pub(crate) fn is_drawn(number: i64) -> bool {
    art(number).is_some()
}

/// The size class a mark is drawn at: two classes larger, up to the largest, on a line drawn by hand; as the cell holds it otherwise.
pub(crate) fn drawn_size(size: i64, by_hand: bool) -> i64 {
    if !by_hand {
        return size;
    }
    let held = if size_is_standin(size) { 2 } else { size };
    (held + 2).min(6)
}

/// Whether a size class is outside 0 to 6, so that it is drawn as class 2.
pub(crate) fn size_is_standin(size: i64) -> bool {
    !(0..=6).contains(&size)
}

/// The unit `S` of a size class and a weight, in paper inches. A class outside 0 to 6 reads as 2.
fn unit(size: i64, weight: f64) -> f64 {
    let base = match size {
        0..=5 => SIZE_BASE.get(usize::try_from(size).unwrap_or(2)).copied().unwrap_or(SIZE_BASE[2]),
        6 => COLOSSAL_BASE,
        _ => SIZE_BASE[2],
    };
    base + weight.max(0.0)
}

/// How far in from its vertex the mark of line end `number` reaches along the line, in paper inches, at size class `size` on a line of weight `weight`: 0 for a number that draws none.
pub fn line_end_reach(number: i64, size: i64, weight: f64) -> f64 {
    let back = |piece: &Piece| match piece {
        Piece::Closed(form, _) => form.back(),
        Piece::Open(points) => points.iter().map(|p| p.0).fold(0.0, f64::max),
        Piece::Bent(outline) => outline.path().bounding_box().x1,
    };
    art(number).map_or(0.0, |art| art.pieces.iter().map(back).fold(0.0, f64::max) * unit(size, weight))
}

/// The share of the line's weight that a custom end's alignment box is tall at size class `size` (the project rule for the classes other than Medium): the unit `S` at that
/// class over the unit at Medium (class 2), both at `weight`, so it is 1 at Medium. A class outside 0 to 6 is read as 2.
pub(crate) fn box_share(size: i64, weight: f64) -> f64 {
    let medium = unit(2, weight);
    if medium > 0.0 { unit(size, weight) / medium } else { 1.0 }
}

/// Plans the line ends of `path`, which is in paper inches.
///
/// - **Which paths.** Each open path has its two ends, and a closed path has none. A vertex that repeats at an end is
///   still the end: the mark sits on it, turned along the nearest segment that has a direction. With `jump_gaps` the pieces a jump's gap
///   leaves are one path (`stretch.rs`).
/// - **Where.** The tip is on the end vertex and the body lies back along the path; a disc or a square sits centred on the vertex.
///   Nothing is drawn past the tip.
/// - **The shaft** stops where the table says, and 0.1 `S` nearer the vertex under an opaque mark whose rearmost closed part is solid;
///   a mark whose stop is at the vertex leaves it running on. Each end looks at its own part of the line alone, up to its first corner, and
///   cuts nothing where that part is no longer than its stop; two ends on one part may pass one another's stops ([`cut_shaft`]).
/// - **A curve at an end** turns a mark with a stop to the point of the line that lies as far from the tip as that stop, and the line is cut
///   by the same measure, in a straight line from the tip ([`aim`]).
/// - **A custom end** has its pin put on the end vertex and is turned to point out of the line there, on a curve along the chord to where the line
///   stops, or left upright; one that turns cuts the shaft at the back edge of its box. A numbered end on the same path is drawn as
///   without it.
pub(crate) fn plan(path: &BezPath, request: &Request, jump_gaps: bool) -> Plan {
    lay(path, request, jump_gaps, false)
}

/// [`plan`] for a drawing of an OpenDocument file: each end cuts back along the whole path, and a mark points from the place the cut reaches to
/// its tip.
pub(crate) fn plan_along_the_path(path: &BezPath, request: &Request, jump_gaps: bool) -> Plan {
    lay(path, request, jump_gaps, true)
}

fn lay(path: &BezPath, request: &Request, jump_gaps: bool, along_the_path: bool) -> Plan {
    let (end_art, begin_art) = (art(request.end), art(request.begin));
    let (end_custom, begin_custom) = (request.end_custom.as_ref(), request.begin_custom.as_ref());
    if end_art.is_none() && begin_art.is_none() && end_custom.is_none() && begin_custom.is_none() {
        return Plan { ends: None, directionless: 0 };
    }
    let mut out = Ends {
        shaft: BezPath::new(),
        fill: BezPath::new(),
        strokes: BezPath::new(),
        hollow: Vec::new(),
        fill_even_odd: BezPath::new(),
        parts: Vec::new(),
    };
    let (mut any, mut directionless) = (false, 0usize);
    for line in lines(path, jump_gaps) {
        let open = match classify(&segments(&line)) {
            Course::Open(open) => open,
            Course::Closed => {
                // A closed path has no ends: its stroke is as it was.
                push_line(&mut out.shaft, &line);
                continue;
            }
            Course::Directionless => {
                // Puts a mark on the first and the last vertex, turned along the path; with no segment of any length there is no
                // along. The stroke is as it was, and the frame is told.
                directionless = directionless.saturating_add(1);
                push_line(&mut out.shaft, &line);
                continue;
            }
        };
        let (at_begin, at_end) = request.tips.as_ref().map_or((true, true), |t| (t.begins_at(open.begin), t.ends_at(open.end)));
        // Both marks are aimed by the line as it is, before either end of it is cut.
        let end_mark = end_art.as_ref().filter(|_| at_end).map(|art| seat(art, &line, false, open.end_back, request, along_the_path));
        let begin_mark = begin_art.as_ref().filter(|_| at_begin).map(|art| seat(art, &line, true, open.begin_back, request, along_the_path));
        // The art for each end, and the distance from the tip that its shaft stops at.
        let (mut end_stop, mut begin_stop) = (0.0, 0.0);
        if let Some(custom) = end_custom.filter(|_| at_end) {
            any = true;
            let (back, cut) = seat_custom(custom, &line, false, open.end_back, along_the_path);
            place_custom(custom, open.end, back, &mut out);
            end_stop = cut;
        } else if let Some(mark) = end_mark {
            any = true;
            place(mark.art, mark.unit, open.end, mark.back, &mut out);
            end_stop = mark.cut;
        }
        if let Some(custom) = begin_custom.filter(|_| at_begin) {
            any = true;
            let (back, cut) = seat_custom(custom, &line, true, open.begin_back, along_the_path);
            place_custom(custom, open.begin, back, &mut out);
            begin_stop = cut;
        } else if let Some(mark) = begin_mark {
            any = true;
            place(mark.art, mark.unit, open.begin, mark.back, &mut out);
            begin_stop = mark.cut;
        }
        push_line(&mut out.shaft, &cut_shaft(line, begin_stop, end_stop, along_the_path));
    }
    Plan { ends: any.then_some(out), directionless }
}

/// The two ends of an open path, found by walking in from each end past the segments that have no direction (a `LineTo` onto the point the
/// pen is on, a repeated vertex): puts a mark on the first and the last vertex, and takes them off only a closed path, so a
/// repeated end vertex changes neither. The tip stays on the vertex itself; only the direction is read from the nearest real segment.
pub(super) fn classify(segs: &[PathSeg]) -> Course {
    let (Some(first), Some(last)) = (segs.first(), segs.last()) else {
        return Course::Directionless;
    };
    let (begin, end) = (first.start(), last.end());
    let forward_at_start = segs.iter().find_map(|s| tangent(s, true));
    let forward_at_end = segs.iter().rev().find_map(|s| tangent(s, false));
    let (Some(forward_at_start), Some(forward_at_end)) = (forward_at_start, forward_at_end) else {
        return Course::Directionless;
    };
    if begin.distance(end) < 1.0e-7 {
        return Course::Closed;
    }
    Course::Open(OpenEnds { begin, begin_back: forward_at_start, end, end_back: -forward_at_end })
}

/// The unit direction of travel at the start (or the end) of a segment; `None` when the segment has no length, which no direction can
/// be read from.
fn tangent(seg: &PathSeg, at_start: bool) -> Option<Vec2> {
    crate::tally::tangent_asked();
    // The first of these that is not too short: the handle, then the chord to the farther control point, then the chord of the whole segment.
    let candidates: [Vec2; 3] = match (seg, at_start) {
        (PathSeg::Line(l), _) => [l.p1 - l.p0, Vec2::ZERO, Vec2::ZERO],
        (PathSeg::Quad(q), true) => [q.p1 - q.p0, q.p2 - q.p0, Vec2::ZERO],
        (PathSeg::Quad(q), false) => [q.p2 - q.p1, q.p2 - q.p0, Vec2::ZERO],
        (PathSeg::Cubic(c), true) => [c.p1 - c.p0, c.p2 - c.p0, c.p3 - c.p0],
        (PathSeg::Cubic(c), false) => [c.p3 - c.p2, c.p3 - c.p1, c.p3 - c.p0],
    };
    candidates.into_iter().find(|v| v.hypot() > NO_LENGTH).map(|v| v / v.hypot())
}

/// The segments of each subpath of `path` (a `MoveTo` starts one; a `ClosePath` adds the closing line).
pub(super) fn subpaths(path: &BezPath) -> Vec<Vec<PathSeg>> {
    let mut out: Vec<Vec<PathSeg>> = Vec::new();
    let mut cur: Vec<PathSeg> = Vec::new();
    let (mut start, mut pen) = (Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                (start, pen) = (p, p);
            }
            PathEl::LineTo(p) => {
                cur.push(PathSeg::Line(kurbo::Line::new(pen, p)));
                pen = p;
            }
            PathEl::QuadTo(c, p) => {
                cur.push(PathSeg::Quad(kurbo::QuadBez::new(pen, c, p)));
                pen = p;
            }
            PathEl::CurveTo(c1, c2, p) => {
                cur.push(PathSeg::Cubic(kurbo::CubicBez::new(pen, c1, c2, p)));
                pen = p;
            }
            PathEl::ClosePath => {
                if pen.distance(start) > 1.0e-12 {
                    cur.push(PathSeg::Line(kurbo::Line::new(pen, start)));
                }
                pen = start;
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Puts a custom end on the vertex `tip` of a path whose unit direction pointing back along the path from it is `back`: the pin on the vertex and the drawing pointing
/// **out of the line**, away from its other vertices, at the begin as at the end; an upright end keeps the page's orientation, pointing right.
fn place_custom(custom: &CustomEnd, tip: Point, back: Vec2, out: &mut Ends) {
    // The drawing's x axis is the way it points, and its y axis that turned a quarter turn counterclockwise, so that the drawing is turned and never mirrored.
    let ex = if custom.upright { Vec2::new(1.0, 0.0) } else { -back };
    let ey = Vec2::new(-ex.y, ex.x);
    let place = kurbo::Affine::new([ex.x, ex.y, ey.x, ey.y, tip.x, tip.y]);
    out.fill_even_odd.extend((place * custom.fill.clone()).elements().iter().copied());
    out.strokes.extend((place * custom.strokes.clone()).elements().iter().copied());
    out.parts.extend(custom.parts.iter().map(|p| EndPart { fill: place * p.fill.clone(), stroke: place * p.stroke.clone(), ..p.clone() }));
}

/// Draws `art` at `tip`, scaled by `s`, with its x axis along `back` (the unit direction pointing back along the path).
fn place(art: &Art, s: f64, tip: Point, back: Vec2, out: &mut Ends) {
    // The mark's x axis is `back` and its y axis is `back` turned a quarter turn counterclockwise.
    let (ex, ey) = (back, Vec2::new(-back.y, back.x));
    let map = |(x, y): (f64, f64)| tip + ex * (x * s) + ey * (y * s);
    // The same map for an outline with arcs, whose curves it moves as they are.
    let to_paper = Affine::new([ex.x * s, ex.y * s, ey.x * s, ey.y * s, tip.x, tip.y]);
    for piece in &art.pieces {
        match piece {
            Piece::Open(points) => {
                let mut pts = points.iter().map(|p| map(*p));
                if let Some(first) = pts.next() {
                    out.strokes.move_to(first);
                    for p in pts {
                        out.strokes.line_to(p);
                    }
                }
            }
            Piece::Closed(form, paint) => {
                // The form in paper inches, as one path: a ring is its outline in the strokes and, as the same path, the region the shape's fill is painted in.
                let mut closed = BezPath::new();
                match form {
                    Form::Poly(points) => polygon(&mut closed, points.iter().map(|p| map(*p))),
                    Form::Disc(cx, r) => {
                        let circle = kurbo::Circle::new(map((*cx, 0.0)), r * s);
                        for el in kurbo::Shape::path_elements(&circle, 0.01) {
                            closed.push(el);
                        }
                    }
                    Form::Square(cx, half) => {
                        let square = [(cx - half, -half), (cx + half, -half), (cx + half, *half), (cx - half, *half)];
                        polygon(&mut closed, square.iter().map(|p| map(*p)));
                    }
                    Form::Outline(outline) => closed = to_paper * outline.path(),
                }
                match paint {
                    Paint::Solid => out.fill.extend(closed.elements().iter().copied()),
                    Paint::Ring => {
                        out.strokes.extend(closed.elements().iter().copied());
                        out.hollow.push(closed);
                    }
                }
            }
            Piece::Bent(outline) => out.strokes.extend((to_paper * outline.path()).elements().iter().copied()),
        }
    }
}

fn polygon(path: &mut BezPath, mut points: impl Iterator<Item = Point>) {
    if let Some(first) = points.next() {
        path.move_to(first);
        for p in points {
            path.line_to(p);
        }
        path.close_path();
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/ends/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/render/src/painting/line/ends/kani_proofs.rs"]
mod kani_proofs;
