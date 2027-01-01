//! An explicit edit can give a master shape's cell a literal in place of an expression or of another literal. The instance must then read the literal, even if it still holds
//! the result of what the cell held as `Inh`. This pass runs after the edit has applied all its writes and before readers are evaluated.
//!
//! **One rule serves every edit of a master's cells.** [`holds_new_literal`] says which cell of a master shape gives its instances a new literal, and [`refresh_inherited_literals`] gives
//! the cells of the instances that stand for it the literal the master holds. A direct write to a stored master ([`update_master_literal_caches`]) and the Update of a master by its
//! window (the engine's `master_window`) both go through them.

use std::collections::{HashMap, HashSet};
use std::ops::ControlFlow;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, DocError, Document, FormulaSlot, Lookup, Owner, Resolver, ShapeRef, Sheet, SheetRef, Source, WriteOrigin,
};

use crate::eval::{Budget, EvalCtx, EvalOptions};
use crate::recalc::walk_part_until;
use crate::rules::KEY_BYTES;

type Sources<'a> = HashMap<&'a ShapeRef, HashSet<&'a CellAddr>>;

/// Whether `now`, a cell of a master shape, holds a literal where `was` held a formula or another literal (another value or another unit). A cell that was not there (`was` is `None`) is
/// one that holds a new literal. This is the one rule for which cell of a master gives the instances that stand for it a literal to read.
pub fn holds_new_literal(was: Option<&Cell>, now: &Cell) -> bool {
    matches!(now.formula, FormulaSlot::Absent)
        && now.value.is_some()
        && was.is_none_or(|was| !matches!(was.formula, FormulaSlot::Absent) || was.value != now.value || was.unit != now.unit)
}

/// Among the explicit writes, find the source cells that hold a new literal ([`holds_new_literal`]): also a cell that was not there, in a row or section of its own or not. A cell of a
/// row or section that was deleted is passed over. Repeated writes count by their final state.
fn literal_sources<'a>(before: &Document, now: &Resolver<'_>, written: &'a [(SheetRef, CellAddr)], ctx: &mut EvalCtx) -> Sources<'a> {
    let mut sources = Sources::new();
    let was = Resolver::new(before);
    for (sheet, addr) in written {
        if !ctx.take_step() {
            break;
        }
        let SheetRef::Shape(master) = sheet else { continue };
        if !matches!(master.owner, Owner::Master(_)) {
            continue;
        }
        let old = match was.sheet(sheet).map(|s| was.lookup(s, addr)) {
            Some(Lookup::Found(old)) => Some(old),
            Some(Lookup::Missing) => None,
            Some(Lookup::Deleted) | None => continue,
        };
        let Some(Lookup::Found(cell)) = now.sheet(sheet).map(|s| now.lookup(s, addr)) else { continue };
        if !holds_new_literal(old, cell) {
            continue;
        }
        let Some(value) = &cell.value else { continue };
        if !ctx.take_steps(1 + (value.text().len() / crate::rules::UNITS_PER_STEP) as u64) {
            break;
        }
        if sources.get(master).is_some_and(|known| known.contains(addr)) {
            continue;
        }
        if !ctx.hold_bytes(KEY_BYTES) {
            break;
        }
        sources.entry(master).or_default().insert(addr);
    }
    sources
}

/// Only an existing inherited cell can hold an obsolete result. Resolve on this shape so group membership, deletions and cell classes follow normal lookup.
fn refreshed_cell<'d>(res: &Resolver<'d>, sheet: &SheetRef, data: &'d Sheet, addr: &CellAddr, master: &ShapeRef) -> Option<Cell> {
    let Lookup::Found(cell) = res.lookup(data, addr) else { return None };
    if !matches!(cell.formula, FormulaSlot::Inherit) {
        return None;
    }
    let found = res.resolve(sheet, addr)?;
    if !matches!(found.formula.source, Source::Master(ref source) if source == master) {
        return None;
    }
    let literal = found.formula.cell?;
    if cell.value == literal.value && cell.unit == literal.unit && cell.error.is_none() {
        return None;
    }
    let mut inherited = cell.clone();
    inherited.value = literal.value.clone();
    inherited.unit = literal.unit.clone();
    inherited.error = None;
    Some(inherited)
}

/// Refresh existing inherited cells from the new source value and unit, preserving their `Inh` slot and the rest of their metadata.
///
/// Returns whether the budget covered the pass and the steps spent. Build all the writes before applying the batch, so a refusal changes no cache.
pub fn update_master_literal_caches(
    doc: &mut Document,
    before: &Document,
    written: &[(SheetRef, CellAddr)],
    budget: &Budget,
    options: EvalOptions,
) -> (Result<bool, DocError>, u64) {
    let mut ctx = EvalCtx::new(options, *budget);
    let sources = {
        let res = Resolver::new(doc);
        literal_sources(before, &res, written, &mut ctx)
    };
    refresh_caches(doc, &sources, ctx)
}

/// Gives the cells of the instances that hold the result of a master cell as `Inh` the literal the master holds in `sources` now: the cells `(master shape, cell)` of masters of `doc` that
/// hold a new literal ([`holds_new_literal`]). For a caller that compared the master's cells itself (the Update of a master). Same answer and rules as [`update_master_literal_caches`].
pub fn refresh_inherited_literals(
    doc: &mut Document,
    sources: &[(ShapeRef, CellAddr)],
    budget: &Budget,
    options: EvalOptions,
) -> (Result<bool, DocError>, u64) {
    let mut ctx = EvalCtx::new(options, *budget);
    let mut known = Sources::new();
    for (master, addr) in sources {
        if !ctx.take_step() || !ctx.hold_bytes(KEY_BYTES) {
            break;
        }
        known.entry(master).or_default().insert(addr);
    }
    refresh_caches(doc, &known, ctx)
}

/// Writes the literal of each source cell into the inherited cells of the instances, in one batch built before any write. Whether the budget covered the pass, and the steps spent.
fn refresh_caches(doc: &mut Document, sources: &Sources<'_>, mut ctx: EvalCtx) -> (Result<bool, DocError>, u64) {
    let mut writes = Vec::new();
    let res = Resolver::new(doc);
    if !sources.is_empty() && !ctx.stats.budget_exhausted {
        let mut seen = HashSet::new();
        for page in doc.pages.iter() {
            if !ctx.take_step() {
                break;
            }
            if seen.contains(&page.id) {
                continue;
            }
            if !ctx.hold_bytes(KEY_BYTES) {
                break;
            }
            seen.insert(page.id);
            let walked = walk_part_until(Owner::Page(page.id), &page.shapes, true, &mut |sheet, data, _| {
                let SheetRef::Shape(at) = sheet else { return ControlFlow::Continue(()) };
                if !ctx.take_steps(at.path.len() as u64) {
                    return ControlFlow::Break(());
                }
                let Ok(Some(master)) = res.master_step(at) else { return ControlFlow::Continue(()) };
                let Some(addrs) = sources.get(&master.shape) else { return ControlFlow::Continue(()) };
                for &addr in addrs {
                    if !ctx.take_step() {
                        return ControlFlow::Break(());
                    }
                    let Some(inherited) = refreshed_cell(&res, sheet, data, addr, &master.shape) else { continue };
                    if !ctx.hold_bytes(2 * KEY_BYTES + at.path.len() as u64 * size_of::<u32>() as u64) {
                        return ControlFlow::Break(());
                    }
                    let write = CellWrite { addr: addr.clone(), edit: CellEdit::Cell(inherited), origin: WriteOrigin::Automation };
                    writes.push((sheet.clone(), write));
                }
                ControlFlow::Continue(())
            });
            if walked.is_break() {
                break;
            }
        }
    }
    let result = if ctx.stats.budget_exhausted {
        Ok(false)
    } else if writes.is_empty() {
        Ok(true)
    } else {
        doc.write_batch(writes).map(|_| true)
    };
    crate::work::stepped(ctx.stats.steps);
    (result, ctx.stats.steps)
}
