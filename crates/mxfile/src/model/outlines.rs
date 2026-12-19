//! Outlines: the `Geometry` sections a shape's name and style give it, as formulas of `Width` and `Height`, and
//! the corner `Rounding`.
//!
//! **The shapes are built in draw.io's own frame**, as shares of the box from its top-left corner with y down (the table of lists them so), and written in the model's: a share
//! `x` of the width is the formula `Width*x` (the bare `Width` for 1, the constant 0 for 0) and a share `y` down is `Height*(1 - y)` up, so that a resize in DiaCraft keeps the shape. A
//! `direction` of `south`, `west` or `north` turns the points a quarter, half or three quarters about the box's centre **after** the shape is built in a box of swapped sides when it
//! is a quarter (`south` and `north` fill the box again, the text stays upright); a group's `flipH` and `flipV` mirror them. The `size` of a shape is a share of
//! the side it runs along, or px with `fixedSize=1`, held to what keeps the outline inside its box.
//!
//! A path is closed by ending on its first point: no row closes a path. Rows are numbered from 1 and the sections from 0, as VSDX files number them. A cubic curve (the `cloud`) is a
//! `RelCubBezTo` row, whose points are plain shares of the box, so that a resize stretches it as it does the formulas.
//!
//! A measure that draw.io keeps in px when the shape is resized (the jetties of a `module`, the tab of a `folder`) is a length in inches, not a share ([`Spot`], [`lengths`](super::lengths)).
//! `note`, `card` and the cylinders turn theirs into shares of the box as it was read.
//!
//! The outlines adapted from draw.io's source are in [`figures`], and where it lays a label out in a part of one is in [`label_place`].

mod figures;
mod label_place;

use std::sync::Arc;

use diacraft_doc::{Cell, Section};

use super::kit::{self, Forms, plain, put, row};
use super::lengths::Len;
use crate::error::DrawioError;
use crate::style::{Corners, Direction, Key, Radius, Style};
use figures::{callout, cloud, cube, curly_bracket, double_arrow, folder, lifeline, module, single_arrow, uml_frame};

pub(super) use figures::lifeline_head_is_drawn;
pub(super) use label_place::{Inset, label_inset};

/// What a shape's name says it is (the table): the outline it gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Family {
    /// No name, `label`, `rectangle`, `rect`, `text` and `table`: the box.
    Box,
    Ellipse,
    DoubleEllipse,
    Rhombus,
    Triangle,
    Hexagon,
    Parallelogram,
    Trapezoid,
    Step,
    Process,
    Note,
    Card,
    /// `cylinder3`, `cylinder2`, `cylinder` and `datastore`.
    Cylinder,
    Document,
    /// `cloud`: six cubic curves, [`cloud`].
    Cloud,
    /// `singleArrow`: a shaft and one head, [`single_arrow`].
    SingleArrow,
    /// `doubleArrow`: a shaft and a head at each end, [`double_arrow`].
    DoubleArrow,
    /// `curlyBracket`: an open line with its point at the middle of its left side, never filled, [`curly_bracket`].
    CurlyBracket,
    /// `module`: a box with two jetties on its left side, [`module`].
    Module,
    /// `folder`: a box with a tab on its top, [`folder`].
    Folder,
    /// `cube`: a box seen from its front, its depth to the top left, [`cube`].
    Cube,
    /// `umlFrame`: the line of a box with a filled tab in its top left corner, [`uml_frame`].
    UmlFrame,
    /// `callout`: a box with a tail on its bottom, inside the shape's own box, [`callout`].
    Callout,
    /// `umlLifeline`: a head with a stem down to the foot of the box, [`lifeline`].
    Lifeline,
    Line,
    PartialRect,
    Waypoint,
    Swimlane,
    /// `shape=image`: a picture, which M-IMAGE makes; until then it is the box.
    Image,
    /// `shape=stencil(...)`: an inline stencil, which [`stencil`](super::stencil) draws (M-STENCIL); the box when it cannot.
    Stencil,
    /// Any other name, `mxgraph.*` included: the box as a stand-in (S-R13), counted by its name.
    Stand,
}

impl Family {
    /// The family of a `shape` value (`None` when the style names none, or `none` took it away).
    pub(super) fn of(name: Option<&str>) -> Family {
        match name {
            None | Some("label" | "rectangle" | "rect" | "text" | "table") => Family::Box,
            Some("ellipse") => Family::Ellipse,
            Some("doubleEllipse") => Family::DoubleEllipse,
            Some("rhombus") => Family::Rhombus,
            Some("triangle") => Family::Triangle,
            Some("hexagon") => Family::Hexagon,
            Some("parallelogram") => Family::Parallelogram,
            Some("trapezoid") => Family::Trapezoid,
            Some("step") => Family::Step,
            Some("process") => Family::Process,
            Some("note") => Family::Note,
            Some("card") => Family::Card,
            Some("cylinder3" | "cylinder2" | "cylinder" | "datastore") => Family::Cylinder,
            Some("document") => Family::Document,
            Some("cloud") => Family::Cloud,
            Some("singleArrow") => Family::SingleArrow,
            Some("doubleArrow") => Family::DoubleArrow,
            Some("curlyBracket") => Family::CurlyBracket,
            Some("module") => Family::Module,
            Some("folder") => Family::Folder,
            Some("cube") => Family::Cube,
            Some("umlFrame") => Family::UmlFrame,
            Some("callout") => Family::Callout,
            Some("umlLifeline") => Family::Lifeline,
            Some("line") => Family::Line,
            Some("partialRectangle") => Family::PartialRect,
            Some("waypoint") => Family::Waypoint,
            Some("swimlane") => Family::Swimlane,
            Some("image") => Family::Image,
            Some(other) if crate::style::keys::stencil_payload(other).is_some() => Family::Stencil,
            Some(_) => Family::Stand,
        }
    }

    /// What kind of corners `rounded=1` rounds (S-R19): `None` for the shapes that have none.
    pub(super) fn corners(self) -> Option<Corners> {
        match self {
            Family::Box | Family::Process | Family::Swimlane | Family::PartialRect | Family::Stand | Family::Image => Some(Corners::Box),
            Family::Rhombus
            | Family::Triangle
            | Family::Hexagon
            | Family::Parallelogram
            | Family::Trapezoid
            | Family::Step
            | Family::Note
            | Family::Card
            | Family::Document
            | Family::SingleArrow
            | Family::DoubleArrow
            | Family::CurlyBracket => Some(Corners::Polygon),
            // A stencil draws its own corners; draw.io rounds none of them for `rounded=1`. A folder's are rows of its body, since its tab has none,
            // and a callout's are rows too, since the tip of its tail has none, and a lifeline's, which go by the sides of its head.
            Family::Ellipse
            | Family::DoubleEllipse
            | Family::Cylinder
            | Family::Cloud
            | Family::Module
            | Family::Folder
            | Family::Cube
            | Family::UmlFrame
            | Family::Callout
            | Family::Lifeline
            | Family::Line
            | Family::Waypoint
            | Family::Stencil => None,
        }
    }
}

/// The disc a full ellipse row draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Disc {
    /// The ellipse that fills the box, less `inset` px on each side.
    Fill { inset: f64 },
    /// A disc of `radius` px about the centre.
    Dot { radius: f64 },
}

/// A point in shares of the frame, y down.
type Share = (f64, f64);

/// A line from a point to a point.
type Line = (Share, Share);

/// A point whose coordinates are lengths from the frame's top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Spot {
    x: Len,
    y: Len,
}

impl Spot {
    fn new(x: &Len, y: &Len) -> Spot {
        Spot { x: x.clone(), y: y.clone() }
    }

    /// Where it is in a box of `w` by `h` inches.
    pub(super) fn at(&self, w: f64, h: f64) -> (f64, f64) {
        (self.x.value(w, h), self.y.value(w, h))
    }

    /// The point turned by `direction` and mirrored by `flip`, as [`orient`] turns a share: the lengths already name the sides of the box ([`Ctx::sides`]).
    fn oriented(&self, direction: Direction, flip: (bool, bool)) -> Spot {
        let (u, v) = (&self.x, &self.y);
        let (x, y) = match direction {
            Direction::East => (u.clone(), v.clone()),
            Direction::South => (Len::WIDTH.minus(v), u.clone()),
            Direction::West => (Len::WIDTH.minus(u), Len::HEIGHT.minus(v)),
            Direction::North => (v.clone(), Len::HEIGHT.minus(u)),
        };
        Spot { x: if flip.0 { Len::WIDTH.minus(&x) } else { x }, y: if flip.1 { Len::HEIGHT.minus(&y) } else { y } }
    }
}

/// A piece of a path, in shares of the frame, y down, or in lengths from its top-left corner (the pieces of a [`Spot`]).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    /// An arc of an ellipse from the pen to `to` through `via`, whose half-axes along the frame's x and y are `rx` of its width and `ry` of its height.
    Arc {
        to: (f64, f64),
        via: (f64, f64),
        rx: f64,
        ry: f64,
    },
    Ellipse(Disc),
    /// A cubic curve from the pen to `to`, pulled by the control points `c1` (from the pen) and `c2` (into `to`): a `RelCubBezTo`.
    Cubic {
        c1: (f64, f64),
        c2: (f64, f64),
        to: (f64, f64),
    },
    MoveAt(Spot),
    LineAt(Spot),
    /// An arc of a circle from the pen to `to` through `via`: a rounded corner, whose radius is a length.
    CornerAt {
        via: Spot,
        to: Spot,
    },
    /// An ellipse by its centre and the ends of two of its half-axes, one along each side of the box.
    EllipseAt {
        centre: Spot,
        a: Spot,
        b: Spot,
    },
}

/// `MIN(Width*w, Height*h)`, the scale of a stencil that keeps its ratio and of the corners of a stencil's `roundrect`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Scale {
    pub(super) w: f64,
    pub(super) h: f64,
}

impl Scale {
    /// No scale: no coordinate counts in it.
    pub(super) const NONE: Scale = Scale { w: 0.0, h: 0.0 };
}

/// A coordinate of a stencil's point along a side of the box: `k` of that side, and `u` of the section's [`Scale`]. A stencil may draw outside its box, so neither is held to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Coord {
    pub(super) k: f64,
    pub(super) u: f64,
}

/// A point of a stencil in the model's own frame: `x` from the left, `y` up from the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pnt {
    pub(super) x: Coord,
    pub(super) y: Coord,
}

/// The ratio `D` of a stencil's arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ratio {
    Constant(f64),
    /// Half-axes along the box's x and y that stretch with it, as shares of its width and height, with the value they give at the box's size: `(Width*x)/(Height*y)`.
    Sides(f64, f64, f64),
    /// An ellipse tilted against the box, which stretches with it: the angle and the ratio are both formulas of the size. With `s` the box's width over its height times `aspect`,
    /// it is the ellipse of the matrix [[s², cross·s], [cross·s, 1]]; `major` says whether the angle is that of the longer axis; `ratio` is the value at the box's size.
    Tilted {
        aspect: f64,
        cross: f64,
        major: bool,
        ratio: f64,
    },
}

/// A row of a stencil's section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum FreeRow {
    Move(Pnt),
    Line(Pnt),
    /// A `RelQuadBezTo`: its control point and its end.
    Quad {
        c: Pnt,
        to: Pnt,
    },
    /// A `RelCubBezTo`: the control point at its start, the one at its end, and its end.
    Cubic {
        c1: Pnt,
        c2: Pnt,
        to: Pnt,
    },
    /// An `EllipticalArcTo`: its end, a point on the way, the angle `C` of its axis in radians and its ratio.
    Arc {
        to: Pnt,
        via: Pnt,
        angle: f64,
        ratio: Ratio,
    },
    /// An `Ellipse`: its centre and a point on each of two axes.
    Ellipse {
        centre: Pnt,
        a: Pnt,
        b: Pnt,
    },
}

/// The rows of one section of a stencil (M-STENCIL), which the table's shares of the box cannot say.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Free {
    pub(super) scale: Scale,
    pub(super) rows: Vec<FreeRow>,
}

/// One path: a `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Path {
    /// Whether it takes the shape's fill (`NoFill` 0).
    pub(super) fill: bool,
    /// Whether it draws the shape's line (`NoLine` 0).
    pub(super) line: bool,
    pub(super) segs: Vec<Seg>,
    /// The rows of a stencil's section, written in place of `segs`.
    pub(super) free: Option<Free>,
}

impl Path {
    fn new(fill: bool, line: bool, segs: Vec<Seg>) -> Path {
        Path { fill, line, segs, free: None }
    }

    /// A section of a stencil.
    pub(super) fn free(fill: bool, line: bool, free: Free) -> Path {
        Path { fill, line, segs: Vec::new(), free: Some(free) }
    }

    /// A closed polygon: a move to its first point, a line to each of the others and a line back to the first.
    fn polygon(points: &[(f64, f64)]) -> Path {
        let mut segs = Vec::with_capacity(points.len() + 1);
        for (i, p) in points.iter().chain(points.first()).enumerate() {
            segs.push(if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) });
        }
        Path::new(true, true, segs)
    }

    /// Lines, each from a point to a point, with no fill.
    fn lines(lines: &[Line]) -> Path {
        let mut segs = Vec::with_capacity(lines.len() * 2);
        for (from, to) in lines {
            segs.push(Seg::Move(from.0, from.1));
            segs.push(Seg::Line(to.0, to.1));
        }
        Path::new(false, true, segs)
    }
}

/// The box.
const BOX: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.
pub(super) struct Ctx<'a> {
    pub(super) style: &'a Style,
    /// The box in px.
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) direction: Direction,
    /// Whether the body of a swimlane or of a frame takes the fill (its colour is the header's or the tab's).
    pub(super) body_filled: bool,
}

impl Ctx<'_> {
    /// Whether `direction` turns the outline a quarter: the shape is then built in a box of swapped sides.
    pub(super) fn quarter(&self) -> bool {
        matches!(self.direction, Direction::South | Direction::North)
    }

    /// The box the shape is built in: the box, with its sides swapped for a quarter turn.
    fn frame(&self) -> (f64, f64) {
        if self.quarter() { (self.h, self.w) } else { (self.w, self.h) }
    }

    /// The width and the height of the box the shape is built in, as lengths of the sides of the shape's own.
    fn sides(&self) -> (Len, Len) {
        if self.quarter() { (Len::HEIGHT, Len::WIDTH) } else { (Len::WIDTH, Len::HEIGHT) }
    }
}

/// `a` over `b` when `b` is above 0, else 0: a share of a side of no size is nothing.
fn over(a: f64, b: f64) -> f64 {
    if b > 0.0 && a.is_finite() { a / b } else { 0.0 }
}

/// The `size` of a shape as a share of `extent` (S-R11): the style's number as a share, or as px with `fixedSize=1`, the default of either when the style names none, held to
/// `0` to `most`.
fn size_share(style: &Style, default_share: f64, default_px: f64, extent: f64, most: f64) -> f64 {
    let share = if style.flag(Key::FixedSize) {
        over(style.num(Key::Size).unwrap_or(default_px), extent)
    } else {
        style.num(Key::Size).unwrap_or(default_share)
    };
    share.clamp(0.0, most)
}

/// A size in px that is always px (`note`, `card` and the cylinders), as a share of `extent`, at most the whole.
fn px_share(style: &Style, default_px: f64, extent: f64) -> f64 {
    over(style.num(Key::Size).unwrap_or(default_px).max(0.0), extent).min(1.0)
}

/// The point of a quadratic curve at `t`.
fn quad(p0: (f64, f64), c: (f64, f64), p2: (f64, f64), t: f64) -> (f64, f64) {
    let (a, b, d) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
    (a * p0.0 + b * c.0 + d * p2.0, a * p0.1 + b * c.1 + d * p2.1)
}

/// The rows a quadratic curve is drawn as: 16 lines to its points.
const CURVE_ROWS: u32 = 16;

/// The wave of a `document`: two quadratic curves from the bottom right to the bottom left, drawn as 16 line rows each.
fn wave(h: f64) -> Vec<Seg> {
    let half = 1.0 - h / 2.0;
    let curves = [((1.0, half), (0.75, 1.0 - 1.4 * h), (0.5, half)), ((0.5, half), (0.25, 1.0 + 0.4 * h), (0.0, half))];
    let mut segs = Vec::new();
    for (p0, c, p2) in curves {
        for i in 1..=CURVE_ROWS {
            let p = quad(p0, c, p2, f64::from(i) / f64::from(CURVE_ROWS));
            segs.push(Seg::Line(p.0, p.1));
        }
    }
    segs
}

/// The lid and the body of a cylinder of depth `dh` (a share of the height): the outline from (0, d) up over the top half-ellipse to (1, d), down to (1, 1 - d), along the bottom
/// half-ellipse to (0, 1 - d) and up; and the front of the lid, the lower half of its ellipse, with no fill.
fn cylinder(dh: f64) -> Vec<Path> {
    if dh <= 0.0 {
        return vec![Path::polygon(&BOX)];
    }
    let arc = |to: (f64, f64), via: (f64, f64)| Seg::Arc { to, via, rx: 0.5, ry: dh };
    vec![
        Path::new(
            true,
            true,
            vec![Seg::Move(0.0, dh), arc((1.0, dh), (0.5, 0.0)), Seg::Line(1.0, 1.0 - dh), arc((0.0, 1.0 - dh), (0.5, 1.0)), Seg::Line(0.0, dh)],
        ),
        Path::new(false, true, vec![Seg::Move(1.0, dh), arc((0.0, dh), (0.5, 2.0 * dh))]),
    ]
}

/// A swimlane: the header, a box `startSize` px tall at the top (wide at the left with `horizontal=0`) with the fill, and the whole box as the body's outline, filled only when the
/// body's colour is the header's. `swimlaneLine=0` drops the header's line.
fn swimlane(cx: &Ctx<'_>, (w, h): (f64, f64)) -> Vec<Path> {
    let start = cx.style.header_size().max(0.0);
    let header = if cx.style.flag(Key::Horizontal) {
        let s = over(start, h).min(1.0);
        Path::polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, s), (0.0, s)])
    } else {
        let s = over(start, w).min(1.0);
        Path::polygon(&[(0.0, 0.0), (s, 0.0), (s, 1.0), (0.0, 1.0)])
    };
    let header = Path { line: cx.style.flag(Key::SwimlaneLine), ..header };
    let body = Path { fill: cx.body_filled, ..Path::polygon(&BOX) };
    vec![header, body]
}

/// The sides a `partialRectangle` keeps, each a line, in the order top, right, bottom, left.
fn sides(style: &Style) -> Option<Path> {
    let all = [
        (Key::Top, ((0.0, 0.0), (1.0, 0.0))),
        (Key::Right, ((1.0, 0.0), (1.0, 1.0))),
        (Key::Bottom, ((1.0, 1.0), (0.0, 1.0))),
        (Key::Left, ((0.0, 1.0), (0.0, 0.0))),
    ];
    let kept: Vec<Line> = all.iter().filter(|(key, _)| style.flag(*key)).map(|(_, line)| *line).collect();
    (!kept.is_empty()).then(|| Path::lines(&kept))
}

/// The paths of a shape of `family` in its frame, before the direction and the flips turn them (the table).
fn paths_of(family: Family, cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = cx.frame();
    let style = cx.style;
    match family {
        Family::Box | Family::Image | Family::Stencil | Family::Stand => vec![Path::polygon(&BOX)],
        Family::Ellipse => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })])],
        Family::DoubleEllipse => {
            let margin = style.num(Key::Margin).unwrap_or(4.0).clamp(0.0, w.min(h) / 2.0);
            vec![
                Path::new(true, true, vec![Seg::Ellipse(Disc::Fill { inset: 0.0 })]),
                Path::new(false, true, vec![Seg::Ellipse(Disc::Fill { inset: margin })]),
            ]
        }
        Family::Rhombus => vec![Path::polygon(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)])],
        Family::Triangle => vec![Path::polygon(&[(0.0, 0.0), (1.0, 0.5), (0.0, 1.0)])],
        Family::Hexagon => {
            let s = size_share(style, 0.25, 20.0, w, 0.5);
            vec![Path::polygon(&[(s, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (s, 1.0), (0.0, 0.5)])]
        }
        Family::Parallelogram => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0, 0.0), (1.0 - s, 1.0)])]
        }
        Family::Trapezoid => {
            let s = size_share(style, 0.2, 20.0, w, 0.5);
            vec![Path::polygon(&[(0.0, 1.0), (s, 0.0), (1.0 - s, 0.0), (1.0, 1.0)])]
        }
        Family::Step => {
            let s = size_share(style, 0.2, 20.0, w, 1.0);
            vec![Path::polygon(&[(0.0, 0.0), (1.0 - s, 0.0), (1.0, 0.5), (1.0 - s, 1.0), (0.0, 1.0), (s, 0.5)])]
        }
        Family::Process => {
            let s = size_share(style, 0.1, 20.0, w, 0.5);
            vec![Path::polygon(&BOX), Path::lines(&[((s, 0.0), (s, 1.0)), ((1.0 - s, 0.0), (1.0 - s, 1.0))])]
        }
        Family::Note => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![
                Path::polygon(&[(0.0, 0.0), (1.0 - dx, 0.0), (1.0, dy), (1.0, 1.0), (0.0, 1.0)]),
                Path::new(false, true, vec![Seg::Move(1.0 - dx, 0.0), Seg::Line(1.0 - dx, dy), Seg::Line(1.0, dy)]),
            ]
        }
        Family::Card => {
            let (dx, dy) = (px_share(style, 30.0, w), px_share(style, 30.0, h));
            vec![Path::polygon(&[(dx, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, dy)])]
        }
        Family::Cylinder => cylinder(px_share(style, 15.0, h).min(0.5)),
        Family::Document => {
            let hs = size_share(style, 0.3, 30.0, h, 1.0);
            let mut segs = vec![Seg::Move(0.0, 0.0), Seg::Line(1.0, 0.0), Seg::Line(1.0, 1.0 - hs / 2.0)];
            segs.extend(wave(hs));
            segs.push(Seg::Line(0.0, 0.0));
            vec![Path::new(true, true, segs)]
        }
        Family::Line => vec![Path::new(false, true, vec![Seg::Move(0.0, 0.5), Seg::Line(1.0, 0.5)])],
        Family::PartialRect => {
            let mut paths = vec![Path { line: false, ..Path::polygon(&BOX) }];
            paths.extend(sides(style));
            paths
        }
        Family::Waypoint => vec![Path::new(true, true, vec![Seg::Ellipse(Disc::Dot { radius: 3.0 })])],
        Family::Swimlane => swimlane(cx, (w, h)),
        Family::Cloud => vec![cloud()],
        Family::SingleArrow => vec![Path::polygon(&single_arrow(style))],
        Family::DoubleArrow => vec![Path::polygon(&double_arrow(style))],
        Family::CurlyBracket => vec![curly_bracket(style)],
        Family::Module => module(style, &cx.sides()),
        Family::Folder => folder(style, &cx.sides()),
        Family::Cube => cube(style, &cx.sides()),
        Family::UmlFrame => uml_frame(style, &cx.sides(), cx.body_filled),
        Family::Callout => vec![callout(style, &cx.sides())],
        Family::Lifeline => lifeline(style, &cx.sides()),
    }
}

/// A point of a path turned by `direction` and mirrored by `flip`, in shares of the box: `south` is a quarter turn clockwise on the page, `west` a half and
/// `north` three quarters, about the centre of the box; the mirror follows the turn.
fn orient(p: (f64, f64), direction: Direction, flip: (bool, bool)) -> (f64, f64) {
    let (u, v) = p;
    let (x, y) = match direction {
        Direction::East => (u, v),
        Direction::South => (1.0 - v, u),
        Direction::West => (1.0 - u, 1.0 - v),
        Direction::North => (v, 1.0 - u),
    };
    (if flip.0 { 1.0 - x } else { x }, if flip.1 { 1.0 - y } else { y })
}

/// The paths of a shape of `family`, turned and mirrored, in shares of the box.
pub(super) fn paths(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let mut paths = paths_of(family, cx);
    if cx.direction == Direction::East && flip == (false, false) {
        return paths;
    }
    for path in &mut paths {
        for seg in &mut path.segs {
            *seg = match *seg {
                Seg::Move(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Move(p.0, p.1)
                }
                Seg::Line(x, y) => {
                    let p = orient((x, y), cx.direction, flip);
                    Seg::Line(p.0, p.1)
                }
                Seg::Arc { to, via, rx, ry } => Seg::Arc { to: orient(to, cx.direction, flip), via: orient(via, cx.direction, flip), rx, ry },
                Seg::Cubic { c1, c2, to } => {
                    Seg::Cubic { c1: orient(c1, cx.direction, flip), c2: orient(c2, cx.direction, flip), to: orient(to, cx.direction, flip) }
                }
                Seg::MoveAt(ref p) => Seg::MoveAt(p.oriented(cx.direction, flip)),
                Seg::LineAt(ref p) => Seg::LineAt(p.oriented(cx.direction, flip)),
                Seg::CornerAt { ref via, ref to } => Seg::CornerAt { via: via.oriented(cx.direction, flip), to: to.oriented(cx.direction, flip) },
                Seg::EllipseAt { ref centre, ref a, ref b } => {
                    let [centre, a, b] = [centre, a, b].map(|p| p.oriented(cx.direction, flip));
                    Seg::EllipseAt { centre, a, b }
                }
                // A disc and an ellipse are the same turned and mirrored.
                Seg::Ellipse(disc) => Seg::Ellipse(disc),
            };
        }
    }
    paths
}

/// What the sections of a shape are marked with: the shape's style takes the fill or the line away (`NoFill` and `NoLine`), and the cell is hidden (`NoShow`).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Marks {
    pub(super) no_fill: bool,
    pub(super) no_line: bool,
    pub(super) hidden: bool,
}

/// The size of the box the rows are written for, in inches, and whether it was turned a quarter.
#[derive(Clone, Copy, Debug)]
pub(super) struct Box2 {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) quarter: bool,
}

/// The formula of a length of `inches` added to or taken off `base`.
fn plus(base: &str, inches: f64) -> String {
    if inches < 0.0 { format!("{base}-{}", kit::value(-inches).text()) } else { format!("{base}+{}", kit::value(inches).text()) }
}

/// The row of an ellipse: the centre and a point on the right and a point on top, as formulas of the box.
fn ellipse_row(forms: &mut Forms<'_>, ix: u32, disc: Disc, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let (a, d) = match disc {
        Disc::Fill { inset } if inset <= 0.0 => (forms.share("Width", 1.0, b.w)?, forms.share("Height", 1.0, b.h)?),
        Disc::Fill { inset } => {
            let inset = inset / 100.0;
            (
                forms.length(&format!("Width-{}", kit::value(inset).text()), b.w - inset)?,
                forms.length(&format!("Height-{}", kit::value(inset).text()), b.h - inset)?,
            )
        }
        Disc::Dot { radius } => {
            let r = radius / 100.0;
            (forms.length(&plus("Width*0.5", r), b.w * 0.5 + r)?, forms.length(&plus("Height*0.5", r), b.h * 0.5 + r)?)
        }
    };
    Ok(row(
        ix,
        Some("Ellipse"),
        vec![
            ("X", forms.share("Width", 0.5, b.w)?),
            ("Y", forms.share("Height", 0.5, b.h)?),
            ("A", a),
            ("B", forms.share("Height", 0.5, b.h)?),
            ("C", forms.share("Width", 0.5, b.w)?),
            ("D", d),
        ],
    ))
}

/// The ratio `D` of an arc whose half-axes are `rx` of the frame's width and `ry` of its height (the axis along `C`, here the box's x, over the other). In a frame turned a
/// quarter the axes have changed places, so the half-axis along the box's x is `ry` of `Width`, and the one along its y `rx` of `Height`. A formula of the two, so that the arc stays a
/// half-ellipse as the box is resized.
fn ratio(forms: &mut Forms<'_>, rx: f64, ry: f64, b: Box2) -> Result<Cell, DrawioError> {
    let (xs, ys) = if b.quarter { (ry, rx) } else { (rx, ry) };
    let (along_x, along_y) = (xs * b.w, ys * b.h);
    if along_y <= 0.0 || along_x <= 0.0 {
        return Ok(plain(1.0));
    }
    let source = format!("(Width*{})/(Height*{})", kit::value(xs).text(), kit::value(ys).text());
    forms.formula(&source, along_x / along_y, None)
}

/// The row of one piece of a path.
fn seg_row(forms: &mut Forms<'_>, ix: u32, seg: &Seg, b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    // The model's y grows up: a share down is a share up from the bottom of what is left.
    let at = |forms: &mut Forms<'_>, (x, y): (f64, f64)| -> Result<_, DrawioError> {
        Ok((forms.share("Width", x, b.w)?, forms.share("Height", 1.0 - y, b.h)?))
    };
    let spot = |forms: &mut Forms<'_>, p: &Spot| -> Result<_, DrawioError> {
        Ok((p.x.cell(forms, b.w, b.h)?, Len::HEIGHT.minus(&p.y).cell(forms, b.w, b.h)?))
    };
    match *seg {
        Seg::Move(x, y) | Seg::Line(x, y) => {
            let (cx, cy) = at(forms, (x, y))?;
            Ok(row(ix, Some(if matches!(seg, Seg::Move(..)) { "MoveTo" } else { "LineTo" }), vec![("X", cx), ("Y", cy)]))
        }
        Seg::Arc { to, via, rx, ry } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let d = ratio(forms, rx, ry, b)?;
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", plain(0.0)), ("D", d)]))
        }
        Seg::MoveAt(ref p) | Seg::LineAt(ref p) => {
            let (x, y) = spot(forms, p)?;
            Ok(row(ix, Some(if matches!(seg, Seg::MoveAt(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        Seg::CornerAt { ref via, ref to } => {
            let (x, y) = spot(forms, to)?;
            let (a, bb) = spot(forms, via)?;
            // A circle's axes are as long as each other in any box.
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", plain(0.0)), ("D", plain(1.0))]))
        }
        Seg::EllipseAt { ref centre, a: ref along, b: ref across } => {
            let ((x, y), (a, bb), (c, d)) = (spot(forms, centre)?, spot(forms, along)?, spot(forms, across)?);
            Ok(row(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        Seg::Ellipse(disc) => ellipse_row(forms, ix, disc, b),
        Seg::Cubic { c1, c2, to } => {
            // A relative row holds its points as shares of the box, y up: plain numbers, which a resize leaves as they are.
            let up = |(x, y): (f64, f64)| (plain(kit::round9(x)), plain(kit::round9(1.0 - y)));
            let ((x, y), (a, bb), (c, d)) = (up(to), up(c1), up(c2));
            Ok(row(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
    }
}

/// The scale of a section as text and as the value it has in a box of `b`, both with the numbers the formula writes.
fn scale_of(scale: Scale, b: Box2) -> (String, f64) {
    let (w, h) = (kit::round9(scale.w), kit::round9(scale.h));
    (format!("MIN(Width*{},Height*{})", kit::value(w).text(), kit::value(h).text()), (b.w * w).min(b.h * h))
}

/// The cell of a coordinate of a stencil's point along `side` (`Width` or `Height`) of a box `size` inches long.
fn coord(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (kit::round9(c.k), kit::round9(c.u));
    let base = if k == 0.0 {
        None
    } else if k == 1.0 {
        Some(side.to_owned())
    } else if k < 0.0 {
        Some(format!("-{side}*{}", kit::value(-k).text()))
    } else {
        Some(format!("{side}*{}", kit::value(k).text()))
    };
    let term = (u != 0.0).then(|| if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, kit::value(u.abs()).text()) });
    let total = k * size + u * scale.1;
    match (base, term) {
        (None, None) => Ok(kit::length(0.0)),
        (Some(base), None) => forms.length(&base, total),
        (None, Some(term)) => forms.length(&if u < 0.0 { format!("-{term}") } else { term }, total),
        (Some(base), Some(term)) => forms.length(&format!("{base}{}{term}", if u < 0.0 { '-' } else { '+' }), total),
    }
}

/// The angle `C` and the ratio `D` of a tilted ellipse as formulas of the box ([`Ratio::Tilted`]), so that a resize draws the stretched ellipse; `None` where the numbers or a box
/// of no height give no formula.
fn tilted(forms: &mut Forms<'_>, (aspect, cross, major): (f64, f64, bool), b: Box2) -> Result<Option<(Cell, Cell)>, DrawioError> {
    // The constants as the formulas write them, so that the cached values are what the formulas give.
    let (aspect, twice, minor) = (kit::round9(aspect), kit::round9(2.0 * cross), kit::round9(2.0 * (1.0 - cross * cross).max(0.0).sqrt()));
    let s = b.w / b.h * aspect;
    if !(s.is_finite() && s > 0.0 && twice != 0.0 && minor > 0.0) {
        return Ok(None);
    }
    let (lean, even) = (twice * s, s * s - 1.0);
    let sum = s * s + 1.0 + (even * even + lean * lean).sqrt();
    let text = format!("(Width/Height*{})", kit::value(aspect).text());
    let lean_text = format!("({}*{text})", kit::value(twice).text());
    let sum_text = format!("({text}^2+1+SQRT(({text}^2-1)^2+{lean_text}^2))");
    let minor_text = format!("({}*{text})", kit::value(minor).text());
    let (c, angle, d, ratio) = if major {
        (format!("ATAN2({lean_text},{text}^2-1)/2"), lean.atan2(even) / 2.0, format!("{sum_text}/{minor_text}"), sum / (minor * s))
    } else {
        (format!("ATAN2(-{lean_text},1-{text}^2)/2"), (-lean).atan2(-even) / 2.0, format!("{minor_text}/{sum_text}"), minor * s / sum)
    };
    Ok(Some((forms.formula(&c, angle, Some("DEG"))?, forms.formula(&d, ratio, None)?)))
}

/// The cell of a coordinate of a stencil's point as a share of `side`, `size` inches long, as the relative rows have it: a plain number, or for a stencil that keeps its ratio the
/// formula that gives the share at any size. A side of no size gives the share of the box alone.
fn rel(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (kit::round9(c.k), kit::round9(c.u));
    if u == 0.0 || size <= 0.0 {
        return Ok(plain(k));
    }
    let term = if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, kit::value(u.abs()).text()) };
    let base = if k == 0.0 { None } else { Some(kit::value(k).text().to_owned()) };
    let sign = match (&base, u < 0.0) {
        (_, true) => "-",
        (Some(_), false) => "+",
        (None, false) => "",
    };
    let source = format!("{}{sign}{term}/{side}", base.unwrap_or_default());
    forms.formula(&source, k + u * scale.1 / size, None)
}

/// The row of a stencil's section.
fn free_row(forms: &mut Forms<'_>, ix: u32, free: &FreeRow, scale: &(String, f64), b: Box2) -> Result<Arc<diacraft_doc::Row>, DrawioError> {
    let at = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((coord(forms, "Width", b.w, p.x, scale)?, coord(forms, "Height", b.h, p.y, scale)?))
    };
    let share = |forms: &mut Forms<'_>, p: Pnt| -> Result<(Cell, Cell), DrawioError> {
        Ok((rel(forms, "Width", b.w, p.x, scale)?, rel(forms, "Height", b.h, p.y, scale)?))
    };
    match *free {
        FreeRow::Move(p) | FreeRow::Line(p) => {
            let (x, y) = at(forms, p)?;
            Ok(row(ix, Some(if matches!(free, FreeRow::Move(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        FreeRow::Quad { c, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c)?;
            Ok(row(ix, Some("RelQuadBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb)]))
        }
        FreeRow::Cubic { c1, c2, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c1)?;
            let (c, d) = share(forms, c2)?;
            Ok(row(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Arc { to, via, angle, ratio } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let kept = if angle == 0.0 { plain(0.0) } else { kit::angle(angle) };
            let (c, d) = match ratio {
                Ratio::Constant(d) => (kept, plain(d)),
                Ratio::Sides(xs, ys, d) => {
                    let (xs, ys) = (kit::round9(xs), kit::round9(ys));
                    if xs > 0.0 && ys > 0.0 {
                        let source = format!("(Width*{})/(Height*{})", kit::value(xs).text(), kit::value(ys).text());
                        (kept, forms.formula(&source, (b.w * xs) / (b.h * ys), None)?)
                    } else {
                        (kept, plain(d))
                    }
                }
                Ratio::Tilted { aspect, cross, major, ratio } => tilted(forms, (aspect, cross, major), b)?.unwrap_or_else(|| (kept, plain(ratio))),
            };
            Ok(row(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Ellipse { centre, a, b: top } => {
            let (x, y) = at(forms, centre)?;
            let (ax, ay) = at(forms, a)?;
            let (cx, cy) = at(forms, top)?;
            Ok(row(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", ax), ("B", ay), ("C", cx), ("D", cy)]))
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` from 0, each with its flags (written only when 1, as the `.odg` reader writes them) and its rows from 1.
pub(super) fn sections(forms: &mut Forms<'_>, paths: &[Path], b: Box2, marks: Marks) -> Result<Vec<Arc<Section>>, DrawioError> {
    let mut out = Vec::with_capacity(paths.len());
    for (n, path) in paths.iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        for (flag, on) in [("NoFill", marks.no_fill || !path.fill), ("NoLine", marks.no_line || !path.line), ("NoShow", marks.hidden)] {
            if on {
                put(&mut section.cells, flag, plain(1.0));
            }
        }
        for (i, seg) in path.segs.iter().enumerate() {
            section.rows.push(seg_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), seg, b)?);
        }
        if let Some(free) = &path.free {
            let scale = scale_of(free.scale, b);
            for (i, drawn) in free.rows.iter().enumerate() {
                section.rows.push(free_row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), drawn, &scale, b)?);
            }
        }
        out.push(Arc::new(section));
    }
    Ok(out)
}

/// The corner `Rounding` of a shape of `family` with `style`: for the box-shaped outlines a share of the shorter side as a formula, `MIN(Width,Height)*0.15`, or
/// half the `arcSize` in px as a length with `absoluteArcSize=1`; for the polygons half the `arcSize` in px, 10 by default. `None` for no rounding.
pub(super) fn rounding(forms: &mut Forms<'_>, family: Family, style: &Style, w: f64, h: f64) -> Result<Option<Cell>, DrawioError> {
    let Some(radius) = family.corners().and_then(|corners| style.corner(corners)) else { return Ok(None) };
    Ok(Some(match radius {
        Radius::Percent(p) => {
            let share = p / 100.0;
            forms.length(&format!("MIN(Width,Height)*{}", kit::value(share).text()), w.min(h) * share)?
        }
        Radius::Px(px) => kit::length(px / 100.0),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_family_the_table_gives_it() {
        assert_eq!(Family::of(None), Family::Box);
        assert_eq!(Family::of(Some("label")), Family::Box);
        assert_eq!(Family::of(Some("hexagon")), Family::Hexagon);
        assert_eq!(Family::of(Some("datastore")), Family::Cylinder);
        assert_eq!(Family::of(Some("mxgraph.aws4.resourceIcon")), Family::Stand);
        assert_eq!(Family::of(Some("stencil(AAAA)")), Family::Stencil);
        assert_eq!(Family::of(Some("stencil(")), Family::Stand, "no payload and no bracket is no stencil");
        assert_eq!(Family::of(Some("Hexagon")), Family::Stand, "case counts");
    }

    #[test]
    fn a_quarter_turn_maps_the_corners_of_the_box_where_the_page_turns_them() {
        // Clockwise on the page: the top-left corner goes to the top-right.
        assert_eq!(orient((0.0, 0.0), Direction::South, (false, false)), (1.0, 0.0));
        assert_eq!(orient((1.0, 0.0), Direction::South, (false, false)), (1.0, 1.0));
        assert_eq!(orient((0.0, 0.0), Direction::West, (false, false)), (1.0, 1.0));
        assert_eq!(orient((0.0, 0.0), Direction::North, (false, false)), (0.0, 1.0));
        assert_eq!(orient((0.25, 0.75), Direction::East, (true, true)), (0.75, 0.25));
        // Four quarters are the identity.
        let mut p = (0.3, 0.8);
        for _ in 0..4 {
            p = orient(p, Direction::South, (false, false));
        }
        assert!((p.0 - 0.3).abs() < 1e-12 && (p.1 - 0.8).abs() < 1e-12);
    }
}
