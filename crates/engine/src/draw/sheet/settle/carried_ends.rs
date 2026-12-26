//! **The ends of connectors that stand beside their glue.** Another program leaves the ends of a connector where they were when it moves a shape, and it rounds them. A pass that moves nothing
//! an end stands on keeps the place that its file says: a group, an ungroup and a paste, which carry shapes into another list, the fit of a group to its members, and a
//! pass over the whole page that answers an edit, such as a theme's.

use std::cell::Cell as Shared;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, Changes, CommitReport, EvalCtx, Evaluator, Value as Calc};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Resolver, RowKey, SectionKey, ShapeRef, SheetRef};

use super::{SAME_VALUE, same_value, settle_kept, settle_kept_within};
use crate::draw::connect::glue::WHOLE_SHAPE;
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::find_named;
use crate::draw::{Problem, shape_mut};

/// How far apart, in drawing units, two workings-out of one glued point may be on the page: the frames it is worked out in are not the same, so its last digits are not.
const SAME_POINT: f64 = 1.0e-6;

/// The cells that say where a shape is in the frame that holds it, and how large it is.
const FRAME: [&str; 9] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"];

/// A glued end of a connector that a recalculation put elsewhere.
pub(super) struct MovedEnd {
    /// The `ID` of the connector, and where it is in the drawing now.
    connector: u32,
    at: ShapeRef,
    /// The two cells of the end.
    cells: [&'static str; 2],
    /// The `ID` of the shape that the end is glued to.
    pub(super) shape: u32,
    /// The `ToPart` of the glue: which of the shape's points, or all of the shape.
    part: Option<u32>,
}

/// [`settle_kept`] for shapes that are carried into another list as they are: a group, an ungroup, a paste.
///
/// **An end whose formula works out to the place on the page that it worked out to before keeps the place that it had there**, carried into its new frame with its shape. That is not always the place
/// of its glue. Nothing that the end stands on has moved, so nothing of the picture changes. An end whose glue is elsewhere on the page now follows it.
///
/// `was` is the drawing before the edit. A paste has none: its copies all go by one move, and their glue with them.
pub(in crate::draw) fn settle_carried(doc: &mut Document, was: Option<&Document>, page: u32, changes: &Changes) -> Result<(), Problem> {
    if doc.page(page).is_none_or(|p| p.connects.is_empty()) {
        return settle_kept(doc, page, changes);
    }
    with_ends_held(
        doc,
        page,
        |doc| settle_kept(doc, page, changes),
        |_, doc, moved| match was {
            Some(was) => with_their_glue_in_place(was, doc, page, moved, &Shared::new(Budget::DEFAULT_STEPS)),
            None => Ok(moved),
        },
    )
}

/// [`settle_carried`] for groups that were fitted to their members, within `steps` of the evaluator's budget, which all of it takes its steps off. A group's frame moves and each
/// member stays where it is on the page, so an end glued to a member keeps its place, and one glued to the frame follows it. `was` is the drawing as the edit left it, before the fit.
pub(in crate::draw) fn settle_refitted(doc: &mut Document, was: &Document, page: u32, changes: &Changes, steps: &mut u64) -> Result<(), Problem> {
    if doc.page(page).is_none_or(|p| p.connects.is_empty()) {
        return settle_kept_within(doc, page, changes, steps);
    }
    let left = Shared::new(*steps);
    let done = with_ends_held(
        doc,
        page,
        |doc| {
            let mut now = left.get();
            let done = settle_kept_within(doc, page, changes, &mut now);
            left.set(now);
            done
        },
        |_, doc, moved| with_their_glue_in_place(was, doc, page, moved, &left),
    );
    *steps = left.get();
    done
}

/// `pass`, which works the cells of the whole page `page` out for an edit (`changes`), with **the ends that keep their place**: an end that the pass put elsewhere stays where the drawing held
/// it where the edit wrote neither the end nor its glue, the shape it is glued to and each group around that shape have the frame that they held, and its connection point has the numbers
/// that it held. The numbers that the drawing held are compared, not what they work out to: a saved size that was stale and is set right moves its ends, and they are routed. A page with no
/// glue, and a pass that answers no edit, run `pass` alone.
pub(crate) fn keeping_ends(doc: &mut Document, page: u32, changes: &Changes, mut pass: impl FnMut(&mut Document) -> CommitReport) -> CommitReport {
    let was = changes.since.document().filter(|_| changes.whole_page && doc.page(page).is_some_and(|p| !p.connects.is_empty()));
    let Some(was) = was else { return pass(doc) };
    let mut report = CommitReport::default();
    let held = with_ends_held(
        doc,
        page,
        |doc| {
            report = pass(doc);
            if report.budget_exhausted || report.memory_exhausted { Err(Problem::past_steps()) } else { Ok(()) }
        },
        |carried, doc, moved| standing_as_held(was, carried, doc, page, moved),
    );
    // A page whose ends could not be looked up or held is a pass that ran out: the caller refuses the edit.
    report.budget_exhausted |= held.is_err();
    report
}

/// Runs `pass` on `doc`. Where it put glued ends elsewhere and `keeps` (given the drawing before the pass, the one after it and those ends) names some to keep their places, the pass is run again
/// with the numbers of those ends held, so that what reads an end reads the place that it keeps; their formulas are then put back.
fn with_ends_held(
    doc: &mut Document,
    page: u32,
    mut pass: impl FnMut(&mut Document) -> Result<(), Problem>,
    keeps: impl FnOnce(&Document, &Document, Vec<MovedEnd>) -> Result<Vec<MovedEnd>, Problem>,
) -> Result<(), Problem> {
    let carried = doc.clone();
    pass(doc)?;
    let moved = moved_ends(&carried, doc, page);
    let kept = keeps(&carried, doc, moved)?;
    if kept.is_empty() {
        return Ok(());
    }
    *doc = carried;
    let formulas = hold(doc, page, &kept)?;
    pass(doc)?;
    for (at, name, cell) in formulas {
        set(doc, page, &at, name, cell)?;
    }
    Ok(())
}

/// Those of `moved` that the edit wrote neither the end nor the glue of (`was` is the drawing as the edit found it, `carried` as its own writes left it), and whose glue stands in `doc` as `was`
/// held it. Both drawings are walked once for all of them.
fn standing_as_held(was: &Document, carried: &Document, doc: &Document, page: u32, moved: Vec<MovedEnd>) -> Result<Vec<MovedEnd>, Problem> {
    if moved.is_empty() {
        return Ok(moved);
    }
    let rows: HashSet<(u32, &str, u32, Option<u32>)> = was
        .page(page)
        .into_iter()
        .flat_map(|p| p.connects.iter())
        .filter_map(|c| Some((c.from_sheet, c.from_cell.as_deref()?, c.to_sheet, c.to_part)))
        .collect();
    let wanted = moved.iter().flat_map(|end| [end.connector, end.shape]).collect();
    let (before, now) = (find_named(was, page, &wanted)?, find_named(doc, page, &wanted)?);
    let (old, new) = (Resolver::new(was), Resolver::new(doc));
    // Each glued shape is looked at once, however many ends are glued to it.
    let mut stands: HashMap<u32, Option<HashSet<u32>>> = HashMap::new();
    Ok(moved
        .into_iter()
        .filter(|end| {
            let unwritten = before.get(&end.connector).is_some_and(|then| {
                end.cells
                    .iter()
                    .all(|name| carried.shape(&end.at).and_then(|s| s.sheet.cell(name)) == was.shape(then).and_then(|s| s.sheet.cell(name)))
            });
            unwritten && end.cells.iter().any(|cell| rows.contains(&(end.connector, *cell, end.shape, end.part))) && {
                let changed = stands.entry(end.shape).or_insert_with(|| {
                    now.get(&end.shape).filter(|at| before.get(&end.shape) == Some(at)).and_then(|at| changed_points(was, doc, &old, &new, at))
                });
                changed.as_ref().is_some_and(|changed| match end.part {
                    Some(WHOLE_SHAPE) => true,
                    // One point, or every point where the glue names none.
                    part => part.and_then(|part| part.checked_sub(TO_PART_BASE)).map_or(changed.is_empty(), |point| !changed.contains(&point)),
                })
            }
        })
        .collect())
}

/// The connection points (by `IX`) of the shape at `at` that hold other numbers in `doc` than they held in `was`: `None` where the shape, or a group around it, has another frame.
fn changed_points(was: &Document, doc: &Document, old: &Resolver<'_>, new: &Resolver<'_>, at: &ShapeRef) -> Option<HashSet<u32>> {
    let framed = (1..=at.path.len()).all(|upto| {
        let Some(path) = at.path.get(..upto) else { return false };
        let holder = SheetRef::Shape(ShapeRef { owner: at.owner, path: path.to_vec() });
        FRAME.iter().all(|name| same_value(was, doc, old, new, &holder, &CellAddr::direct(name)))
    });
    if !framed {
        return None;
    }
    let sheet = SheetRef::Shape(at.clone());
    let section = SectionKey::new("Connection", None);
    let Some(rows) = new.effective_rows(&sheet, &section) else { return old.effective_rows(&sheet, &section).is_none().then(HashSet::new) };
    let index = |position: usize, key: &RowKey| match key {
        RowKey::Ix(ix) => *ix,
        RowKey::Name(_) => u32::try_from(position).unwrap_or(u32::MAX),
    };
    let changed = |row: &RowKey| {
        ["X", "Y", "DirX", "DirY"]
            .iter()
            .any(|name| !same_value(was, doc, old, new, &sheet, &CellAddr::in_row("Connection", None, row.clone(), name)))
    };
    Some(rows.iter().enumerate().filter(|(_, row)| changed(&row.key)).map(|(position, row)| index(position, &row.key)).collect())
}

/// Those of `moved` whose formulas work out to one place on the page in `was` and in `doc`, which holds what they work out to now. The evaluator's steps come off `left`.
fn with_their_glue_in_place(was: &Document, doc: &Document, page: u32, moved: Vec<MovedEnd>, left: &Shared<u64>) -> Result<Vec<MovedEnd>, Problem> {
    if moved.is_empty() {
        return Ok(moved);
    }
    let before = find_named(was, page, &moved.iter().map(|end| end.connector).collect())?;
    let (old, new) = (Reader::new(was), Reader::new(doc));
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget { steps: left.get(), ..Budget::default() });
    let mut ev = Evaluator::new(was, &mut ctx);
    let mut kept = Vec::with_capacity(moved.len());
    for end in moved {
        let Some(at) = before.get(&end.connector) else { continue };
        let sheet = SheetRef::Shape(at.clone());
        let [x, y] = end.cells.map(|name| match ev.evaluate(&CellAddress::new(sheet.clone(), CellAddr::direct(name))) {
            Calc::Number(quantity) if quantity.stored.is_finite() => Some(quantity.stored),
            _ => None,
        });
        let (Some(x), Some(y)) = (x, y) else { continue };
        let then: P = old.parent_to_page(at, (x, y));
        let sheet = SheetRef::Shape(end.at.clone());
        let [x, y] = end.cells.map(|name| new.number(&sheet, name));
        let now: P = new.parent_to_page(&end.at, (x, y));
        if (now.0 - then.0).abs() <= SAME_POINT && (now.1 - then.1).abs() <= SAME_POINT {
            kept.push(end);
        }
    }
    left.set(left.get().saturating_sub(ctx.stats.steps));
    if ctx.stats.budget_exhausted {
        return Err(Problem::past_steps());
    }
    Ok(kept)
}

/// Makes the cells of `ends` the numbers that they hold. → each with the cell that it was.
fn hold(doc: &mut Document, page: u32, ends: &[MovedEnd]) -> Result<Vec<(ShapeRef, &'static str, Cell)>, Problem> {
    let mut formulas = Vec::with_capacity(ends.len().saturating_mul(2));
    // A page may hold two `Connect` rows for one end.
    let mut held: HashSet<(u32, &'static str)> = HashSet::with_capacity(formulas.capacity());
    for end in ends {
        for name in end.cells {
            let Some(cell) = doc.shape(&end.at).and_then(|shape| shape.sheet.cell(name)).filter(|_| held.insert((end.connector, name))) else {
                continue;
            };
            let cell = cell.clone();
            set(doc, page, &end.at, name, Cell { formula: FormulaSlot::Absent, ..cell.clone() })?;
            formulas.push((end.at.clone(), name, cell));
        }
    }
    Ok(formulas)
}

/// Puts `cell` in the place of the cell `name` of the shape at `at`.
fn set(doc: &mut Document, page: u32, at: &ShapeRef, name: &str, cell: Cell) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the connector went away"))?;
    Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), cell)?;
    Ok(())
}

/// The glued ends of the connectors of `page` that are elsewhere in `doc` than in `was`. A connector is looked up in both drawings (two walks of the
/// page for all of them, never one for each), and an end is listed when either of its two cells holds another place now (within [`SAME_VALUE`]). A
/// connector that is not in both is left out (a new one is routed by the command that made it).
pub(super) fn moved_ends(was: &Document, doc: &Document, page: u32) -> Vec<MovedEnd> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let ends = |from: &str| match from {
        "BeginX" | "BeginY" => Some(["BeginX", "BeginY"]),
        "EndX" | "EndY" => Some(["EndX", "EndY"]),
        _ => None,
    };
    let glued: Vec<(u32, [&'static str; 2], u32, Option<u32>)> =
        p.connects.iter().filter_map(|c| Some((c.from_sheet, ends(c.from_cell.as_deref()?)?, c.to_sheet, c.to_part))).collect();
    if glued.is_empty() {
        return Vec::new();
    }
    let wires: HashSet<u32> = glued.iter().map(|(wire, ..)| *wire).collect();
    let (Ok(new_at), Ok(old_at)) = (find_named(doc, page, &wires), find_named(was, page, &wires)) else {
        return Vec::new();
    };
    let (old, new) = (Reader::new(was), Reader::new(doc));
    let mut moved: Vec<MovedEnd> = Vec::new();
    for (connector, cells, shape, part) in glued {
        let (Some(at), Some(then)) = (new_at.get(&connector), old_at.get(&connector)) else { continue };
        let (now, then) = (SheetRef::Shape(at.clone()), SheetRef::Shape(then.clone()));
        if cells.iter().any(|name| (new.number(&now, name) - old.number(&then, name)).abs() > SAME_VALUE) {
            moved.push(MovedEnd { connector, at: at.clone(), cells, shape, part });
        }
    }
    moved
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/sheet/settle/carried_ends/tests.rs"]
mod tests;
