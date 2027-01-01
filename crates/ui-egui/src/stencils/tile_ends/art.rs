//! The mark of a line end that is a master (`BeginArrow` or `EndArrow` 254), from what the page draws at the end of the line.

use super::super::Figure;
use super::super::drawing::{Drawing, Slot};
use super::super::page_paths::{PagePath, page_paths};
use super::{A_MASTER, MAX_LINES, Mark, Piece, UNIT, axes, mark, put_on, sub};
use crate::edit::geom::{P, distance};

/// Puts the marks of the ends that are masters on the open lines of `figure`, the tile of `drawing`: **what the page draws at the end, as large as a tile gives a mark** (the page's unit of a mark on
/// that line is the tile's). `ends` are the numbers of the two ends, and `frame` the box of the drawing in page inches. An end of which the page draws nothing is drawn as the renderer's stand-in is.
pub(in super::super) fn decorate_with_art(figure: &mut Figure, drawing: &Drawing<'_>, frame: (P, P), ends: (u8, u8)) {
    if ends.0 != A_MASTER && ends.1 != A_MASTER {
        return;
    }
    let (begin, end) = arts(figure, drawing, frame).unwrap_or_default();
    let art = |number: u8, art: Option<Mark>| if number == A_MASTER { art.or_else(|| mark(A_MASTER)) } else { None };
    let (begin, end) = (art(ends.0, begin), art(ends.1, end));
    for at in 0..figure.lines.len().min(MAX_LINES) {
        put_on(figure, at, (begin.clone(), end.clone()), UNIT);
    }
}

/// What the page draws at the beginning and at the end of the first line of `figure`, as marks in units of the page's own marks on that line.
fn arts(figure: &Figure, drawing: &Drawing<'_>, frame: (P, P)) -> Option<(Option<Mark>, Option<Mark>)> {
    let part = drawing.parts.iter().find(|part| part.slot == Slot::Line(0))?;
    // The unit of the page's marks: half the length of the Triangle, number 4.
    let unit = diacraft_render::line_end_reach(4, 2, part.item.dress.weight) / 2.0 / drawing.longest;
    let ((first, last), (from_first, from_last)) = axes(figure.lines.first()?).filter(|_| unit > 0.0 && unit.is_finite())?;
    let mut paths = page_paths(drawing.scene, frame);
    for one in &mut paths {
        one.points.iter_mut().for_each(|p| *p = drawing.fitted(*p));
    }
    // The longest stroke is the line itself.
    let shaft = paths.iter().enumerate().filter(|(_, one)| !one.filled).max_by(|a, b| long(a.1).total_cmp(&long(b.1))).map(|(at, _)| at);
    let marks: Vec<&PagePath> = paths.iter().enumerate().filter(|(at, _)| Some(*at) != shaft).map(|(_, one)| one).collect();
    let near = |one: &PagePath, tip: P| one.points.iter().map(|p| distance(*p, tip)).fold(f64::MAX, f64::min);
    let art = |tip: P, other: P, back: P| {
        let pieces: Vec<Piece> = marks.iter().filter(|one| near(one, tip) < near(one, other)).map(|one| piece(one, tip, back, unit)).collect();
        let closed = pieces.iter().filter(|piece| !matches!(piece, Piece::Open(_)));
        let stop = closed.flat_map(|piece| piece.points().iter().map(|p| p.0)).fold(0.0, f64::max);
        (!pieces.is_empty()).then_some(Mark { pieces, stop })
    };
    Some((art(first, last, from_first), art(last, first, from_last)))
}

/// How long a path is.
fn long(one: &PagePath) -> f64 {
    one.points.iter().zip(one.points.iter().skip(1)).map(|(a, b)| distance(*a, *b)).sum()
}

/// `one` as a piece of a mark whose tip is at `tip` and whose body lies along `back`, in units of `unit`.
fn piece(one: &PagePath, tip: P, back: P, unit: f64) -> Piece {
    let map = |p: &P| {
        let v = sub(*p, tip);
        ((v.0 * back.0 + v.1 * back.1) / unit, (v.1 * back.0 - v.0 * back.1) / unit)
    };
    let mut points: Vec<(f64, f64)> = one.points.iter().map(map).collect();
    let closed = points.len() > 3 && one.points.first().zip(one.points.last()).is_some_and(|(a, b)| distance(*a, *b) < 1.0e-6);
    if !closed {
        return Piece::Open(points);
    }
    points.pop();
    if one.filled && one.dark { Piece::Solid(points) } else { Piece::Hollow(points) }
}
