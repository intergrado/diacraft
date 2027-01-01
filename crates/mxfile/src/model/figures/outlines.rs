//! Outlines: the `Geometry` sections a shape's name and style give it, as formulas of `Width` and `Height`, and
//! the corner `Rounding`.
//!
//! **The shapes are built in draw.io's own frame**, as shares of the box from its top-left corner with y down (the table of lists them so), and written in the model's: a share
//! `x` of the width is the formula `Width*x` (the bare `Width` for 1, the constant 0 for 0) and a share `y` down is `Height*(1 - y)` up, so that a resize in DiaCraft keeps the shape. A
//! `direction` of `south`, `west` or `north` turns the points a quarter, half or three quarters about the box's centre **after** the shape is built in a box of swapped sides when it
//! is a quarter (`south` and `north` fill the box again, the text stays upright); a group's `flipH` and `flipV` mirror them. The `size` of a shape is a share of
//! the side it runs along, or px with `fixedSize=1`, held to what keeps the outline inside its box.
//!
//! A measure that draw.io keeps in px when the shape is resized (the jetties of a `module`, the tab of a `folder`) is a length in inches, not a share ([`Spot`]). `note`, `card` and
//! the cylinders with a `size` turn theirs into shares of the box as it was read; the old cylinder without one has the length `MIN(Height*0.2,0.4)`.
//!
//! A path is closed by ending on its first point: no row closes a path. Rows are numbered from 1 and the sections from 0, as VSDX files number them.

mod ctx;
mod family;
mod figures;
mod inset;
mod label_inset;
mod own;
mod path;
mod reach;
mod scale;
mod seg;
mod spot;
pub(in crate::model) mod table;

pub(in crate::model) use ctx::Ctx;
pub(in crate::model) use family::Family;
pub(in crate::model) use figures::floor::Floor;
pub(in crate::model) use figures::lifeline::{head_is_drawn as lifeline_head_is_drawn, stem_is_plain as lifeline_stem_is_plain};
pub(in crate::model) use figures::mockup::Mockup;
pub(in crate::model) use inset::Inset;
pub(in crate::model) use label_inset::label_inset;
pub(in crate::model) use own::named as own_shape;
pub(in crate::model) use path::{Free, Path};
pub(in crate::model) use reach::{Parts, Reach, reached};
pub(in crate::model) use scale::Scale;
pub(in crate::model) use seg::{Disc, Seg};
pub(in crate::model) use spot::Spot;
use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Value, round9};

use crate::error::DrawioError;
use crate::model::figures::lengths::Len;
use crate::model::passes::kit::Forms;
use crate::read::geom::clamp_px;
use crate::style::{Direction, Key, Radius, Style};

/// The box.
const BOX: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The rows a quadratic curve is drawn as: 16 lines to its points.
const CURVE_ROWS: u32 = 16;

/// A coordinate of a stencil's point along a side of the box: `k` of that side, and `u` of the section's [`Scale`]. A stencil may draw outside its box, so neither is held to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Coord {
    pub(in crate::model) k: f64,
    pub(in crate::model) u: f64,
}

/// A point of a stencil in the model's own frame: `x` from the left, `y` up from the bottom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Pnt {
    pub(in crate::model) x: Coord,
    pub(in crate::model) y: Coord,
}

/// The ratio `D` of a stencil's arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) enum Ratio {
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
pub(in crate::model) enum FreeRow {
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

/// What the sections of a shape are marked with beside its paths: the cell is hidden (`NoShow`). A style that takes the fill or the line away gives the shape a pattern of 0,
/// and no mark, so that a fill or a line set later shows.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::model) struct Marks {
    pub(in crate::model) hidden: bool,
}

/// The size of the box the rows are written for, in inches, and whether it was turned a quarter.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Box2 {
    pub(in crate::model) w: f64,
    pub(in crate::model) h: f64,
    pub(in crate::model) quarter: bool,
}

/// A point in shares of the frame, y down.
type Share = (f64, f64);

/// A line from a point to a point.
type Line = (Share, Share);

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

/// The lid and the body of draw.io's old cylinder, `shape=cylinder` with no `size`: the same outline as `cylinder3` with the depth `d` of its lid a fifth of the height, at most 40 px,
/// as the length `MIN(Height*0.2,0.4)` so that a resize keeps it.
fn old_cylinder(cx: &Ctx<'_>) -> Vec<Path> {
    let (w, h) = cx.sides();
    let d = h.times(0.2).min(&Len::px(40.0));
    let low = h.minus(&d);
    let zero = &Len::ZERO;
    let middle = w.times(0.5);
    let two_d = d.times(2.0);
    let arc = |to: Spot, via: Spot| Seg::ArcAt { to, via, rx: middle.clone(), ry: d.clone() };
    vec![
        Path::new(
            true,
            true,
            vec![
                Seg::MoveAt(Spot::new(zero, &d)),
                arc(Spot::new(&w, &d), Spot::new(&middle, zero)),
                Seg::LineAt(Spot::new(&w, &low)),
                arc(Spot::new(zero, &low), Spot::new(&middle, &h)),
                Seg::LineAt(Spot::new(zero, &d)),
            ],
        ),
        Path::new(false, true, vec![Seg::MoveAt(Spot::new(&w, &d)), arc(Spot::new(zero, &d), Spot::new(&middle, &two_d))]),
    ]
}

/// The sides a `partialRectangle` or a `tableRow` keeps, each a line, in the order top, right, bottom, left.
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
        Family::Process => figures::boxes::process2(cx),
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
        Family::OldCylinder => match style.own_value("size") {
            Some(_) => cylinder(px_share(style, 15.0, h).min(0.5)),
            None => old_cylinder(cx),
        },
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
        Family::Swimlane => figures::lane::swimlane(style, &cx.sides(), (w, h), cx.body_filled),
        Family::Cloud
        | Family::SingleArrow
        | Family::DoubleArrow
        | Family::CurlyBracket
        | Family::Module
        | Family::Folder
        | Family::Cube
        | Family::UmlFrame
        | Family::Callout
        | Family::Lifeline
        | Family::Own(_)
        | Family::Floor(_)
        | Family::Mockup(_) => figures::paths(family, cx),
    }
}

/// A point of a path turned by `direction` and mirrored by `flip`, in shares of the box: `south` is a quarter turn clockwise on the page, `west` a half and
/// `north` three quarters, about the centre of the box; the mirror follows the turn.
pub(in crate::model) fn orient(p: (f64, f64), direction: Direction, flip: (bool, bool)) -> (f64, f64) {
    let (x, y) = direction.turned(p);
    (if flip.0 { 1.0 - x } else { x }, if flip.1 { 1.0 - y } else { y })
}

/// The paths of a shape of `family`, turned and mirrored, in shares of the box.
pub(in crate::model) fn paths(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Vec<Path> {
    let mut paths = paths_of(family, cx);
    orient_all(&mut paths, cx, flip);
    paths
}

/// Turns and mirrors the rows of `paths`.
fn orient_all(paths: &mut [Path], cx: &Ctx<'_>, flip: (bool, bool)) {
    if cx.direction == Direction::East && flip == (false, false) {
        return;
    }
    for path in paths {
        for seg in &mut path.segs {
            *seg = seg.oriented(cx.direction, flip);
        }
    }
}

/// The scale of a section as text and as the value it has in a box of `b`, both with the numbers the formula writes.
fn scale_of(scale: Scale, b: Box2) -> (String, f64) {
    let (w, h) = (round9(scale.w), round9(scale.h));
    (format!("MIN(Width*{},Height*{})", Value::number9(w).text(), Value::number9(h).text()), (b.w * w).min(b.h * h))
}

/// The cell of a coordinate of a stencil's point along `side` (`Width` or `Height`) of a box `size` inches long.
fn coord(forms: &mut Forms<'_>, side: &str, size: f64, c: Coord, scale: &(String, f64)) -> Result<Cell, DrawioError> {
    let (k, u) = (round9(c.k), round9(c.u));
    let base = if k == 0.0 {
        None
    } else if k == 1.0 {
        Some(side.to_owned())
    } else if k < 0.0 {
        Some(format!("-{side}*{}", Value::number9(-k).text()))
    } else {
        Some(format!("{side}*{}", Value::number9(k).text()))
    };
    let term = (u != 0.0).then(|| if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, Value::number9(u.abs()).text()) });
    let total = k * size + u * scale.1;
    match (base, term) {
        (None, None) => Ok(Cell::inches(0.0)),
        (Some(base), None) => forms.length(&base, total),
        (None, Some(term)) => forms.length(&if u < 0.0 { format!("-{term}") } else { term }, total),
        (Some(base), Some(term)) => forms.length(&format!("{base}{}{term}", if u < 0.0 { '-' } else { '+' }), total),
    }
}

/// The angle `C` and the ratio `D` of a tilted ellipse as formulas of the box ([`Ratio::Tilted`]), so that a resize draws the stretched ellipse; `None` where the numbers or a box
/// of no height give no formula.
fn tilted(forms: &mut Forms<'_>, (aspect, cross, major): (f64, f64, bool), b: Box2) -> Result<Option<(Cell, Cell)>, DrawioError> {
    // The constants as the formulas write them, so that the cached values are what the formulas give.
    let (aspect, twice, minor) = (round9(aspect), round9(2.0 * cross), round9(2.0 * (1.0 - cross * cross).max(0.0).sqrt()));
    let s = b.w / b.h * aspect;
    if !(s.is_finite() && s > 0.0 && twice != 0.0 && minor > 0.0) {
        return Ok(None);
    }
    let (lean, even) = (twice * s, s * s - 1.0);
    let sum = s * s + 1.0 + (even * even + lean * lean).sqrt();
    let text = format!("(Width/Height*{})", Value::number9(aspect).text());
    let lean_text = format!("({}*{text})", Value::number9(twice).text());
    let sum_text = format!("({text}^2+1+SQRT(({text}^2-1)^2+{lean_text}^2))");
    let minor_text = format!("({}*{text})", Value::number9(minor).text());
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
    let (k, u) = (round9(c.k), round9(c.u));
    if u == 0.0 || size <= 0.0 {
        return Ok(Cell::number(k));
    }
    let term = if u.abs() == 1.0 { scale.0.clone() } else { format!("{}*{}", scale.0, Value::number9(u.abs()).text()) };
    let base = if k == 0.0 { None } else { Some(Value::number9(k).text().to_owned()) };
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
            Ok(Row::indexed(ix, Some(if matches!(free, FreeRow::Move(_)) { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", y)]))
        }
        FreeRow::Quad { c, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c)?;
            Ok(Row::indexed(ix, Some("RelQuadBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb)]))
        }
        FreeRow::Cubic { c1, c2, to } => {
            let (x, y) = share(forms, to)?;
            let (a, bb) = share(forms, c1)?;
            let (c, d) = share(forms, c2)?;
            Ok(Row::indexed(ix, Some("RelCubBezTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Arc { to, via, angle, ratio } => {
            let (x, y) = at(forms, to)?;
            let (a, bb) = at(forms, via)?;
            let kept = if angle == 0.0 { Cell::number(0.0) } else { Cell::angle(angle) };
            let (c, d) = match ratio {
                Ratio::Constant(d) => (kept, Cell::number(d)),
                Ratio::Sides(xs, ys, d) => {
                    let (xs, ys) = (round9(xs), round9(ys));
                    if xs > 0.0 && ys > 0.0 {
                        let source = format!("(Width*{})/(Height*{})", Value::number9(xs).text(), Value::number9(ys).text());
                        (kept, forms.formula(&source, (b.w * xs) / (b.h * ys), None)?)
                    } else {
                        (kept, Cell::number(d))
                    }
                }
                Ratio::Tilted { aspect, cross, major, ratio } => {
                    tilted(forms, (aspect, cross, major), b)?.unwrap_or_else(|| (kept, Cell::number(ratio)))
                }
            };
            Ok(Row::indexed(ix, Some("EllipticalArcTo"), vec![("X", x), ("Y", y), ("A", a), ("B", bb), ("C", c), ("D", d)]))
        }
        FreeRow::Ellipse { centre, a, b: top } => {
            let (x, y) = at(forms, centre)?;
            let (ax, ay) = at(forms, a)?;
            let (cx, cy) = at(forms, top)?;
            Ok(Row::indexed(ix, Some("Ellipse"), vec![("X", x), ("Y", y), ("A", ax), ("B", ay), ("C", cx), ("D", cy)]))
        }
    }
}

/// The `Geometry` sections of `paths`, `IX` from 0, each with its flags (written only when 1, as the `.odg` reader writes them) and its rows from 1.
pub(in crate::model) fn sections(forms: &mut Forms<'_>, paths: &[Path], b: Box2, marks: Marks) -> Result<Vec<Arc<Section>>, DrawioError> {
    let mut out = Vec::with_capacity(paths.len());
    for (n, path) in paths.iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(n).unwrap_or(u32::MAX)));
        for (flag, on) in [("NoFill", !path.fill), ("NoLine", !path.line), ("NoShow", marks.hidden)] {
            if on {
                section.cells.put(flag, Cell::number(1.0));
            }
        }
        for (i, seg) in path.segs.iter().enumerate() {
            section.rows.push(seg.row(forms, u32::try_from(i + 1).unwrap_or(u32::MAX), b)?);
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

/// The corner `Rounding` of a shape of `family` built from `ctx`, in a box of `w` by `h` inches: for the box-shaped outlines a share of the shorter side as a formula,
/// `MIN(Width,Height)*0.15`, or half the `arcSize` in px as a length with `absoluteArcSize=1`; for the polygons half the `arcSize` in px, 10 by default; for a table with a title the
/// radius of a lane of the same title. `None` for no rounding.
pub(in crate::model) fn rounding(forms: &mut Forms<'_>, family: Family, ctx: &Ctx<'_>, (w, h): (f64, f64)) -> Result<Option<Cell>, DrawioError> {
    let style = ctx.style;
    if let Family::Mockup(Mockup::Rrect) = family {
        let px = clamp_px(style.num(Key::RSize).unwrap_or(10.0)).max(0.0);
        return Ok(Some(Cell::inches(px / 100.0)));
    }
    if style.text(Key::Shape) == Some("table") && style.num(Key::StartSize).is_some_and(|start| start > 0.0) {
        return figures::lane::radius(style, &ctx.sides()).map(|radius| radius.cell(forms, w, h)).transpose();
    }
    let Some(radius) = family.corners().and_then(|corners| style.corner(corners)) else { return Ok(None) };
    Ok(Some(match radius {
        Radius::Percent(p) => {
            let share = p / 100.0;
            forms.length(&format!("MIN(Width,Height)*{}", Value::number9(share).text()), w.min(h) * share)?
        }
        Radius::Px(px) => Cell::inches(px / 100.0),
    }))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/figures/outlines/tests.rs"]
mod tests;
