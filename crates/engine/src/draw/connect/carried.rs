//! The path and the label of a one-dimensional shape, carried from the frame the shape had to the one it has, so that they stay where they lie on
//! the page: Reverse Ends turns the frame over (`reverse.rs`), and a line sized by its ends has another one once it leaves a turned group
//! (`draw/group/lift/along.rs`).
//!
//! The rows are read once, moved by a map and written as numbers in the shape's own frame, as a route is (`route/rows.rs`). At most [`MAX_SECTIONS`]
//! sections are read for a shape, each of no more rows than the caller says, within what the caller's call may read; a path with a list of points that
//! cannot be read, or more of them, is left as it is ([`Path::Kept`]).

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, EffectiveRow, FormulaSlot, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value};
use diacraft_geom::GeomRow;
use kurbo::{Affine, Point};

use crate::draw::label;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::rows::{BOW_UNIT, length, plain, polyline_text, put};
use crate::draw::shapeops::{CRow, carry};
use crate::stencil::number_text;

/// The most `Geometry` sections a shape may have to have its path carried.
const MAX_SECTIONS: usize = 16;

/// How far two coordinates, knots or ratios may be and be the same.
pub(in crate::draw) const SAME: f64 = 1.0e-9;

/// One `Geometry` section of a shape as it was, and what it takes to write it again.
pub(in crate::draw) struct OldSection {
    pub(in crate::draw) key: SectionKey,
    pub(in crate::draw) rows: Vec<GeomRow>,
    /// The `IX` of the rows the shape's master gives the section, so that rows the new path does not use do not stay in the merge.
    pub(in crate::draw) inherited: Option<Vec<u32>>,
    /// Whether the last row's `X` was a formula (a file's fixed route has `Width*1` there).
    pub(in crate::draw) follows_width: bool,
}

/// The path of a shape as it was, or why it is kept.
pub(in crate::draw) enum Path {
    /// The sections of the path, in order.
    Sections(Vec<OldSection>),
    /// Left as it is.
    Kept,
}

/// The rows a `Geometry` section is given: its `IX`, the rows, and the `IX` of the rows its master gives it.
pub(in crate::draw) struct NewSection {
    pub(in crate::draw) ix: Option<u32>,
    pub(in crate::draw) rows: Vec<Arc<Row>>,
    pub(in crate::draw) inherited: Option<Vec<u32>>,
}

/// The geometry crate's rows as the path of a shape can be carried: a list of points that cannot be read is not guessed, and an infinite line is carried only where it is
/// alone in its section, as the drawing has it.
fn can_be_carried(rows: &[GeomRow]) -> bool {
    rows.iter().all(|row| match row {
        GeomRow::PolylineTo { polyline, .. } => polyline.is_some(),
        GeomRow::NurbsTo { nurbs, .. } => nurbs.is_some(),
        GeomRow::InfiniteLine { .. } => rows.len() == 1,
        _ => true,
    })
}

/// The point a row of a path ends at, for the rows a path can be carried with.
pub(in crate::draw) fn end_of(row: &CRow) -> Option<Point> {
    match row {
        CRow::Move(to)
        | CRow::Line(to)
        | CRow::Arc { to, .. }
        | CRow::EllipticalArc { to, .. }
        | CRow::Polyline { to, .. }
        | CRow::Nurbs { to, .. } => Some(*to),
        CRow::Ellipse { .. } | CRow::Cubic { .. } | CRow::Quad { .. } | CRow::SplineStart { .. } | CRow::SplineKnot { .. } => None,
    }
}

fn near_point(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < SAME && (a.y - b.y).abs() < SAME
}

/// Whether two rows are the same row, to a billionth.
fn same_row(a: &CRow, b: &CRow) -> bool {
    match (a, b) {
        (CRow::Move(p), CRow::Move(q)) | (CRow::Line(p), CRow::Line(q)) => near_point(*p, *q),
        (CRow::Arc { to, bow }, CRow::Arc { to: to2, bow: bow2 }) => near_point(*to, *to2) && (bow - bow2).abs() < SAME,
        (CRow::EllipticalArc { to, mid, angle, ratio }, CRow::EllipticalArc { to: to2, mid: mid2, angle: angle2, ratio: ratio2 }) => {
            near_point(*to, *to2) && near_point(*mid, *mid2) && (angle - angle2).abs() < SAME && (ratio - ratio2).abs() < SAME
        }
        (CRow::Polyline { to, points }, CRow::Polyline { to: to2, points: points2 }) => {
            near_point(*to, *to2) && points.len() == points2.len() && points.iter().zip(points2).all(|(p, q)| near_point(*p, *q))
        }
        (
            CRow::Nurbs { to, knots, last_knot, degree, points },
            CRow::Nurbs { to: to2, knots: knots2, last_knot: last2, degree: degree2, points: points2 },
        ) => {
            near_point(*to, *to2)
                && (knots.first_knot - knots2.first_knot).abs() < SAME
                && (knots.second_last_knot - knots2.second_last_knot).abs() < SAME
                && (knots.first_weight - knots2.first_weight).abs() < SAME
                && (knots.last_weight - knots2.last_weight).abs() < SAME
                && (last_knot - last2).abs() < SAME
                && (degree - degree2).abs() < SAME
                && points.len() == points2.len()
                && points.iter().zip(points2).all(|(p, q)| near_point(p.0, q.0) && (p.1 - q.1).abs() < SAME && (p.2 - q.2).abs() < SAME)
        }
        (CRow::Ellipse { centre, first, second }, CRow::Ellipse { centre: centre2, first: first2, second: second2 }) => {
            near_point(*centre, *centre2) && near_point(*first, *first2) && near_point(*second, *second2)
        }
        (CRow::Cubic { c1, c2, to }, CRow::Cubic { c1: a2, c2: b2, to: to2 }) => {
            near_point(*c1, *a2) && near_point(*c2, *b2) && near_point(*to, *to2)
        }
        (CRow::Quad { c, to }, CRow::Quad { c: c2, to: to2 }) => near_point(*c, *c2) && near_point(*to, *to2),
        (
            CRow::SplineStart { to, second_knot, first_knot, last_knot, degree },
            CRow::SplineStart { to: to2, second_knot: second2, first_knot: first2, last_knot: last2, degree: degree2 },
        ) => {
            near_point(*to, *to2)
                && (second_knot - second2).abs() < SAME
                && (first_knot - first2).abs() < SAME
                && (last_knot - last2).abs() < SAME
                && (degree - degree2).abs() < SAME
        }
        (CRow::SplineKnot { to, knot }, CRow::SplineKnot { to: to2, knot: knot2 }) => near_point(*to, *to2) && (knot - knot2).abs() < SAME,
        _ => false,
    }
}

pub(in crate::draw) fn same_rows(a: &[CRow], b: &[CRow]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_row(x, y))
}

/// The share `value` is of `size`, for a row whose numbers are shares of the box: 0 for 0 where the box has no extent, and `None` for any other number there.
fn share(value: f64, size: f64) -> Option<f64> {
    if size.abs() < SAME { (value.abs() < SAME).then_some(0.0) } else { Some(value / size) }
}

/// The row `ix` of a path, written as constants in the shape's own frame as a route is (`rows.rs`), in a box of `size`. `follow_width` makes the `X` of the last row
/// `Width*1`, as the last row of a file's fixed route is. A relative Bezier row stays one, its numbers shares of the box. `None` where a share cannot be had.
fn emit_row(i: usize, row: &CRow, follow_width: bool, last: usize, size: P) -> Option<Arc<Row>> {
    let ix = u32::try_from(i.checked_add(1)?).unwrap_or(u32::MAX);
    let (kind, to) = match row {
        CRow::Move(to) => ("MoveTo", *to),
        CRow::Line(to) => ("LineTo", *to),
        CRow::Arc { to, .. } => ("ArcTo", *to),
        CRow::EllipticalArc { to, .. } => ("EllipticalArcTo", *to),
        CRow::Polyline { to, .. } => ("PolylineTo", *to),
        CRow::Nurbs { to, .. } => ("NURBSTo", *to),
        CRow::Ellipse { centre, .. } => ("Ellipse", *centre),
        CRow::SplineStart { to, .. } => ("SplineStart", *to),
        CRow::SplineKnot { to, .. } => ("SplineKnot", *to),
        CRow::Cubic { c1, c2, to } => return relative_row(ix, "RelCubBezTo", &[*to, *c1, *c2], size),
        CRow::Quad { c, to } => return relative_row(ix, "RelQuadBezTo", &[*to, *c], size),
    };
    let mut out = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    let x = if follow_width && i == last && i > 0 {
        Cell::with_formula("Width*1", Some(Value::from_text(&number_text(to.x)))).with_unit("IN")
    } else {
        length(to.x)
    };
    put(&mut out, "X", x);
    put(&mut out, "Y", length(to.y));
    match row {
        CRow::Arc { bow, .. } => put(&mut out, "A", plain(*bow).with_unit(BOW_UNIT)),
        CRow::EllipticalArc { mid, angle, ratio, .. } => {
            put(&mut out, "A", length(mid.x));
            put(&mut out, "B", length(mid.y));
            put(&mut out, "C", plain(*angle));
            put(&mut out, "D", plain(*ratio));
        }
        CRow::Ellipse { first, second, .. } => {
            for (name, value) in [("A", first.x), ("B", first.y), ("C", second.x), ("D", second.y)] {
                put(&mut out, name, length(value));
            }
        }
        CRow::SplineStart { second_knot, first_knot, last_knot, degree, .. } => {
            for (name, value) in [("A", second_knot), ("B", first_knot), ("C", last_knot), ("D", degree)] {
                put(&mut out, name, plain(*value));
            }
        }
        CRow::SplineKnot { knot, .. } => put(&mut out, "A", plain(*knot)),
        CRow::Polyline { points, .. } => {
            let via: Vec<P> = points.iter().map(|p| (p.x, p.y)).collect();
            put(&mut out, "A", Cell::constant(Value::from_text(&polyline_text(&via))).with_unit("POLYLINE"));
        }
        CRow::Nurbs { knots, last_knot, degree, points, .. } => {
            let mut text = format!("NURBS({},{},1,1", number_text(*last_knot), number_text(*degree));
            for (p, knot, weight) in points {
                text.push_str(&format!(",{},{},{},{}", number_text(p.x), number_text(p.y), number_text(*knot), number_text(*weight)));
            }
            text.push(')');
            put(&mut out, "A", plain(knots.second_last_knot));
            put(&mut out, "B", plain(knots.last_weight));
            put(&mut out, "C", plain(knots.first_knot));
            put(&mut out, "D", plain(knots.first_weight));
            put(&mut out, "E", Cell::constant(Value::from_text(&text)).with_unit("NURBS"));
        }
        CRow::Move(_) | CRow::Line(_) | CRow::Cubic { .. } | CRow::Quad { .. } => {}
    }
    Some(Arc::new(out))
}

/// A `RelCubBezTo` or `RelQuadBezTo` row: the end, `X` and `Y`, and then each control point in `A` to `D`, all shares of a box of `size`.
fn relative_row(ix: u32, kind: &str, points: &[Point], size: P) -> Option<Arc<Row>> {
    let mut out = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    let names = ["X", "Y", "A", "B", "C", "D"];
    let numbers = points.iter().flat_map(|p| [share(p.x, size.0), share(p.y, size.1)]);
    for (name, number) in names.into_iter().zip(numbers) {
        put(&mut out, name, plain(number?));
    }
    Some(Arc::new(out))
}

/// The one row of an infinite line through `a` and `b`.
fn infinite_row(a: Point, b: Point) -> Arc<Row> {
    let mut out = Row { ix: Some(1), row_type: Some(Arc::from("InfiniteLine")), ..Row::default() };
    for (name, value) in [("X", a.x), ("Y", a.y), ("A", b.x), ("B", b.y)] {
        put(&mut out, name, length(value));
    }
    Arc::new(out)
}

/// The rows of a carried path, numbered from 1, in a box of `size`.
pub(in crate::draw) fn emit(rows: &[CRow], follow_width: bool, size: P) -> Option<Vec<Arc<Row>>> {
    let last = rows.len().saturating_sub(1);
    rows.iter().enumerate().map(|(i, row)| emit_row(i, row, follow_width, last, size)).collect()
}

pub(in crate::draw) fn finite(rows: &[CRow]) -> bool {
    rows.iter().all(|row| match row {
        CRow::Move(p) | CRow::Line(p) => p.is_finite(),
        CRow::Arc { to, bow } => to.is_finite() && bow.is_finite(),
        CRow::EllipticalArc { to, mid, angle, ratio } => to.is_finite() && mid.is_finite() && angle.is_finite() && ratio.is_finite(),
        CRow::Polyline { to, points } => to.is_finite() && points.iter().all(|p| p.is_finite()),
        CRow::Nurbs { to, points, .. } => to.is_finite() && points.iter().all(|p| p.0.is_finite()),
        CRow::Ellipse { centre, first, second } => centre.is_finite() && first.is_finite() && second.is_finite(),
        CRow::Cubic { c1, c2, to } => c1.is_finite() && c2.is_finite() && to.is_finite(),
        CRow::Quad { c, to } => c.is_finite() && to.is_finite(),
        CRow::SplineStart { to, .. } | CRow::SplineKnot { to, .. } => to.is_finite(),
    })
}

/// The map from the frame a shape had to the frame it has: a point of the old frame, carried to the page by the old pose and back by the new one. A half turn about the
/// pin for a connector whose `Angle` a swap of its ends turned; whatever the poses are, the shape's picture on the page is the same.
pub(in crate::draw) fn transfer(old: &Pose, new: &Pose) -> Affine {
    let at = |p: P| new.down(old.up(p));
    let (origin, x, y) = (at((0.0, 0.0)), at((1.0, 0.0)), at((0.0, 1.0)));
    Affine::new([x.0 - origin.0, x.1 - origin.1, y.0 - origin.0, y.1 - origin.1, origin.0, origin.1])
}

fn inherited_ix(reader: &Reader<'_>, at: &ShapeRef, key: &SectionKey) -> Option<Vec<u32>> {
    let step = reader.resolver().master_step(at).ok().flatten()?;
    let rows = reader.resolver().effective_rows(&SheetRef::Shape(step.shape), key)?;
    Some(rows.iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some(ix) } else { None }).collect())
}

/// Whether the cell `X` of the last row holds a formula of its own.
fn last_x_is_formula(rows: &[EffectiveRow<'_>]) -> bool {
    rows.last()
        .and_then(|row| row.cells.iter().find(|(name, _)| name.as_str() == "X"))
        .is_some_and(|(_, found)| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))))
}

/// Whether a cell of a row holds a formula of its own.
fn holds_formulas(rows: &[EffectiveRow<'_>]) -> bool {
    rows.iter()
        .flat_map(|row| row.cells.iter())
        .any(|(_, found)| found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_))))
}

/// Whether every row says where it ends in numbers, the `X` of the last apart, which may follow `Width`: a route, and no path that follows the size by its formulas.
fn in_numbers(rows: &[EffectiveRow<'_>]) -> bool {
    let last = rows.len().saturating_sub(1);
    rows.iter().enumerate().all(|(place, row)| {
        row.cells.iter().all(|(name, found)| {
            let is_formula = found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)));
            !is_formula || !matches!(name.as_str(), "X" | "Y") || (place == last && name.as_str() == "X")
        })
    })
}

/// The path of the shape at `at`: its `Geometry` sections, each of at most `most` rows, within what the call may read (`budget` is what the call has left). With
/// `numbers_only`, a section whose points follow the size by formulas is passed over, whatever its rows are.
pub(in crate::draw) fn read_path(reader: &Reader<'_>, at: &ShapeRef, most: usize, numbers_only: bool, budget: &mut usize) -> Path {
    let sheet = SheetRef::Shape(at.clone());
    // The count goes over the shape and its master, and a path that was carried before has a section of its own over each it inherits.
    let keys = match reader.resolver().effective_sections_within(&sheet, "Geometry", MAX_SECTIONS * 2) {
        None => return Path::Sections(Vec::new()),
        Some(Ok(keys)) if keys.len() <= MAX_SECTIONS => keys,
        Some(_) => return Path::Kept,
    };
    let mut sections = Vec::with_capacity(keys.len());
    // The outline of a wide arrow follows its route, and is made again when the route's rows are written.
    let outlined = keys.iter().any(|key| crate::draw::connectors::block::is_outline(reader, at, key.ix));
    for key in keys.into_iter().filter(|key| !outlined || key.ix == Some(0)) {
        let room = most.min(*budget);
        let rows = match reader.resolver().effective_rows_within(&sheet, &key, room) {
            None => continue,
            Some(Err(_)) => return Path::Kept,
            Some(Ok(rows)) => rows,
        };
        *budget = budget.saturating_sub(rows.len());
        if numbers_only && !in_numbers(&rows) {
            continue;
        }
        let (geom, skipped) = diacraft_render::geom_rows(&rows);
        if skipped > 0 || !can_be_carried(&geom) {
            // Rows that follow the size by a formula go on following it, whether they can be read or not.
            if numbers_only && holds_formulas(&rows) {
                continue;
            }
            return Path::Kept;
        }
        let inherited = inherited_ix(reader, at, &key);
        sections.push(OldSection { key, rows: geom, inherited, follows_width: last_x_is_formula(&rows) });
    }
    Path::Sections(sections)
}

/// The sections a path is given when `rows_of` says how the rows of each go, from the rows as they are held and the rows carried by `map` from a shape
/// of `size`. `now` is the size the shape has now: its width is what the `X` of a last row that followed it goes on following when it ends there, and a
/// relative row is written as shares of it. A section whose rows come out as they are held is left, with its formulas. An infinite line is carried by its
/// two points, and no `rows_of` changes it. `None` when a row cannot be carried.
pub(in crate::draw) fn carried_sections<'s>(
    sections: impl IntoIterator<Item = &'s OldSection>,
    size: P,
    map: Affine,
    now: P,
    rows_of: impl Fn(Vec<CRow>) -> Option<Vec<CRow>>,
) -> Option<Vec<NewSection>> {
    let mut out = Vec::new();
    let across = now.0;
    for section in sections {
        if let [GeomRow::InfiniteLine { x, y, other_x, other_y }] = section.rows.as_slice() {
            let (a, b) = (Point::new(*x, *y), Point::new(*other_x, *other_y));
            let (to_a, to_b) = (map * a, map * b);
            if !to_a.is_finite() || !to_b.is_finite() {
                return None;
            }
            if !(near_point(a, to_a) && near_point(b, to_b)) {
                out.push(NewSection { ix: section.key.ix, rows: vec![infinite_row(to_a, to_b)], inherited: section.inherited.clone() });
            }
            continue;
        }
        let stored = carry(&section.rows, size, Affine::IDENTITY);
        let carried = carry(&section.rows, size, map);
        if !finite(&stored) || !finite(&carried) {
            return None;
        }
        let want = rows_of(carried)?;
        if same_rows(&stored, &want) {
            continue;
        }
        let ends_at_width = want.last().and_then(end_of).is_some_and(|last| (last.x - across).abs() < SAME * across.abs().max(1.0));
        out.push(NewSection {
            ix: section.key.ix,
            rows: emit(&want, section.follows_width && ends_at_width, now)?,
            inherited: section.inherited.clone(),
        });
    }
    Some(out)
}

/// The cells that put the middle of the label of `sheet` at `at`, a point of the shape's frame, each with the number it is to hold: those that hold
/// another. A pin that a formula drives keeps it, and its number goes where [`label::pin_cell`] says, as a reroute writes it.
pub(in crate::draw) fn label_pins(reader: &Reader<'_>, sheet: &SheetRef, at: Point) -> Vec<(CellAddr, f64)> {
    let pins = label::PINS.into_iter().zip([at.x, at.y]);
    pins.filter_map(|((name, creation), want)| Some((label::pin_cell(reader, sheet, name, creation)?, want)))
        .filter(|(addr, want)| want.is_finite() && (reader.addr_number(sheet, addr) - want).abs() > SAME)
        .collect()
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/connect/carried/kani_proofs.rs"]
mod kani_proofs;
