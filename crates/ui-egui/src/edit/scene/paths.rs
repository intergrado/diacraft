//! The paths of a shape's geometry, in its own frame: the pieces that a picture of it is drawn from, and the curves as the page draws them.

use std::borrow::Cow;
use std::ops::Range;

use diacraft_engine::doc::{CellAddr, EffectiveRow, Resolver, SectionKey, SheetRef};
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::SectionFlags;
use kurbo::BezPath;

use super::curves::{self, ellipse};
use super::fill;
use super::look::Look;
use super::merged::Merged;
use super::{Fill, Ink, MAX_POINTS, MAX_ROWS, MAX_SECTIONS, MAX_SHAPE_VERTICES, Shared, section_flag};
use crate::edit::geom::{self, P};

/// One path of a shape's geometry, in the shape's own frame (drawing units), whether the page paints anything of it, and what its fill makes of it.
pub(super) struct Run {
    pub(super) points: Vec<P>,
    pub(super) painted: bool,
    pub(super) fill: Fill,
    pub(super) ink: Ink,
    /// The most points the path keeps: [`MAX_POINTS`] and the vertices its `PolylineTo` rows read.
    most: usize,
}

/// The curves of one section as the page draws them, in the shape's own frame, and which of the runs they stand for.
pub(super) struct SectionPath {
    /// The path the page strokes, corners rounded.
    pub(super) stroke: BezPath,
    /// The ring the page fills, `None` for a section that is not filled.
    pub(super) ring: Option<BezPath>,
    /// The places among [`Geometry::runs`] of the runs of this section.
    pub(super) paths: Range<usize>,
    /// Whether the page paints anything of the section.
    pub(super) painted: bool,
}

/// What [`paths_of`] found.
pub(super) struct Geometry {
    pub(super) runs: Vec<Run>,
    /// The sections that hold a curve, read for the pointer (none for a tile).
    pub(super) curves: Vec<SectionPath>,
    /// The shape has `Geometry` sections, and every one is hidden.
    pub(super) all_hidden: bool,
}

/// The geometry of a shape as paths of points in its own frame (drawing units). Moves start a path, lines continue it, an ellipse is a
/// path of its own, an arc of an ellipse (angle 0) is walked, and a curve is followed as far as [`Curves`] follows it and has room: past that
/// it is a straight piece to where it ends. **A `PolylineTo` walks the vertices of its `A`** as the page draws it, as far
/// as `shared.polylines` has room for them, and is a straight piece past that. For the pointer, a section that holds a curve or a rounded corner also has the paths the page draws
/// ([`Geometry::curves`]): a click is measured against those.
///
/// **A section that is hidden (`NoShow`) is left out**, as the renderer leaves it (a marker a group's member shows only for some Shape Data is there, in every variant, and hidden), and the points
/// of the others are all the budget is spent on. **A section's paths are painted** when [`SectionFlags::paint`] says the section has a stroke the shape draws (`LinePattern` not 0) or a fill (`FillPattern`
/// not 0): the page's rule, so a tile and a picture of the page agree on what is there.
pub(super) fn paths_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, size: (f64, f64), look: Look, shared: &Shared) -> Geometry {
    let Some(keys) = res.effective_sections(sheet, "Geometry") else {
        return Geometry { runs: Vec::new(), curves: Vec::new(), all_hidden: false };
    };
    let mut runs: Vec<Run> = Vec::new();
    let mut curved: Vec<SectionPath> = Vec::new();
    let mut budget = MAX_POINTS;
    let mut vertices = MAX_SHAPE_VERTICES;
    let mut shown = 0;
    let mut merged = Merged::default();
    for key in keys.iter().take(MAX_SECTIONS) {
        if section_flag(res, worked, sheet, key, "NoShow") {
            continue;
        }
        shown += 1;
        let flags = SectionFlags {
            no_fill: section_flag(res, worked, sheet, key, "NoFill"),
            no_line: section_flag(res, worked, sheet, key, "NoLine"),
            no_show: false,
        };
        let paint = flags.paint(look.fill_none);
        let ink = look.ink(paint.fill, paint.stroke);
        let painted = look.shown && (paint.fill && !look.fill_clear || paint.stroke && look.line);
        let Some(rows) = merged.rows(res, sheet, key, budget) else { break };
        let mut paths = walk_rows(worked, (sheet, key), &rows, size, shared, (&mut vertices, &mut budget));
        paths.retain(|(points, _)| !points.is_empty() && points.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        let fills = fill::fills_of(&paths, look.shown && paint.fill);
        let first = runs.len();
        runs.extend(paths.into_iter().zip(fills).map(|((points, held), fill)| Run {
            points,
            painted,
            fill,
            ink,
            most: MAX_POINTS.saturating_add(held),
        }));
        let read_for_the_pointer = !shared.curves.is_tile() && budget > 0 && runs.len() > first;
        if let Some((stroke, ring)) = read_for_the_pointer
            .then(|| shared.exact.exact(worked, (sheet, key), rows.get(..rows.len().min(MAX_ROWS)).unwrap_or_default(), size, look.rounding))
            .flatten()
        {
            curved.push(SectionPath { stroke, ring: (look.shown && paint.fill).then_some(ring), paths: first..runs.len(), painted });
        }
    }
    runs.iter_mut().for_each(|run| run.points.truncate(run.most));
    // Hidden for certain only when every section was looked at.
    Geometry { runs, curves: curved, all_hidden: !keys.is_empty() && keys.len() <= MAX_SECTIONS && shown == 0 }
}

/// The paths that the rows `rows` of the section `key` of the shape `sheet` draw, each with the vertices it read from constructors. `room` is the vertices the shape may still read from
/// constructors and the rows it may still walk.
fn walk_rows(
    worked: &Worked<'_>,
    (sheet, key): (&SheetRef, &SectionKey),
    rows: &[EffectiveRow<'_>],
    size: (f64, f64),
    shared: &Shared,
    (vertices, budget): (&mut usize, &mut usize),
) -> Vec<(Vec<P>, usize)> {
    let (width, height) = size;
    // Each path with the vertices it read from constructors.
    let mut paths: Vec<(Vec<P>, usize)> = Vec::new();
    let mut current: Vec<P> = Vec::new();
    let mut held = 0_usize;
    let mut each = rows.iter().enumerate().take(MAX_ROWS);
    while let Some((at, row)) = each.next() {
        let cell = |name: &str| row_number(worked, sheet, key, row, name);
        let kind = match shared.curves.follow(worked, (sheet, key), rows.get(at..).unwrap_or_default(), (&mut current, &mut held), size) {
            // The curve is in the path: nothing is left of its row, nor of the knots of a spline.
            Some(knots) => {
                each.by_ref().take(knots).for_each(drop);
                ""
            }
            None => row.row_type.as_deref().unwrap_or(""),
        };
        match kind {
            "MoveTo" | "RelMoveTo" => {
                paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                let (x, y) = (cell("X"), cell("Y"));
                current.push(if kind == "RelMoveTo" { (x * width, y * height) } else { (x, y) });
            }
            // An arc of an ellipse whose axes lie along the shape's (angle 0), through a middle point `A`, `B`: walked, so that a round
            // end is round to the eye and to the pointer. At another angle it is followed by a straight piece like any other curve.
            "EllipticalArcTo" if cell("C").abs() < 1.0e-9 && !current.is_empty() => {
                let from = current.last().copied().unwrap_or((0.0, 0.0));
                current.extend(geom::elliptical_arc(from, (cell("A"), cell("B")), (cell("X"), cell("Y")), cell("D")));
            }
            _ if curves::ends_a_piece(kind) => {
                // A polyline walks its own vertices on the way to where it ends.
                if kind == "PolylineTo"
                    && let Some(polyline) = row_text(worked, sheet, key, row, "A").and_then(|text| shared.polylines.read(&text, vertices))
                {
                    let (sx, sy) = (if polyline.x_is_share { width } else { 1.0 }, if polyline.y_is_share { height } else { 1.0 });
                    held = held.saturating_add(polyline.points.len());
                    current.extend(polyline.points.iter().map(|(x, y)| (x * sx, y * sy)));
                }
                let (x, y) = (cell("X"), cell("Y"));
                current.push(if kind.starts_with("Rel") { (x * width, y * height) } else { (x, y) });
            }
            "Ellipse" => {
                paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                paths.push((ellipse(cell("X"), cell("Y"), cell("A"), cell("D")), 0));
            }
            _ => {}
        }
        *budget = budget.saturating_sub(1);
        if *budget == 0 {
            break;
        }
    }
    paths.push((current, held));
    paths
}

/// The number the cell `name` of a geometry row holds: saved, or worked out for a cell with a formula and no saved value (on the row of the section `key`); 0 for a cell the row
/// does not hold and for one that is not a finite number.
fn row_number(worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, row: &EffectiveRow<'_>, name: &str) -> f64 {
    row.cells
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .and_then(|(n, found)| {
            let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
            worked.number_of(sheet, &addr, found)
        })
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

/// The text of the cell `name` of a geometry row, read as [`row_number`] reads a number: saved, or worked out for a cell with a formula and no saved value. `None` for a cell the row
/// does not hold and one with no value. A saved text is borrowed, so a long one costs no copy.
fn row_text<'a>(worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, row: &EffectiveRow<'a>, name: &str) -> Option<Cow<'a, str>> {
    let (n, found) = row.cells.iter().find(|(n, _)| n.as_str() == name)?;
    // The address is made only for a cell that is a cache of a formula or has none: a cell read as saved costs no clone of the names.
    if found.needs_working_out() || found.inherits_formula_cache() {
        let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
        if worked.needs_working_out(sheet, &addr, found) {
            return worked.text_of(sheet, &addr, found).map(Cow::Owned);
        }
    }
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| Cow::Borrowed(v.text()))
}
