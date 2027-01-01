//! A line's end held by a guide (`docs/commands/page.md`, "Guides").
//!
//! An end of a one-dimensional shape let go on a level or an upright guide is held by it: its two cells are `INTERSECTX` and `INTERSECTY` of the guide and of the line square to it through the
//! place where the end stopped, and each has a `Connect` row to the guide's `Angle`, from parts 7 and 8 for a begin and 10 and 11 for an end. So it follows the guide by recalculation, and
//! the guide gains no connection point. **Where an upright and a level guide cross** both cells name both guides, as a shape held at a crossing does, and the row of each goes to the guide of its
//! axis (ours). A connector's end is held as a drawn line's is, and the connector is routed again when the guide moves. An end of a line in a group is not held. An end on a guide point is held
//! by the point, and one on a guide at another angle by that guide: `point_end` and `slanted_end` write these.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Connect, Connects, Document, FormulaSlot, Owner, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_formula::{Call, Expr, UnaryOp};

use super::super::Axis;
use super::super::page::{GuideLine, SnapPage, is_point};
use super::one_left::Left;
use super::point_end::{PointEnds, held_by_points, hold_by_point};
use super::slanted_end::glue_to_slanted;
use super::{EndGuides, ON_LINE, TO_CELL, TO_PART, guides_of, to_crossing, to_one};
use crate::draw::{Problem, Reader, Which, freeze_refs_of, page_mut, settle, shape_mut, sheet_refs, units_per_inch, write_cells};
use crate::stencil::number_text;

/// The cells of a line's begin and of its end, x and y.
const ENDS: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The functions of a held end's cells, x and y.
const FUNCTIONS: [&str; 2] = ["INTERSECTX", "INTERSECTY"];

/// `ToPart` of a row to a connection point, from this number on.
const POINT_PART: u32 = 100;

/// An end of a shape: where the shape is, its `ID` and the end's two cells.
pub(super) struct End {
    at: ShapeRef,
    pub(super) id: u32,
    cells: [&'static str; 2],
}

type P = (f64, f64);

/// The guides `ids` of a page as the ones that hold an end, and the place on them nearest `near` (paper inches). One guide at any angle, a guide point, or an upright and a level guide; refused in
/// words for any other and for a guide whose line misses its pin, which the formulas name.
pub(crate) fn place_on(doc: &Document, page: u32, ids: &[u32], near: P) -> Result<(EndGuides, P), Problem> {
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let line = |id: u32| {
        let line = snap.guides.iter().find(|g| g.id == id).ok_or_else(|| no_line(&snap, id))?;
        if through_pin(doc, page, line) {
            Ok(line)
        } else {
            Err(Problem::failed(format!("the line of guide {id} does not go through its pin, so it holds no end")))
        }
    };
    if let [one] = ids
        && let Some(point) = snap.points.iter().find(|p| p.id == *one)
    {
        return Ok((EndGuides::Point(point.id), point.at));
    }
    if let [one] = ids
        && let Some(slanted) = snap.slanted.iter().find(|g| g.id == *one)
    {
        return Ok((EndGuides::Slanted(slanted.id), slanted.foot(near)));
    }
    match ids {
        [one] => {
            let g = line(*one)?;
            Ok((EndGuides::One(g.id), if g.axis == Axis::X { (g.at, near.1) } else { (near.0, g.at) }))
        }
        [first, second] => {
            let (a, b) = (line(*first)?, line(*second)?);
            let (upright, level) = if a.axis == Axis::X { (a, b) } else { (b, a) };
            if (upright.axis, level.axis) != (Axis::X, Axis::Y) {
                return Err(no_crossing());
            }
            Ok((EndGuides::Crossing { upright: upright.id, level: level.id }, (upright.at, level.at)))
        }
        _ => Err(Problem::bad("give one guide, or an upright one and a level one that cross")),
    }
}

/// Holds the end `which` of the line or connector `id` by the guides `by`, where the end is, and settles the page. → whether it is held: a line in a group and a guide whose line misses its
/// pin leave the end free.
pub(crate) fn hold_end(doc: &mut Document, page: u32, id: u32, which: Which, by: EndGuides) -> Result<bool, Problem> {
    match by {
        EndGuides::Slanted(guide) => return glue_to_slanted(doc, page, id, which, guide),
        EndGuides::Point(guide) => return hold_by_point(doc, page, id, which, guide),
        EndGuides::One(_) | EndGuides::Crossing { .. } => {}
    }
    let Some(at) = line_at(doc, page, id) else { return Ok(false) };
    let snap = SnapPage::read(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if !by.ids().iter().all(|id| snap.guides.iter().any(|g| g.id == *id && through_pin(doc, page, g))) {
        return Ok(false);
    }
    let sheet = SheetRef::Shape(at);
    let cells = cells_of(which);
    let place = {
        let reader = Reader::new(doc);
        (reader.number(&sheet, cells[0]), reader.number(&sheet, cells[1]))
    };
    if !(place.0.is_finite() && place.1.is_finite()) {
        return Ok(false);
    }
    let before = doc.clone();
    let mut hold = Left::default();
    add_hold(&mut hold, (id, &sheet, which), by, place);
    write_cells(doc, hold.cells)?;
    put_rows(doc, page, id, which, hold.rows)?;
    settle(doc, &before, page, &[id], &[])?;
    Ok(true)
}

/// Adds to `into` what holds the end `which` of the line `id` at `sheet` by the guides `by`, a level or an upright one or one of each, where it is, at `place` (drawing units): its two cells and
/// its two rows.
fn add_hold(into: &mut Left, (id, sheet, which): (u32, &SheetRef, Which), by: EndGuides, place: P) {
    let to = match by {
        EndGuides::One(guide) | EndGuides::Slanted(guide) | EndGuides::Point(guide) => [guide, guide],
        EndGuides::Crossing { upright, level } => [upright, level],
    };
    for (((name, function), value), (part, guide)) in
        cells_of(which).into_iter().zip(FUNCTIONS).zip([place.0, place.1]).zip(parts_of(which).into_iter().zip(to))
    {
        let text = match by {
            EndGuides::One(guide) | EndGuides::Slanted(guide) | EndGuides::Point(guide) => to_one(function, guide, place),
            EndGuides::Crossing { upright, level } => to_crossing(function, upright, level),
        };
        into.cells.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(held_cell(&text, value))));
        into.rows.push(row(id, name, part, guide));
    }
}

/// Adds to `into` the holds of those of the ends `ends` that two guides of the page hold where they cross, when one of the two is among `going`: by the other alone, where the end is. An end
/// whose cells are not the guides' calls alone, and one in a group, has none.
pub(super) fn left_alone(doc: &Document, page: u32, going: &HashSet<u32>, guides: &HashMap<u32, ShapeRef>, ends: &[End], into: &mut Left) {
    let Some(p) = doc.page(page).filter(|_| !ends.is_empty()) else { return };
    let lines: HashSet<u32> = ends.iter().filter(|end| end.at.path.len() == 1).map(|end| end.id).collect();
    let mut rows: HashMap<u32, Vec<&Connect>> = HashMap::new();
    crate::tally::snap::rows_read(p.connects.len());
    for c in p.connects.iter().filter(|c| c.is_an_end() && lines.contains(&c.from_sheet)) {
        rows.entry(c.from_sheet).or_default().push(c);
    }
    let reader = Reader::new(doc);
    for end in ends {
        let which = if end.cells == cells_of(Which::Begin) { Which::Begin } else { Which::End };
        let [by_begin, by_end] = rows.get(&end.id).map_or([None, None], |rows| guides_in(&reader, rows, guides));
        let by = if which == Which::Begin { by_begin } else { by_end };
        let Some(EndGuides::Crossing { upright, level }) = by else { continue };
        let left = match (going.contains(&upright), going.contains(&level)) {
            (true, false) => level,
            (false, true) => upright,
            _ => continue,
        };
        let held = |(name, function): (&str, &str)| {
            doc.shape(&end.at).and_then(|s| s.sheet.cell(name)).is_some_and(|cell| call_of(cell, function).is_some())
        };
        let sheet = SheetRef::Shape(end.at.clone());
        let place = (reader.number(&sheet, end.cells[0]), reader.number(&sheet, end.cells[1]));
        if end.at.path.len() == 1 && place.0.is_finite() && place.1.is_finite() && end.cells.into_iter().zip(FUNCTIONS).all(held) {
            add_hold(into, (end.id, &sheet, which), EndGuides::One(left), place);
        }
    }
}

/// Puts `rows` in the place of the `Connect` rows that shape `id` has from the end `which`.
pub(super) fn put_rows(doc: &mut Document, page: u32, id: u32, which: Which, rows: Vec<Connect>) -> Result<(), Problem> {
    let cells = cells_of(which);
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let kept = p.connects.iter().filter(|c| !(c.from_sheet == id && c.from_cell.as_deref().is_some_and(|name| cells.contains(&name)))).cloned();
    p.connects = Connects::from_vec(kept.chain(rows).collect());
    Ok(())
}

/// The guides that hold the begin and the end of shape `id`, as its `Connect` rows say.
pub fn held_ends(doc: &Document, page: u32, id: u32) -> [Option<EndGuides>; 2] {
    let Some(p) = doc.page(page) else { return [None, None] };
    let rows: Vec<&Connect> = p.connects.iter().filter(|c| c.from_sheet == id && c.is_an_end()).collect();
    if rows.is_empty() {
        return [None, None];
    }
    guides_in(&Reader::new(doc), &rows, &guides_of(doc, page))
}

/// The guides that hold a begin and an end, as the rows `rows` of its line from its ends say; `guides` are those of the page. A row to a guide point says that the point holds the end, whichever
/// part of it the row names.
fn guides_in(reader: &Reader<'_>, rows: &[&Connect], guides: &HashMap<u32, ShapeRef>) -> [Option<EndGuides>; 2] {
    ENDS.map(|cells| {
        let [x, y] = cells.map(|cell| rows.iter().find(|c| c.from_cell.as_deref() == Some(cell) && guides.contains_key(&c.to_sheet)));
        let of_a_point = |row: &&&Connect| guides.get(&row.to_sheet).is_some_and(|at| is_point(reader, at));
        if let Some(row) = x.into_iter().chain(y).find(of_a_point) {
            return Some(EndGuides::Point(row.to_sheet));
        }
        let by_angle = |row: Option<&&Connect>| row.filter(|c| c.to_part == Some(TO_PART)).map(|c| c.to_sheet);
        match (by_angle(x), by_angle(y)) {
            (Some(upright), Some(level)) if upright != level => Some(EndGuides::Crossing { upright, level }),
            // A row to a connection point of a line guide is the glue of an end to one that is neither level nor upright.
            (None, None) => x.filter(|c| c.to_part.is_some_and(|part| part >= POINT_PART)).map(|c| EndGuides::Slanted(c.to_sheet)),
            (one, other) => one.or(other).map(EndGuides::One),
        }
    })
}

/// The ends of `shape`, at `at`, whose own cells name one of `guides`, whatever the formula round the name.
pub(super) fn ends_naming(at: &ShapeRef, shape: &Shape, guides: &HashSet<u32>) -> Vec<End> {
    let names = |cell: &Cell| cell.formula.text().is_some_and(|source| sheet_refs(source).iter().any(|(_, _, id)| guides.contains(id)));
    if guides.is_empty() { Vec::new() } else { ends_where(at, shape, |_, _, cell| names(cell)) }
}

/// The ends of `shape`, at `at`, that a guide holds: one of the end's own cells is the call of the guide, or the end is one of those that guide points hold, `by_points`.
pub(super) fn ends_held(at: &ShapeRef, shape: &Shape, by_points: &PointEnds) -> Vec<End> {
    ends_where(at, shape, |name, function, cell| by_points.contains(&(shape.id, name)) || call_of(cell, function).is_some())
}

/// Lets the ends `ends` go where they are: their cells hold their values with no formula, and the rows from them are taken out. The caller settles.
pub(super) fn free(doc: &mut Document, page: u32, ends: &[End]) -> Result<(), Problem> {
    if ends.is_empty() {
        return Ok(());
    }
    for end in ends {
        let Some(shape) = shape_mut(doc, page, &end.at.path) else { continue };
        shape.sheet = freeze_refs_of(&shape.sheet, &end.cells, |_| true);
    }
    crate::tally::snap::cells_written(ends.len().saturating_mul(2));
    let gone: HashSet<(u32, &str)> = ends.iter().flat_map(|end| end.cells.map(|cell| (end.id, cell))).collect();
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    crate::tally::snap::rows_read(p.connects.len());
    let kept = p.connects.iter().filter(|c| !c.from_cell.as_deref().is_some_and(|cell| gone.contains(&(c.from_sheet, cell)))).cloned().collect();
    p.connects = Connects::from_vec(kept);
    Ok(())
}

/// Lets the held ends of the shapes `shapes` go where they are, before the shapes are put in a group: there the formulas would read the guide in the group's frame.
pub(crate) fn free_held_ends(doc: &mut Document, page: u32, shapes: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    let by_points = held_by_points(doc, page);
    let ends: Vec<End> = shapes.iter().filter_map(|(_, at)| Some(ends_held(at, doc.shape(at)?, &by_points))).flatten().collect();
    free(doc, page, &ends)
}

/// **And held ends**: before a page that grows on the left or the bottom carries its guides by `by` (drawing units), the place in the cells of each held end is moved by as much, so that
/// the end goes along its guide as far as the guide goes. → the cells written. An end at a crossing and one at a guide point hold no place, and one that a file holds with no row is carried as any
/// other formula.
pub(crate) fn shift_held_ends(doc: &mut Document, page: u32, by: P) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let rows: HashSet<(u32, &str)> =
        p.connects.iter().filter(|c| c.is_an_end()).filter_map(|c| Some((c.from_sheet, c.from_cell.as_deref()?))).collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (i, shape) in p.shapes.iter().enumerate() {
        let Ok(i) = u32::try_from(i) else { break };
        for (name, function) in ENDS.iter().flat_map(|cells| cells.iter().zip(FUNCTIONS)) {
            let Some(cell) = shape.sheet.cell(name).filter(|_| rows.contains(&(shape.id, *name))) else { continue };
            let Some((guide, place)) = fixed_place(cell, function) else { continue };
            let text = to_one(function, guide, (place.0 + by.0, place.1 + by.1));
            let moved = Cell { formula: Cell::with_formula(&text, None).formula, ..cell.clone() };
            writes.push((SheetRef::Shape(ShapeRef::top(Owner::Page(page), i)), CellAddr::direct(name), CellEdit::Cell(moved)));
        }
    }
    let changed = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    if !writes.is_empty() {
        crate::tally::snap::cells_written(writes.len());
        write_cells(doc, writes)?;
    }
    Ok(changed)
}

fn no_crossing() -> Problem {
    Problem::bad("two guides hold an end where they cross: give an upright one and a level one")
}

fn no_line(snap: &SnapPage, id: u32) -> Problem {
    if snap.points.iter().any(|p| p.id == id) {
        no_crossing()
    } else if snap.slanted.iter().any(|g| g.id == id) {
        Problem::bad(format!("guide {id} is neither level nor upright: it holds an end by itself and not at a crossing"))
    } else {
        Problem::bad(format!("page {} has no guide {id}", snap.page))
    }
}

/// Whether the line of a guide goes through its pin, which the formulas of what it holds name.
fn through_pin(doc: &Document, page: u32, line: &GuideLine) -> bool {
    let Some(at) = doc.page(page).and_then(|p| p.shapes.iter().position(|s| s.id == line.id && s.kind == ShapeType::Guide)) else { return false };
    let Ok(at) = u32::try_from(at) else { return false };
    let pin = Reader::new(doc).number(&SheetRef::Shape(ShapeRef::top(Owner::Page(page), at)), if line.axis == Axis::X { "PinX" } else { "PinY" });
    (pin / units_per_inch(doc, page) - line.at).abs() <= ON_LINE
}

/// Where the line or connector `id` is, when a guide may hold an end of it: a one-dimensional shape on the page itself.
pub(super) fn line_at(doc: &Document, page: u32, id: u32) -> Option<ShapeRef> {
    let reader = Reader::new(doc);
    let at = reader.find(page, id).filter(|at| at.path.len() == 1)?;
    reader.is_one_d(&SheetRef::Shape(at.clone())).then_some(at)
}

pub(super) fn cells_of(which: Which) -> [&'static str; 2] {
    let [begin, end] = ENDS;
    if which == Which::Begin { begin } else { end }
}

/// `FromPart` of the rows from an end's x and y.
pub(super) fn parts_of(which: Which) -> [u32; 2] {
    if which == Which::Begin { [7, 8] } else { [10, 11] }
}

pub(super) fn held_cell(formula: &str, value: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN")
}

pub(super) fn row(from: u32, cell: &'static str, part: u32, guide: u32) -> Connect {
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        from_part: Some(part),
        to_sheet: guide,
        to_cell: Some(Arc::from(TO_CELL)),
        to_part: Some(TO_PART),
        raw: diacraft_doc::RawAttrs::new(),
        ext: Default::default(),
        derived: false,
    }
}

/// The ends of `shape` one of whose two own cells `test` says yes to, told the cell's name and the function a held cell of its axis calls.
fn ends_where(at: &ShapeRef, shape: &Shape, test: impl Fn(&'static str, &str, &Cell) -> bool) -> Vec<End> {
    let hit = |cells: &[&'static str; 2]| {
        cells.iter().copied().zip(FUNCTIONS).any(|(name, function)| shape.sheet.cell(name).is_some_and(|cell| test(name, function, cell)))
    };
    ENDS.into_iter().filter(hit).map(|cells| End { at: at.clone(), id: shape.id, cells }).collect()
}

/// The call of `function` that is the whole formula of the cell.
fn call_of<'c>(cell: &'c Cell, function: &str) -> Option<&'c Call> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    match formula.ast.as_ref().ok()? {
        Expr::Call(call) if call.is(function) => Some(call.as_ref()),
        _ => None,
    }
}

/// The one guide a held cell names and the fixed place in it, in drawing units: the fourth and the fifth of the six arguments of its call, two numbers. `None` for a crossing of two guides and
/// any other form.
fn fixed_place(cell: &Cell, function: &str) -> Option<(u32, P)> {
    let [_, _, _, Some(x), Some(y), Some(_)] = call_of(cell, function)?.args.as_slice() else { return None };
    let refs = sheet_refs(cell.formula.text()?);
    let (_, _, guide) = *refs.first()?;
    refs.iter().all(|(_, _, id)| *id == guide).then_some((guide, (number(x)?, number(y)?)))
}

/// A number with a sign, in internal units.
fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Number(n) => Some(n.quantity()?.stored),
        Expr::Unary(UnaryOp::Minus, n) => number(n).map(|n| -n),
        Expr::Unary(UnaryOp::Plus, n) => number(n),
        _ => None,
    }
}
