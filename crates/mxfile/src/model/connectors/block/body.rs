//! The outline of a block along the points of a route (S-R44), row by row: each cell a formula and the number it gives. The places are adapted from draw.io's
//! `mxArrowConnector.js`, `mxArrow.js` and `Shapes.js` (`docs/provenance.md`).
//!
//! **The `Scratch` rows.** Row 1 has the begin head's length and half its width, half the body's width and the line's weight; row 2 the end head's length and half its width. Row *n* + 2
//! is for point *n* of the route: `A` the direction of the leg that begins there, `B` and `C` the way from the point to the left corner of a body of half a width of 1, and `D`, at a bend,
//! what the corner divides by.

use std::sync::Arc;

use diacraft_doc::{Cell, Row};

use super::route_point::RoutePoint;
use super::{Block, Drawn, KIND_ROW, Kind, Now, WIDTH_ROW};

/// The least that a corner divides by, so that a sharp bend has no endless corner; more where the bends are round (S-R44).
const LEAST: f64 = 0.06;
const LEAST_ROUND: f64 = 0.1;

/// The least turn at a bend, in radians, that is rounded: a route that goes on almost straight has no corner to round.
const LEAST_TURN: f64 = 0.01;

/// A length that the body grows by once the line is wider than this: one px, in inches.
const PX: f64 = 0.01;

/// Where a point of an end of the outline lies across the leg.
#[derive(Clone, Copy, PartialEq)]
enum Across {
    /// The tip of the head, on the route.
    Tip,
    /// The side of the body.
    Inner,
    /// The side of the head.
    Outer,
}

/// The outline of a block along the points of a route.
pub(super) struct Body<'b> {
    kind: Kind,
    points: &'b [RoutePoint],
    /// The direction of each leg, in radians.
    legs: Vec<f64>,
    /// For each point the way to the left corner of a body of half a width of 1.
    sides: Vec<(f64, f64)>,
    /// What the corner at each point divides by, and the least of it.
    corners: Vec<(f64, f64)>,
    /// Whether the outer side of the bend at each point is round, and that side is the left one.
    round: Vec<Option<bool>>,
    now: Now,
    line: f64,
    half: f64,
    /// The length of each head and half its width.
    heads: [(f64, f64); 2],
    /// The rows made so far.
    out: Vec<Arc<Row>>,
}

/// A term: its text in a formula, and its number.
type Term = (String, f64);

impl<'b> Body<'b> {
    /// The outline of `block` along `points`, its bends round where `rounded` says so. `None` for fewer than two points.
    pub(super) fn new(block: &Block, points: &'b [RoutePoint], now: Now, rounded: bool) -> Option<Body<'b>> {
        let legs: Vec<f64> = points.windows(2).filter_map(|leg| leg.first().zip(leg.last())).map(|(a, b)| direction(a.at, b.at)).collect();
        let last = *legs.last()?;
        let line = block.line(now);
        let half = (block.width + (line - PX).max(0.0)) / 2.0;
        let mut index = 0;
        let heads = block.heads.map(|head| {
            let shown = now.arrows.get(index).copied().unwrap_or(false);
            index += 1;
            if shown { (head.size * 3.0 + line, half + (head.width + line) / 2.0) } else { (0.0, half) }
        });
        let (mut sides, mut corners, mut round) = (Vec::new(), Vec::new(), Vec::new());
        for at in 0..points.len() {
            let after = legs.get(at).copied().unwrap_or(last);
            let before = at.checked_sub(1).and_then(|k| legs.get(k)).copied().unwrap_or(after);
            let turn = (after - before).sin();
            let is_bend = at > 0 && at < legs.len();
            let rounds = rounded && is_bend && turn.abs() > LEAST_TURN;
            let least = if rounds { LEAST_ROUND } else { LEAST };
            let across = ((after - before) / 2.0).cos();
            let corner = if is_bend {
                let side = if across < 0.0 { -1.0 } else { 1.0 };
                side * across.abs().max(least)
            } else {
                1.0
            };
            let middle = (before + after) / 2.0;
            sides.push((-middle.sin() / corner, middle.cos() / corner));
            corners.push((corner, least));
            // A turn to the right has its outer side at the left.
            round.push(rounds.then_some(turn < 0.0));
        }
        Some(Body { kind: block.kind, points, legs, sides, corners, round, now, line, half, heads, out: Vec::new() })
    }

    /// The rows of the outline and of what they are worked out from.
    pub(super) fn drawn<E>(mut self, mut make: impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>) -> Result<Drawn, E> {
        let make = &mut make;
        let scratch = self.scratch(make)?;
        let last = self.points.len().saturating_sub(1);
        if self.kind == Kind::Link {
            self.side(make, true, (0, last))?;
            self.side(make, false, (0, last))?;
        } else {
            self.closed(make, last)?;
        }
        let no_show =
            if self.has_length() { make("Geometry1.NoShow", f64::from(u8::from(self.now.hidden)), Some("BOOL"))? } else { Cell::number(1.0) };
        let handle = self.handle(make)?;
        Ok(Drawn { scratch, outline: self.out, no_show, handle })
    }

    /// Whether the route goes anywhere: draw.io draws nothing of a connector whose first leg has no length.
    fn has_length(&self) -> bool {
        self.points.windows(2).any(|leg| leg.first().zip(leg.last()).is_some_and(|(a, b)| a.at != b.at))
    }

    /// The closed outline of an arrow: from the tip or the middle of the begin along the left side, round the end, and back along the right side.
    fn closed<E>(&mut self, make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>, last: usize) -> Result<(), E> {
        self.end(make, true, Across::Tip, true)?;
        self.end(make, true, Across::Outer, true)?;
        self.end(make, true, Across::Inner, true)?;
        for at in 1..last {
            self.bend(make, at, true)?;
        }
        self.end(make, false, Across::Inner, true)?;
        self.end(make, false, Across::Outer, true)?;
        self.end(make, false, Across::Tip, true)?;
        self.end(make, false, Across::Outer, false)?;
        self.end(make, false, Across::Inner, false)?;
        for at in (1..last).rev() {
            self.bend(make, at, false)?;
        }
        self.end(make, true, Across::Inner, false)?;
        self.end(make, true, Across::Outer, false)?;
        let start = self.out.first().map_or((0.0, 0.0), |row| {
            let number = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0);
            (number("X"), number("Y"))
        });
        self.line_to(make, ("Geometry2.X1".to_owned(), start.0), ("Geometry2.Y1".to_owned(), start.1))
    }

    /// One side of a pair of lines, the left one from the begin to the end and the right one back.
    fn side<E>(
        &mut self,
        make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>,
        left: bool,
        (first, last): (usize, usize),
    ) -> Result<(), E> {
        let begins = self.out.len();
        for step in first..=last {
            self.bend(make, if left { step } else { last.saturating_sub(step) }, left)?;
        }
        if let Some(row) = self.out.get_mut(begins) {
            Arc::make_mut(row).row_type = Some(Arc::from("MoveTo"));
        }
        Ok(())
    }

    /// The measures and the points of the route: the rows of the `Scratch` section.
    fn scratch<E>(&self, make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>) -> Result<Vec<Arc<Row>>, E> {
        let length = Some("IN");
        let mut rows = Vec::with_capacity(self.points.len().saturating_add(2));
        for ((ix, end), (long, half)) in (0u32..).zip(["Begin", "End"]).zip(self.heads) {
            let mut cells = vec![
                ("A", make(&format!("IF({end}Arrow=0,0,User.{KIND_ROW}{end}Size*3+Scratch.D1)"), long, length)?),
                ("B", make(&format!("Scratch.C1+IF({end}Arrow=0,0,(User.{KIND_ROW}{end}Width+Scratch.D1)/2)"), half, length)?),
            ];
            if ix == 0 {
                cells.push(("C", make(&format!("(User.{WIDTH_ROW}+MAX(0,Scratch.D1-{PX} in))/2"), self.half, length)?));
                cells.push((
                    "D",
                    match self.kind {
                        Kind::Straight => Cell::inches(0.0),
                        Kind::Arrow | Kind::Link => make("LineWeight*ThePage!DrawingScale/ThePage!PageScale", self.line, length)?,
                    },
                ));
            }
            rows.push(Row::indexed(ix, None, cells));
        }
        for (at, ((ix, side), (corner, least))) in (2u32..).zip(&self.sides).zip(&self.corners).enumerate() {
            let here = row_of(at);
            let mut cells = Vec::with_capacity(4);
            if let (Some(leg), Some(a), Some(b)) = (self.legs.get(at), self.points.get(at), self.points.get(at.saturating_add(1))) {
                cells.push(("A", make(&format!("ATAN2({}-{},{}-{})", b.y, a.y, b.x, a.x), *leg, Some("DEG"))?));
            }
            let is_bend = at > 0 && at < self.legs.len();
            let before = here.saturating_sub(1);
            let (x, y) = if is_bend {
                let half = format!("COS((Scratch.A{here}-Scratch.A{before})/2)");
                cells.push(("D", make(&format!("IF({half}<0,-1,1)*MAX(ABS({half}),{least})"), *corner, None)?));
                let middle = format!("(Scratch.A{before}+Scratch.A{here})/2");
                (format!("-SIN({middle})/Scratch.D{here}"), format!("COS({middle})/Scratch.D{here}"))
            } else {
                let leg = if at == 0 { here } else { before };
                (format!("-SIN(Scratch.A{leg})"), format!("COS(Scratch.A{leg})"))
            };
            cells.push(("B", make(&x, side.0, None)?));
            cells.push(("C", make(&y, side.1, None)?));
            rows.push(Row::indexed(ix, None, cells));
        }
        Ok(rows)
    }

    /// A line to a point of the outline at the begin (else at the end), on the left side (else on the right).
    fn end<E>(
        &mut self,
        make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>,
        begin: bool,
        across: Across,
        left: bool,
    ) -> Result<(), E> {
        let last = self.points.len().saturating_sub(1);
        let (at, leg, measures) = if begin { (0, 0, 1) } else { (last, last.saturating_sub(1), 2) };
        let (Some(point), Some(&angle), Some(&side)) = (self.points.get(at), self.legs.get(leg), self.sides.get(at)) else { return Ok(()) };
        let (long, wide) = if begin { self.heads[0] } else { self.heads[1] };
        // An outline keeps half its line's weight clear of the ends of the route.
        let (along, far) = match across {
            Across::Tip => ("Scratch.D1/2".to_owned(), self.line / 2.0),
            Across::Inner | Across::Outer => (format!("(Scratch.D1/2+Scratch.A{measures})"), self.line / 2.0 + long),
        };
        let (forth, on) = sign(begin);
        let ((plus, to), leg, here) = (sign(left), row_of(leg), row_of(at));
        let mut x = (format!("{}{forth}{along}*COS(Scratch.A{leg})", point.x), point.at.0 + on * far * angle.cos());
        let mut y = (format!("{}{forth}{along}*SIN(Scratch.A{leg})", point.y), point.at.1 + on * far * angle.sin());
        let out = match across {
            Across::Tip => None,
            Across::Inner => Some(("Scratch.C1".to_owned(), self.half)),
            Across::Outer => Some((format!("Scratch.B{measures}"), wide)),
        };
        if let Some((name, width)) = out {
            x = (format!("{}{plus}{name}*Scratch.B{here}", x.0), x.1 + to * width * side.0);
            y = (format!("{}{plus}{name}*Scratch.C{here}", y.0), y.1 + to * width * side.1);
        }
        self.line_to(make, x, y)
    }

    /// The left side (else the right one) at the point `at`: its corner, or the round of it where the bend is round and the side is the outer one. The left side goes from the begin to
    /// the end, and the right one back.
    fn bend<E>(&mut self, make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>, at: usize, left: bool) -> Result<(), E> {
        let (Some(point), Some(&side)) = (self.points.get(at), self.sides.get(at)) else { return Ok(()) };
        let here = row_of(at);
        let ((plus, to), (minus, from)) = (sign(left), sign(!left));
        if self.round.get(at).copied().flatten() != Some(left) {
            let x = (format!("{}{plus}Scratch.C1*Scratch.B{here}", point.x), point.at.0 + to * self.half * side.0);
            let y = (format!("{}{plus}Scratch.C1*Scratch.C{here}", point.y), point.at.1 + to * self.half * side.1);
            return self.line_to(make, x, y);
        }
        let leg = |k: usize| (row_of(k), self.legs.get(k).copied().unwrap_or(0.0));
        let (before, after) = (leg(at.saturating_sub(1)), leg(at));
        // The round begins and ends straight across the body from its inner corner.
        let across = |(row, angle): (usize, f64)| -> (Term, Term) {
            (
                (
                    format!("{}{minus}Scratch.C1*(Scratch.B{here}+2*SIN(Scratch.A{row}))", point.x),
                    point.at.0 + from * self.half * (side.0 + 2.0 * angle.sin()),
                ),
                (
                    format!("{}{minus}Scratch.C1*(Scratch.C{here}-2*COS(Scratch.A{row}))", point.y),
                    point.at.1 + from * self.half * (side.1 - 2.0 * angle.cos()),
                ),
            )
        };
        let (first, second) = if left { (before, after) } else { (after, before) };
        let ((x1, y1), (x2, y2)) = (across(first), across(second));
        // The middle of draw.io's curve, whose control point is the outer corner.
        let ((a, one), (b, two)) = (before, after);
        let mid = (
            (
                format!("{}{minus}Scratch.C1*(SIN(Scratch.A{a})+SIN(Scratch.A{b}))/2", point.x),
                point.at.0 + from * self.half * (one.sin() + two.sin()) / 2.0,
            ),
            (
                format!("{}{plus}Scratch.C1*(COS(Scratch.A{a})+COS(Scratch.A{b}))/2", point.y),
                point.at.1 + to * self.half * (one.cos() + two.cos()) / 2.0,
            ),
        );
        self.line_to(make, x1, y1)?;
        let mut length = |(text, n): &Term| make(text, *n, Some("IN"));
        let cells = vec![
            ("X", length(&x2)?),
            ("Y", length(&y2)?),
            ("A", length(&mid.0)?),
            ("B", length(&mid.1)?),
            ("C", Cell::angle(0.0)),
            ("D", Cell::number(1.0)),
        ];
        self.push("EllipticalArcTo", cells);
        Ok(())
    }

    /// A line to a place; the first row of the section is a move.
    fn line_to<E>(&mut self, make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>, x: Term, y: Term) -> Result<(), E> {
        let cells = vec![("X", make(&x.0, x.1, Some("IN"))?), ("Y", make(&y.0, y.1, Some("IN"))?)];
        self.push(if self.out.is_empty() { "MoveTo" } else { "LineTo" }, cells);
        Ok(())
    }

    fn push(&mut self, kind: &str, cells: Vec<(&str, Cell)>) {
        let ix = u32::try_from(self.out.len()).unwrap_or(u32::MAX).saturating_add(1);
        self.out.push(Row::indexed(ix, Some(kind), cells));
    }

    /// The cells of the place of the handle that changes the width.
    fn handle<E>(&self, make: &mut impl FnMut(&str, f64, Option<&str>) -> Result<Cell, E>) -> Result<[(&'static str, Cell); 4], E> {
        let (Some(a), Some(b), Some(&angle)) = (self.points.first(), self.points.get(1), self.legs.first()) else {
            return Ok(["X", "Y", "XDyn", "YDyn"].map(|name| (name, Cell::inches(0.0))));
        };
        let x = a.at.0 + (b.at.0 - a.at.0) / 4.0 - self.half * angle.sin();
        let y = a.at.1 + (b.at.1 - a.at.1) / 4.0 + self.half * angle.cos();
        Ok([
            ("X", make(&format!("{0}+({1}-{0})/4+Scratch.C1*Scratch.B3", a.x, b.x), x, Some("IN"))?),
            ("Y", make(&format!("{0}+({1}-{0})/4+Scratch.C1*Scratch.C3", a.y, b.y), y, Some("IN"))?),
            ("XDyn", make(&format!("Controls.{WIDTH_ROW}"), x, Some("IN"))?),
            ("YDyn", make(&format!("Controls.{WIDTH_ROW}.Y"), y, Some("IN"))?),
        ])
    }
}

/// The number of the `Scratch` row of the point at `at`.
fn row_of(at: usize) -> usize {
    at.saturating_add(3)
}

/// `n` with its sign as a formula adds it: `+` or `-`.
fn sign(positive: bool) -> (char, f64) {
    if positive { ('+', 1.0) } else { ('-', -1.0) }
}

/// The direction from `a` to `b`, 0 for two places that are one.
fn direction(a: (f64, f64), b: (f64, f64)) -> f64 {
    let angle = (b.1 - a.1).atan2(b.0 - a.0);
    if angle.is_finite() { angle } else { 0.0 }
}
