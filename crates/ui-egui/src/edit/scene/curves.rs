//! The curves of an outline: an ellipse, walked for every reading, and the curves of rows, followed as the page draws them.

mod budget;

use std::cell::Cell;

use diacraft_engine::doc::{EffectiveRow, SectionKey, SheetRef};
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::{Bound, DrawStep, GeomRow, RunJoin, build_paths_bounded, build_row_draws};
use diacraft_render::round_corners;
use kurbo::{BezPath, CubicBez, ParamCurve, PathEl, Point, QuadBez, Size};

pub(super) use self::budget::Budget;
use super::{ELLIPSE_SEGMENTS, MAX_ROWS};
use crate::edit::geom::P;

/// The most points that the curves of a tile add to its outlines: twice what a tile draws.
const MOST_POINTS: usize = 40_000;
/// The most points that the curves of a page's scene add to its outlines: as many as it reads vertices of `PolylineTo` rows.
const MOST_PAGE_POINTS: usize = 1_000_000;
/// The most multiplications the splines of one scene may spend (one evaluation of a degree 3 curve costs about 32).
const MOST_WORK: u64 = 20_000_000;
/// The most bytes of `NURBS` constructors (`E`) one scene reads.
const MOST_TEXT: usize = 4 * 1024 * 1024;
/// The most that one curve of a page's scene takes of each. A scene with this much left has had room for every curve read before, which is what lets a read be kept (`carry.rs`).
const MOST_OF_A_CURVE: Budget = Budget { points: 4_096, work: 1_000_000, text: 256 * 1024 };
/// The most that the paths of one section, as the page draws them, take: its points are the elements of the two paths.
const MOST_OF_A_SECTION: Budget = Budget { points: 8_192, work: 1_000_000, text: 256 * 1024 };

/// How far a straight piece may stand from its curve in a tile, as a share of the longer side of the shape, or of the curve where it reaches farther: a tenth of a pixel in a tile of 200.
const SAG: f64 = 5.0e-4;
/// The most straight pieces that one segment of a curve is cut into in a tile.
const MOST_PIECES: u32 = 64;
/// How far a straight piece may stand off under the pointer, which is met within pixels of a line: two thousandths of the side.
const PAGE_SAG: f64 = 2.0e-3;
/// The most straight pieces that one segment of a curve is cut into under the pointer.
const PAGE_PIECES: u32 = 8;
const TILE: Grain = Grain { sag: SAG, pieces: MOST_PIECES };
const PAGE: Grain = Grain { sag: PAGE_SAG, pieces: PAGE_PIECES };

/// How finely a curve is cut: how far a piece may stand off it, as a share of the side, and the most pieces of one segment.
#[derive(Clone, Copy)]
struct Grain {
    sag: f64,
    pieces: u32,
}

/// What the readings of one scene may still follow of the curves of its rows. **A tile follows every kind of curve that the page draws** (`Scene::build_all`, `Scene::begin_all`). **The pointer's
/// scene follows cubic and quadratic rows, splines and `NURBS` rows, in at most [`PAGE_PIECES`] pieces a segment**; it takes an arc as a straight piece to where it ends. The pieces are what a
/// picture of the shape is drawn from. A click is measured against the curves themselves ([`Curves::exact`]).
pub(super) struct Curves {
    points: Cell<usize>,
    work: Cell<u64>,
    text: Cell<usize>,
    /// How many curves were not followed while the room was short, for a read that is kept.
    refused: Cell<usize>,
    tile: bool,
    /// The most that one read takes of each, which the room has to hold to be ample.
    most_one: Budget,
}

impl Curves {
    /// The room of a scene, read for a `tile` or for the pointer.
    pub(super) fn of(tile: bool) -> Self {
        let points = if tile { MOST_POINTS } else { MOST_PAGE_POINTS };
        Curves {
            points: Cell::new(points),
            work: Cell::new(MOST_WORK),
            text: Cell::new(MOST_TEXT),
            refused: Cell::new(0),
            tile,
            most_one: MOST_OF_A_CURVE,
        }
    }

    /// The room of the paths that a click is measured against ([`Curves::exact`]), apart from the room of the pieces, so that neither shortens what the other reaches.
    pub(super) fn of_true_paths() -> Self {
        Curves { most_one: MOST_OF_A_SECTION, ..Curves::of(false) }
    }

    pub(super) fn is_tile(&self) -> bool {
        self.tile
    }

    /// The room that is left.
    pub(super) fn left(&self) -> Budget {
        Budget { points: self.points.get(), work: self.work.get(), text: self.text.get() }
    }

    pub(super) fn refused(&self) -> usize {
        self.refused.get()
    }

    /// Whether what is left is enough for any curve.
    pub(super) fn is_ample(&self) -> bool {
        self.left().holds(self.most_one)
    }

    /// Whether a read that took `taken`, and was short of nothing, would be short of nothing now.
    pub(super) fn spares(&self, taken: Budget) -> bool {
        self.left().holds(taken.plus(self.most_one))
    }

    /// Takes what a read that is kept took.
    pub(super) fn take(&self, taken: Budget) {
        self.set(self.left().less(taken));
    }

    /// Gives back what a read took.
    pub(super) fn give(&self, taken: Budget) {
        self.set(self.left().plus(taken));
    }

    fn set(&self, left: Budget) {
        self.points.set(left.points);
        self.work.set(left.work);
        self.text.set(left.text);
    }

    /// The most one curve may take: all there is for a tile.
    fn most_of_a_curve(&self) -> Budget {
        if self.tile { Budget { points: MOST_POINTS, work: MOST_WORK, text: MOST_TEXT } } else { MOST_OF_A_CURVE }
    }

    /// Adds to the path under way (`path`, and in `held` how many of its points are past what its rows count for) the curve that the first of `rows` draws from the path's end, as the page draws
    /// it. → How many of the rows after it are the same curve's: the knots of a spline. `None` for a row that is left to the caller: one that draws no curve that this scene follows, an arc of
    /// an ellipse that lies along the shape's axes (which every reading walks), a spline that the page breaks or cannot draw, and a curve past the room.
    pub(super) fn follow(
        &self,
        worked: &Worked<'_>,
        of: (&SheetRef, &SectionKey),
        rows: &[EffectiveRow<'_>],
        path: (&mut Vec<P>, &mut usize),
        size: (f64, f64),
    ) -> Option<usize> {
        let (row, after) = rows.split_first()?;
        let knots = match row.row_type.as_deref()? {
            "SplineStart" => after.iter().take(MAX_ROWS).take_while(|row| row.row_type.as_deref() == Some("SplineKnot")).count(),
            "RelCubBezTo" | "RelQuadBezTo" | "NURBSTo" => 0,
            "ArcTo" | "EllipticalArcTo" | "RelEllipticalArcTo" if self.tile => 0,
            _ => return None,
        };
        let short = !self.is_ample();
        let added = self.append(worked, of, rows.get(..=knots)?, path, size);
        if added.is_none() && short {
            self.refused.set(self.refused.get().saturating_add(1));
        }
        added.map(|()| knots)
    }

    /// The two paths of a section whose `rows` hold a curve, or whose straight corners `rounding` (in drawing units) turns into arcs, **as the page draws them**: what it strokes and the ring it fills,
    /// in the shape's own frame. `None` for a section that is straight all over, whose pieces are the paths themselves, and for one past the room.
    pub(super) fn exact(
        &self,
        worked: &Worked<'_>,
        (sheet, key): (&SheetRef, &SectionKey),
        rows: &[EffectiveRow<'_>],
        (width, height): (f64, f64),
        rounding: f64,
    ) -> Option<(BezPath, BezPath)> {
        let kinds = move || rows.iter().filter_map(|row| Some((row, row.row_type.as_deref()?)));
        if rounding <= 0.0 && !kinds().any(|(_, kind)| draws_a_curve(kind)) {
            return None;
        }
        let text = kinds().map(|(row, kind)| constructor_cell(kind).map_or(0, |cell| constructor_bytes(row, cell))).fold(0, usize::saturating_add);
        let most = self.most_one;
        if text > most.text || text > self.text.get() {
            self.refused.set(self.refused.get().saturating_add(1));
            return None;
        }
        self.text.set(self.text.get().saturating_sub(text));
        let (geometry, _) = worked.geom_rows(sheet, key, rows);
        let bound = Bound { curve_work: self.work.get().min(most.work), path_elements: self.points.get().min(most.points) };
        let built = build_paths_bounded(&geometry, Size::new(width, height), RunJoin::StraightEdge, bound);
        let spent = built.as_ref().map_or(bound.curve_work, |built| built.curve_work);
        self.work.set(self.work.get().saturating_sub(spent));
        let Ok(built) = built else {
            self.refused.set(self.refused.get().saturating_add(1));
            return None;
        };
        let taken = built.stroke.elements().len().saturating_add(built.fill.elements().len());
        self.points.set(self.points.get().saturating_sub(taken));
        let rounded = |path: BezPath| if rounding > 0.0 { round_corners(&path, rounding) } else { path };
        let (stroke, fill) = (rounded(built.stroke), rounded(built.fill));
        (holds_a_curve(&stroke) || holds_a_curve(&fill)).then_some((stroke, fill))
    }

    /// Adds the curve of `rows` to the path, out of the room.
    fn append(
        &self,
        worked: &Worked<'_>,
        (sheet, key): (&SheetRef, &SectionKey),
        rows: &[EffectiveRow<'_>],
        (path, held): (&mut Vec<P>, &mut usize),
        size: (f64, f64),
    ) -> Option<()> {
        let most = self.most_of_a_curve();
        let room = self.points.get().min(most.points);
        let pen = path.last().map(|pen| Point::new(pen.0, pen.1)).filter(|_| room > 0)?;
        let text = constructor_bytes(rows.first()?, "E");
        if text > most.text {
            return None;
        }
        self.text.set(self.text.get().checked_sub(text)?);
        let (curve, left_out) = worked.geom_rows(sheet, key, rows);
        let along_the_axes = matches!(curve.first(), Some(GeomRow::EllipticalArcTo { angle, .. }) if angle.abs() < 1.0e-9);
        if left_out > 0 || along_the_axes {
            return None;
        }
        let steps = self.drawn(pen, curve, size)?;
        let grain = if self.tile { TILE } else { PAGE };
        let points = walked(pen, &steps, size.0.abs().max(size.1.abs()), room, grain)?;
        self.points.set(self.points.get().saturating_sub(points.len()));
        *held = held.saturating_add(points.len());
        path.extend(points);
        Some(())
    }

    /// The steps that `curve`, the rows of one curve, makes from `pen`, by the page's own rules. `None` for one past the room, which takes all the work one curve may take: what it spent is not told.
    fn drawn(&self, pen: Point, curve: Vec<GeomRow>, (width, height): (f64, f64)) -> Option<Vec<DrawStep>> {
        let rows: Vec<GeomRow> = std::iter::once(GeomRow::MoveTo { x: pen.x, y: pen.y }).chain(curve).collect();
        let most = self.most_of_a_curve();
        let bound = Bound { curve_work: self.work.get().min(most.work), path_elements: self.points.get().min(most.points) };
        let drawn = build_row_draws(&rows, Size::new(width, height), bound);
        let spent = drawn.as_ref().map_or(bound.curve_work, |drawn| drawn.curve_work);
        self.work.set(self.work.get().saturating_sub(spent));
        drawn.ok()?.rows.into_iter().nth(1).map(|curve| curve.steps)
    }
}

/// Whether a row of this kind, when its curve is not followed, is a straight piece to where it ends.
pub(super) fn ends_a_piece(kind: &str) -> bool {
    matches!(
        kind,
        "LineTo"
            | "RelLineTo"
            | "PolylineTo"
            | "ArcTo"
            | "EllipticalArcTo"
            | "RelEllipticalArcTo"
            | "RelCubBezTo"
            | "RelQuadBezTo"
            | "NURBSTo"
            | "SplineStart"
            | "SplineKnot"
    )
}

/// An ellipse as a closed path: its centre, a point on its right and a point on its top, taken as axis-aligned. **The first point is repeated at the end**, as the corners of a polygon
/// are (a tile draws a path that comes back to where it began as an outline, and one that does not as a line with a gap in it).
pub(super) fn ellipse(x: f64, y: f64, a: f64, d: f64) -> Vec<P> {
    let (rx, ry) = ((a - x).abs(), (d - y).abs());
    let mut points: Vec<P> = (0..ELLIPSE_SEGMENTS)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / ELLIPSE_SEGMENTS as f64;
            (x + rx * angle.cos(), y + ry * angle.sin())
        })
        .collect();
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    points
}

/// Whether a row of this kind draws a curve.
fn draws_a_curve(kind: &str) -> bool {
    matches!(kind, "ArcTo" | "EllipticalArcTo" | "RelEllipticalArcTo" | "Ellipse" | "RelCubBezTo" | "RelQuadBezTo" | "NURBSTo" | "SplineStart")
}

/// The cell of a row of this kind that holds a constructor, whose text is read whole.
fn constructor_cell(kind: &str) -> Option<&'static str> {
    match kind {
        "NURBSTo" => Some("E"),
        "PolylineTo" => Some("A"),
        _ => None,
    }
}

/// Whether `path` holds a curve.
fn holds_a_curve(path: &BezPath) -> bool {
    path.elements().iter().any(|element| matches!(element, PathEl::QuadTo(..) | PathEl::CurveTo(..)))
}

/// The bytes of the constructor that the cell `name` of `row` holds as saved, which is read whole: 0 for a row with none.
fn constructor_bytes(row: &EffectiveRow<'_>, name: &str) -> usize {
    let found = row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| found.value.cell);
    found.and_then(|cell| cell.value.as_ref()).map_or(0, |value| value.text().len())
}

/// The points after `pen` of the curve that `steps` draw from it, on a shape whose longer side is `side`, cut as `grain` says. `None` for a curve with a gap, for one of more than `room`
/// points, and for one of numbers so great that a point of it is none (a path with such a point is not drawn at all).
fn walked(pen: Point, steps: &[DrawStep], side: f64, room: usize, grain: Grain) -> Option<Vec<P>> {
    let far = steps.iter().map(|step| match *step {
        DrawStep::Jump(to) | DrawStep::Line(to) | DrawStep::Quad(_, to) | DrawStep::Cubic(_, _, to) => (to - pen).hypot(),
    });
    let sag = grain.sag * far.fold(side, f64::max);
    let (mut points, mut from) = (Vec::new(), pen);
    for step in steps {
        let (curve, to) = match *step {
            DrawStep::Jump(_) => return None,
            DrawStep::Line(to) => (None, to),
            DrawStep::Quad(via, to) => (Some(QuadBez::new(from, via, to).raise()), to),
            DrawStep::Cubic(first, second, to) => (Some(CubicBez::new(from, first, second, to)), to),
        };
        if let Some(curve) = curve {
            let pieces = pieces_of(&curve, sag, grain.pieces);
            points.extend((1..pieces).map(|at| curve.eval(f64::from(at) / f64::from(pieces))).map(|p| (p.x, p.y)));
        }
        points.push((to.x, to.y));
        if points.len() > room {
            return None;
        }
        from = to;
    }
    points.iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some(points)
}

/// How many equal steps of its parameter keep the straight pieces of a cubic curve within `sag` of it: a piece stands off by at most an eighth of the square of the step times the greatest second
/// derivative, which is six times the greater of the two bends of the control points.
fn pieces_of(curve: &CubicBez, sag: f64, most_pieces: u32) -> u32 {
    let bend = |a: Point, b: Point, c: Point| ((c - b) - (b - a)).hypot();
    let most = bend(curve.p0, curve.p1, curve.p2).max(bend(curve.p1, curve.p2, curve.p3));
    let pieces = (0.75 * most / sag).sqrt();
    (1..most_pieces).find(|at| f64::from(*at) >= pieces).unwrap_or(most_pieces)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/curves/tests.rs"]
mod tests;
