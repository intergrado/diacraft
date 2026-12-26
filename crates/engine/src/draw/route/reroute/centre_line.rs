//! A file's centre-to-centre connector that draws a straight line: the line is made again when an end moves, and the box of a level or upright one, or nearly so, whose
//! thickness is its own, takes the run of its ends once an end moves off it. A figure drawn along a line is not one.

use diacraft_doc::{CachedUnit, Cell, CellAddr, CellEdit, CellWrite, EffectiveRow, FormulaSlot, SectionKey, SheetRef, Value, WriteOrigin};

use super::{MAX_PATHS, con_fixed, straight_stroke};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::style::{PathStyle, path_style};
use crate::stencil::number_text;

/// A size or a place nearer nothing, or nearer another, than this is it.
const NONE: f64 = 1.0e-9;

/// How far a row of a line in a box of its own thickness may stand from the end it starts at or ends at, and off the way between them: a file's numbers are rounded.
const NEAR: f64 = 1.0e-3;

/// The size cell, the local pin's cell, the formulas of the run or the rise and of the pin at half of it, for width and then height.
const SIZES: [(&str, &str, &str, &str); 2] =
    [("Width", "LocPinX", "GUARD(EndX-BeginX)", "GUARD(Width*0.5)"), ("Height", "LocPinY", "GUARD(EndY-BeginY)", "GUARD(Height*0.5)")];

/// Whether the connector of `sheet` of page `page` is a file's centre-to-centre one that draws a straight line: one whose first `Geometry` section, its own and no member's, is an open stroke
/// of rows to write anew, whose other sections follow the first by their formulas, and whose box is its ends'. A connector of DiaCraft's is not asked: it follows its style as any other. One that
/// keeps corners it had before its page took the style is none ([`keeps_its_corners`]).
pub(in crate::draw) fn is_centre_line(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> bool {
    !reader.is_routed(sheet)
        && path_style(reader, page, sheet) == PathStyle::CentreToCentre
        && draws_one_line(reader, page, sheet)
        && !keeps_its_corners(reader, page, sheet)
}

/// Whether the connector of `sheet` has no style of its own, is not set to reroute freely and draws a path with corners: a choice of the page's style leaves such a path, which
/// then follows its ends square.
fn keeps_its_corners(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> bool {
    let has_corners = |rows: Vec<P>| matches!((rows.first(), rows.last()), (Some(first), Some(last)) if !on_one_stretch(&rows, *first, *last));
    con_fixed(reader, sheet) && reader.number(sheet, "ShapeRouteStyle") == 0.0 && stroke_of(reader, page, sheet).is_some_and(has_corners)
}

/// Whether the shape of `sheet` draws one straight line along its ends (see [`is_centre_line`]), whatever its style and whoever made it. A line with members has a stroke of its own; a
/// figure that its members alone draw has none.
pub(super) fn draws_one_line(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> bool {
    stroke_of(reader, page, sheet).is_some_and(|rows| stands_in_its_box(reader, sheet, &rows))
}

/// The box a level or upright line, or a nearly so one, takes: where its thickness is its own and its ends now have a run or a rise across it, the size cell takes that run
/// by the formula a slanted line has. → the pose the line has then and the writes, or `None` for a line that keeps its box. `pose` is the line's before.
pub(in crate::draw) fn new_box(reader: &Reader<'_>, page: u32, sheet: &SheetRef, pose: &Pose) -> Option<(Pose, Vec<(SheetRef, CellWrite)>)> {
    if !is_centre_line(reader, page, sheet) {
        return None;
    }
    let at = |x: &str, y: &str| (reader.number(sheet, x), reader.number(sheet, y));
    let (begin, end) = (at("BeginX", "BeginY"), at("EndX", "EndY"));
    let runs = [end.0 - begin.0, end.1 - begin.1];
    let (mut new, mut writes) = (*pose, Vec::new());
    for ((size, pin, run_formula, pin_formula), (run, loc)) in SIZES.into_iter().zip(runs.into_iter().zip([&mut new.loc.0, &mut new.loc.1])) {
        if !is_its_own(reader, sheet, size) || run.abs() <= NONE {
            continue;
        }
        let follows = formula_of(reader, sheet, pin).is_some_and(|formula| formula.contains(&size.to_ascii_lowercase()));
        let share = if follows { reader.number(sheet, pin) / reader.number(sheet, size) } else { 0.5 };
        *loc = run * share;
        let number = |value: f64| Value::from_text(&number_text(value));
        let formula = |text: &str, value: f64| CellEdit::Cell(Cell::with_formula(text, Some(number(value))).with_unit("IN"));
        let mut put = |name: &str, edit: CellEdit, origin: WriteOrigin| {
            writes.push((sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin }));
        };
        put(size, formula(run_formula, run), WriteOrigin::AutomationForce);
        // The pin's number is written even where its formula follows the size: what is drawn before the drawing is worked out again, the line jumps, reads it.
        if follows {
            put(pin, CellEdit::Cached { value: number(*loc), error: None, unit: CachedUnit::Keep }, WriteOrigin::Evaluation);
        } else {
            put(pin, formula(pin_formula, *loc), WriteOrigin::AutomationForce);
        }
    }
    (!writes.is_empty() && new.loc.0.is_finite() && new.loc.1.is_finite()).then_some((new, writes))
}

/// The points of the first `Geometry` section of `sheet`, where it is one open stroke of rows to write anew and every other section follows it by a formula that names it.
fn stroke_of(reader: &Reader<'_>, page: u32, sheet: &SheetRef) -> Option<Vec<P>> {
    let resolver = reader.resolver();
    let first = SectionKey::new("Geometry", Some(0));
    let sections = resolver.effective_sections_within(sheet, "Geometry", MAX_PATHS)?.ok()?;
    let rows = resolver.effective_rows(sheet, &first)?;
    let follows = |key: &SectionKey| {
        let names_the_first = |row: &EffectiveRow<'_>| {
            row.cells.iter().any(|(_, found)| found.formula.cell.and_then(|cell| cell.formula.text()).is_some_and(|f| f.contains("Geometry1.")))
        };
        resolver.effective_rows(sheet, key).is_some_and(|rows| rows.is_empty() || rows.iter().any(names_the_first))
    };
    if rows.len() < 2 || !straight_stroke(reader, page, sheet, &first) || !sections.iter().all(|key| *key == first || follows(key)) {
        return None;
    }
    // A plain share of the box counts as a number only in a stroke of two rows whose box has a size of its own: a master of a line whose box is its ends' keeps its rows.
    let shares = rows.len() == 2 && ["Width", "Height"].iter().any(|size| is_its_own(reader, sheet, size));
    let last = rows.len().saturating_sub(1);
    let plain = rows.iter().enumerate().all(|(place, row)| {
        let kind = row.row_type.as_deref().unwrap_or_default();
        matches!(kind, "MoveTo" | "LineTo" | "ArcTo" | "PolylineTo") && is_in_numbers(row, place == 0, place == last, shares)
    });
    // Rows that are formulas all through follow the box by themselves.
    let holds_a_number = rows.iter().any(|row| formula_in(row, "X").is_none() || formula_in(row, "Y").is_none());
    let points = rows.iter().map(|row| {
        let cells = reader.worked().row(sheet, &first, row);
        cells.number("X").zip(cells.number("Y"))
    });
    (plain && holds_a_number).then(|| points.collect::<Option<Vec<P>>>()).flatten()
}

/// Whether the row of a stroke is one to write anew: no formula but the ones that say the start of the box (`Width*0`, `Height*0`, on the first row) and the end of the line (`Width*1` on the
/// last row's `X`, as a route that follows its end has it), and, with `shares`, a plain share of the box, as a master of an upright line has `Width*0.5`.
fn is_in_numbers(row: &EffectiveRow<'_>, first: bool, last: bool, shares: bool) -> bool {
    let (x, y) = (formula_in(row, "X"), formula_in(row, "Y"));
    let share = |formula: &str, size: &str| shares && is_share_of(formula, size);
    let x_plain = x.is_none_or(|f| (first && f == "Width*0") || (last && f == "Width*1" && y.is_none()) || share(f, "Width"));
    let y_plain = y.is_none_or(|f| (first && f == "Height*0") || share(f, "Height"));
    x_plain && y_plain && formula_in(row, "A").is_none()
}

/// The formula the cell `name` of the row has, its own or inherited: `None` for a number.
fn formula_in<'a>(row: &EffectiveRow<'a>, name: &str) -> Option<&'a str> {
    let (_, found) = row.cells.iter().find(|(cell, _)| cell.as_str() == name)?;
    match found.formula.cell.map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(formula)) => Some(formula.source.trim()),
        _ => None,
    }
}

/// Whether the formula is the size `size` alone or times a number.
fn is_share_of(formula: &str, size: &str) -> bool {
    formula.strip_prefix(size).is_some_and(|rest| rest.is_empty() || rest.strip_prefix('*').is_some_and(|times| times.parse::<f64>().is_ok()))
}

/// Whether the rows `points` stand in the box of the ends: a box with no thickness of its own, or one whose height is its own and whose width is the run of the ends, with the rows a line inside
/// it (an upright one likewise).
fn stands_in_its_box(reader: &Reader<'_>, sheet: &SheetRef, points: &[P]) -> bool {
    let reads = |cell: &str, ends: [&str; 2]| formula_of(reader, sheet, cell).is_some_and(|f| ends.iter().any(|end| f.contains(end)));
    let (x_ends, y_ends) = (["beginx", "endx"], ["beginy", "endy"]);
    match (is_its_own(reader, sheet, "Width"), is_its_own(reader, sheet, "Height")) {
        (false, false) => true,
        (false, true) => reads("Width", x_ends) && !reads("Width", y_ends) && lies_as_a_line(reader, sheet, points, |p| p),
        (true, false) => reads("Height", y_ends) && !reads("Height", x_ends) && lies_as_a_line(reader, sheet, points, |(x, y)| (y, x)),
        (true, true) => false,
    }
}

/// Whether `points` are a line in a box whose size one way is its own: level wherever in the box it stands, or one straight stretch from the begin to the end. `turn` gives a place as (along
/// the run, across it).
fn lies_as_a_line(reader: &Reader<'_>, sheet: &SheetRef, points: &[P], turn: fn(P) -> P) -> bool {
    let across = points.first().map(|first| turn(*first).1);
    across.is_some_and(|across| points.iter().all(|p| (turn(*p).1 - across).abs() <= NEAR)) || runs_to_its_ends(reader, sheet, points, turn)
}

/// Whether `points` run in one straight stretch from the begin to the end across a box whose size one way is its own: the first row where the begin is along the run, the first and the last as
/// far across it together as the begin and the end are (the ends may have moved along the run since the rows were written), and every row on the way between them. `turn` gives a place as
/// (along the run, across it).
fn runs_to_its_ends(reader: &Reader<'_>, sheet: &SheetRef, points: &[P], turn: fn(P) -> P) -> bool {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return false };
    let pose = reader.pose(sheet);
    let place = |x: &str, y: &str| turn(pose.down((reader.number(sheet, x), reader.number(sheet, y))));
    let (begin, end) = (place("BeginX", "BeginY"), place("EndX", "EndY"));
    let (a, b) = (turn(first), turn(last));
    (a.0 - begin.0).abs() <= NEAR && (a.1 + b.1 - begin.1 - end.1).abs() <= NEAR && on_one_stretch(points, first, last)
}

/// Whether every point lies on the way from `first` to `last`.
fn on_one_stretch(points: &[P], first: P, last: P) -> bool {
    let way = (last.0 - first.0, last.1 - first.1);
    let length = way.0.hypot(way.1);
    points.iter().all(|p| {
        let to = (p.0 - first.0, p.1 - first.1);
        if length <= NEAR {
            return to.0.hypot(to.1) <= NEAR;
        }
        let along = (way.0 * to.0 + way.1 * to.1) / length;
        (way.0 * to.1 - way.1 * to.0).abs() / length <= NEAR && along >= -NEAR && along <= length + NEAR
    })
}

/// Whether the size cell `name` is the shape's own: not nothing, and no formula of it reads an end.
fn is_its_own(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader.number(sheet, name).abs() > NONE
        && !formula_of(reader, sheet, name).is_some_and(|f| ["beginx", "beginy", "endx", "endy"].iter().any(|end| f.contains(end)))
}

/// The formula the cell `name` has, its own or inherited, in lower case.
fn formula_of(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let found = reader.resolver().resolve(sheet, &CellAddr::direct(name))?;
    found.formula.cell.and_then(|cell| cell.formula.text()).map(str::to_ascii_lowercase)
}
