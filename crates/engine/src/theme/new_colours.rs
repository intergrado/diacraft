//! The colours a new shape reads through the theme by formula (`docs/commands/themes.md`).
//!
//! A built-in master whose fill is a formula of `THEMEVAL` (a C4 element's accent) is built with no theme, so its cached colour is the default, and
//! an instance linked to the `Theme` style ([`super::apply::follow_page_theme`]) would show the default until something recalculated it. So once the
//! links are made, [`settle`] works out the cells of the shape's masters that ask the theme, for the instance and the members it lists, and writes
//! each result that differs as the result of an evaluation (`Inh`). A shape made while Apply Theme to New Shapes is off finds
//! no theme and reads the formula's default; a cell that is no colour is the recalculation's. A result that the
//! shape saved while a theme answered it, and that no theme answers now, is taken off it: the shape reads its master's again.
//!
//! **Bounded.** At most [`MAX_SHAPES`] shapes and [`MAX_CELLS`] cells of each master shape, one evaluator with the default budget; a budget that runs
//! out refuses the drop in words.

use diacraft_calc::{Budget, CellAddress, CellError, EvalCtx, Evaluator, Value as Calc};
use diacraft_doc::{
    CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Lookup, MAX_SHAPE_DEPTH, Resolver, RowKey, Shape, ShapeRef, Sheet,
    SheetRef, Value, WriteOrigin,
};

use crate::draw::{Problem, shape_mut};
use crate::stencil::theme_call;

/// The most shapes (an instance and the members it lists) whose masters' colours are worked out for one new shape.
const MAX_SHAPES: usize = 256;

/// The most cells of one master shape that ask the theme and are worked out.
const MAX_CELLS: usize = 64;

/// The most new shapes whose cells are recalculated together.
const MAX_TOGETHER: usize = 1_000;

/// The cells of a sheet whose formula asks the theme (`THEMEVAL`, `THEMEPROP`): the sheet's own, and those of the rows of its sections, at most [`MAX_CELLS`].
fn cells_that_read_the_theme(sheet: &Sheet) -> Vec<CellAddr> {
    let reads = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if f.source.contains("THEMEVAL") || f.source.contains("THEMEPROP"));
    let mut found: Vec<CellAddr> = sheet.cells.iter().filter(|(_, cell)| reads(cell)).map(|(name, _)| CellAddr::direct(name.as_str())).collect();
    for section in &sheet.sections {
        let name = section.name.as_str();
        found.extend(section.cells.iter().filter(|(_, cell)| reads(cell)).map(|(cell, _)| CellAddr::in_section(name, section.ix, cell.as_str())));
        for row in &section.rows {
            let key = match (&row.name, row.ix) {
                (Some(named), _) => RowKey::name(named),
                (None, Some(ix)) => RowKey::Ix(ix),
                (None, None) => continue,
            };
            found.extend(
                row.cells.iter().filter(|(_, cell)| reads(cell)).map(|(cell, _)| CellAddr::in_row(name, section.ix, key.clone(), cell.as_str())),
            );
        }
        if found.len() >= MAX_CELLS {
            break;
        }
    }
    found.truncate(MAX_CELLS);
    found
}

/// The cells that the shape at `at` asks the theme in by formulas of its own, with a value to work out: those of a part of a structure, which stands for no master. A cell that holds the
/// theme's marker is worked out by whatever draws it.
fn own_calls(doc: &Document, at: &ShapeRef) -> Vec<(SheetRef, CellAddr)> {
    let Some(shape) = doc.shape(at).filter(|shape| shape.master.is_none() && shape.master_shape.is_none()) else { return Vec::new() };
    let is_marker = |addr: &CellAddr| matches!(shape.sheet.lookup(addr), Lookup::Found(cell) if cell.value.as_ref().is_some_and(Value::is_themed));
    let cells = cells_that_read_the_theme(&shape.sheet).into_iter().filter(|addr| !is_marker(addr));
    cells.map(|addr| (SheetRef::Shape(at.clone()), addr)).collect()
}

/// Works out again what the shapes `ids` of `page` ask the theme by formulas of their own: a command that put a look on parts of a structure wrote the colours they have with no theme.
pub(crate) fn work_out(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let mut cells = Vec::new();
    for id in ids {
        if let Some(at) = crate::draw::page_index::find_shape(doc, page, *id) {
            cells.extend(own_calls(doc, &at));
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, cells)
}

/// Works out again the calls of [`theme_call`] that the pasted shapes `ids` of `page` and their members hold, which carry the values of the page they were copied from. A call of another program is left as it
/// was copied.
pub(crate) fn work_out_pasted(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let mut cells = Vec::new();
    for id in ids {
        let Some(top) = crate::draw::page_index::find_shape(doc, page, *id) else { continue };
        let Some(shape) = doc.shape(&top) else { continue };
        for at in places(&top, shape) {
            let Some(shape) = doc.shape(&at) else { continue };
            let ours = |addr: &CellAddr| matches!(shape.sheet.lookup(addr), Lookup::Found(cell) if theme_call::own_colour(cell).is_some());
            let found = cells_that_read_the_theme(&shape.sheet).into_iter().filter(ours);
            cells.extend(found.map(|addr| (SheetRef::Shape(at.clone()), addr)));
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, cells)
}

/// The places of a shape and of the shapes inside it, the shape first, at most [`MAX_SHAPES`] and no deeper than the model allows.
fn places(at: &ShapeRef, shape: &Shape) -> Vec<ShapeRef> {
    let mut out = vec![at.clone()];
    let mut work: Vec<(ShapeRef, &Shape, usize)> = vec![(at.clone(), shape, 1)];
    while let Some((place, parent, depth)) = work.pop() {
        if depth > MAX_SHAPE_DEPTH {
            continue;
        }
        for (k, child) in parent.children.iter().enumerate() {
            let Ok(k) = u32::try_from(k) else { break };
            if out.len() >= MAX_SHAPES {
                return out;
            }
            let here = place.child(k);
            out.push(here.clone());
            work.push((here, child, depth + 1));
        }
    }
    out
}

/// Whether the shape at `at` holds `addr` only as the saved result of a formula it inherits.
fn holds_a_result(doc: &Document, at: &ShapeRef, addr: &CellAddr) -> bool {
    doc.shape(at).is_some_and(|shape| matches!(shape.sheet.lookup(addr), Lookup::Found(cell) if matches!(cell.formula, FormulaSlot::Inherit)))
}

/// Whether `result` says that nothing answered a formula that asks the theme: a value this program does not work out, or the `#N/A` that `THEMEVAL` gives on a sheet with no theme for a cell
/// that the root style does not hold.
const fn finds_no_answer(result: &Calc) -> bool {
    matches!(result, Calc::Unsupported(_) | Calc::Error(CellError::Na))
}

/// Works out for the new shapes `ids` of `page`, and the members they list, what their masters give by a formula that asks the theme, now that what the shapes read of the page's theme is
/// set. **One recalculation serves all of them** (the cards of an organization chart each ask the theme for their typeface), [`MAX_TOGETHER`] at a time.
pub(super) fn settle(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    for together in ids.chunks(MAX_TOGETHER) {
        let mut others = Vec::new();
        for id in together {
            others.extend(settle_colours(doc, page, *id)?);
        }
        crate::draw::drop_scale::recalculate(doc, page, others)?;
    }
    Ok(())
}

/// Writes the colours that the masters of the new shape `id` give by a formula that asks the theme. → the other cells of such a formula, whose result is no colour and which the recalculation
/// works out.
fn settle_colours(doc: &mut Document, page: u32, id: u32) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let Some(top) = crate::draw::page_index::find_shape(doc, page, id) else { return Ok(Vec::new()) };
    let Some(shape) = doc.shape(&top) else { return Ok(Vec::new()) };
    let mut others: Vec<(SheetRef, CellAddr)> = own_calls(doc, &top);
    // First the cells that read the theme, by the masters alone: a shape whose masters have none (nearly every shape) costs no evaluator.
    let reading: Vec<(ShapeRef, Vec<CellAddr>)> = {
        let res = Resolver::new(doc);
        places(&top, shape)
            .into_iter()
            .filter_map(|at| {
                let step = res.master_step(&at).ok().flatten()?;
                let cells = cells_that_read_the_theme(&doc.shape(&step.shape)?.sheet);
                (!cells.is_empty()).then_some((at, cells))
            })
            .collect()
    };
    if reading.is_empty() {
        return Ok(others);
    }
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    // The results that the shape saved while a theme answered it, where none answers now: they are no values of its own.
    let mut stale: Vec<(ShapeRef, CellAddr)> = Vec::new();
    let mut ctx = EvalCtx::new(crate::measure::eval_options(), Budget::default());
    {
        let res = Resolver::new(doc);
        let mut ev = Evaluator::new(doc, &mut ctx);
        for (at, cells) in reading {
            for addr in cells {
                let held = res.resolve(&SheetRef::Shape(at.clone()), &addr).and_then(|found| found.value.cell?.value.clone());
                let result = ev.evaluate(&CellAddress::new(SheetRef::Shape(at.clone()), addr.clone()));
                let Calc::Color(rgb) = result else {
                    // A number saved as the theme's marker stays the file's: whatever draws the cell works it out.
                    if !held.is_some_and(|held| held.is_themed()) {
                        if finds_no_answer(&result) && holds_a_result(doc, &at, &addr) {
                            stale.push((at.clone(), addr.clone()));
                        }
                        others.push((SheetRef::Shape(at.clone()), addr));
                    }
                    continue;
                };
                let text = format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b);
                if held.is_some_and(|held| held.text().eq_ignore_ascii_case(&text)) {
                    continue;
                }
                let edit = CellEdit::Cached { value: Value::from_text(&text), error: None, unit: CachedUnit::Keep };
                writes.push((SheetRef::Shape(at.clone()), CellWrite { addr, edit, origin: WriteOrigin::Evaluation }));
            }
        }
    }
    if ctx.stats.budget_exhausted || ctx.stats.memory_exhausted {
        return Err(Problem::failed("the page is too large to work out the new shape's theme colors"));
    }
    if !writes.is_empty() {
        doc.write_batch(writes).map(|_| ()).map_err(|e| Problem::failed(e.to_string()))?;
    }
    for (at, addr) in stale {
        if let Some(shape) = shape_mut(doc, page, &at.path) {
            shape.counted_sheet().remove_cell(&addr);
        }
    }
    Ok(others)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/new_colours/tests.rs"]
mod tests;
