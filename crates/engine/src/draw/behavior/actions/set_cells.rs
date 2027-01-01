//! The run of an item whose formula sets cells: the formula is worked out once, each write is made when its call is reached on a
//! copy of the drawing the caller drops on an error, and what it changed is worked out and routed as after a write of the ShapeSheet window, before the next call reads anything.
//!
//! `diacraft_calc::run_action` holds the order of the writes and of the commands. Nothing here reaches outside the drawing, and nothing calls this but the choice of an item.
//!
//! What reads a written cell is worked out by the item's own working-out as it reads (calc's operands are worked out live), so the drawing is worked out once, after the last write. Only a drawing
//! with a `SETF` in a cell that a recalculation runs is worked out after each write, since that call writes a cell of its own.

mod ordinary;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use diacraft_calc::rules::MAX_SETF_WRITES;
use diacraft_calc::{ActionSink, Budget, CellAddress, EvalOptions, Go};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeList, SheetRef};

use super::Effect;
use super::follow::{Followed, followed};
use crate::draw::{Problem, layers, require_page, require_shape, sheet};

/// What the writes of an item left to do and to say.
#[derive(Debug, Default)]
pub(crate) struct Ran {
    /// The commands the formula asks for, to be run after its writes in this order.
    pub commands: Vec<Effect>,
    /// What was not done, in words.
    pub notes: Vec<String>,
    /// Where the formula says to go, for a window to go to; a program is only told.
    pub follow: Option<Followed>,
}

/// What an item's writes need of the drawing: which shapes are on a locked layer, and what follows from each write.
struct Follow {
    /// The drawing as it was when the item was chosen: the locks are asked of it, so that a write does not move a shape off its locked layer for the writes after it.
    before_all: Document,
    /// The sheet of the item's own shape, which was refused already where it is on a locked layer, or of the page.
    own: SheetRef,
    /// Whether each write is worked out as it is made.
    each_write: bool,
    /// The shapes of a page on a locked layer, asked for all together, once for each page a write reaches.
    locked: RefCell<HashMap<u32, HashSet<u32>>>,
    /// Why the run was given up, where it was.
    problem: RefCell<Option<Problem>>,
}

impl Follow {
    /// The `ID`s of the shapes of `page` that are on a locked layer: one walk of the page for all of them.
    fn locked_on(&self, page: u32) -> Result<HashSet<u32>, Problem> {
        let mut ids = Vec::new();
        let mut stack: Vec<&ShapeList> = self.before_all.shapes_of(Owner::Page(page)).into_iter().collect();
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                ids.push(shape.id);
                stack.push(&shape.children);
            }
        }
        Ok(layers::locked_of(&self.before_all, page, &ids, ids.len())?.into_iter().map(|(id, _)| id).collect())
    }
}

impl ActionSink for Follow {
    /// Whether the write is to a shape of a page, other than the item's own, that is on a locked layer.
    fn bars(&self, target: &CellAddress) -> bool {
        let SheetRef::Shape(at) = &target.sheet else { return false };
        let Owner::Page(page) = at.owner else { return false };
        if target.sheet == self.own || !layers::has_locked_layer(&self.before_all, page) {
            return false;
        }
        let Some(shape) = self.before_all.shape(at) else { return false };
        let mut locked = self.locked.borrow_mut();
        let on_page = locked.entry(page).or_insert_with(|| {
            self.locked_on(page).unwrap_or_else(|problem| {
                // What cannot be told is not written, and the run is refused.
                self.problem.borrow_mut().get_or_insert(problem);
                HashSet::new()
            })
        });
        on_page.contains(&shape.id) || self.problem.borrow().is_some()
    }

    fn follow(&self, before: &Document, after: &mut Document, written: &CellAddress) -> bool {
        if !self.each_write {
            return true;
        }
        match sheet::work_out_cells(after, before, vec![written.clone()]) {
            Ok(()) => true,
            Err(problem) => {
                self.problem.borrow_mut().get_or_insert(problem);
                false
            }
        }
    }
}

/// Sets the cells the `Action` formula of the row `row` of shape `id` of `page`, or with no `id` of the page's own sheet, asks for. Refused in words when nothing it asks for can be done.
pub(crate) fn run(doc: &mut Document, (page, id): (u32, Option<u32>), row: &str, options: &EvalOptions) -> Result<Ran, Problem> {
    let own = match id {
        Some(id) => SheetRef::Shape(require_shape(doc, page, id)?),
        None => require_page(doc, page).map(|()| SheetRef::Page(page))?,
    };
    let at = CellAddress::new(own.clone(), CellAddr::in_row("Actions", None, RowKey::name(row), "Action"));
    // The writes of one item and what follows each draw on one budget of steps, that of one call.
    let _shared = crate::calc_index::SharedSteps::enter(diacraft_calc::Budget::DEFAULT_STEPS);
    let each_write = ordinary::sets_on_recalculation(doc);
    let follow = Follow { before_all: doc.clone(), own, each_write, locked: RefCell::default(), problem: RefCell::default() };
    let mut run =
        diacraft_calc::run_action(doc, &at, options, &Budget::default(), &follow).ok_or_else(|| Problem::failed("the item has no formula to run"))?;
    if let Some(problem) = follow.problem.borrow_mut().take() {
        return Err(problem);
    }
    if run.exhausted {
        return Err(Problem::failed("the item's formula takes too long to work out: nothing was changed"));
    }
    let mut commands: Vec<Effect> = run.commands.iter().copied().filter_map(Effect::of_command_id).collect();
    let mut notes = Vec::new();
    notes.extend(counted(run.failed, "failed and changed no cell: the cell it names is not there, or its formula cannot be worked out"));
    notes.extend(counted(run.barred, "left out: the shape it sets a cell of is on a locked layer"));
    if run.asked == 0 && commands.is_empty() && run.goes.is_empty() {
        if run.in_error && notes.is_empty() {
            notes.push("its formula comes to an error".to_owned());
        }
        return if notes.is_empty() { Ok(Ran::default()) } else { Err(Problem::failed(format!("nothing was changed: {}", notes.join("; ")))) };
    }
    if !follow.each_write {
        sheet::work_out_cells(doc, &follow.before_all, std::mem::take(&mut run.written))?;
    }
    crate::setf_note::note_dropped(run.dropped);
    notes.extend(counted(run.refused, "refused: the sheet cannot take the cell"));
    // One choice does at most as many things as one edit makes `SETF` writes.
    let room = MAX_SETF_WRITES.saturating_sub(run.writes);
    let past = u64::try_from(commands.len().saturating_sub(room)).unwrap_or(u64::MAX);
    commands.truncate(room);
    notes.extend(counted(past, &format!("left out: one choice of an item does at most {MAX_SETF_WRITES} things")));
    let follow = gone_to(doc, row, &run.goes, run.writes == 0 && commands.is_empty(), &mut notes)?;
    Ok(Ran { commands, notes, follow })
}

/// Where the last of `goes` goes: one choice of an item goes one way. A link that is refused is a note beside what the item did, and refuses the item where it did nothing else (`alone`).
fn gone_to(doc: &Document, row: &str, goes: &[Go], alone: bool, notes: &mut Vec<String>) -> Result<Option<Followed>, Problem> {
    let Some((go, earlier)) = goes.split_last() else { return Ok(None) };
    let passed = u64::try_from(earlier.len()).unwrap_or(u64::MAX);
    notes.extend(counted(passed, "left out: one choice of an item follows one link or goes to one page"));
    match followed(doc, row, go) {
        Ok(found) => Ok(Some(found)),
        Err(problem) if alone => Err(problem),
        Err(problem) => {
            notes.push(problem.message);
            Ok(None)
        }
    }
}

/// How many calls came to `what`, in words; none for no call.
fn counted(calls: u64, what: &str) -> Option<String> {
    match calls {
        0 => None,
        1 => Some(format!("1 call of the item {what}")),
        n => Some(format!("{n} calls of the item {what}")),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/behavior/actions/set_cells/tests.rs"]
mod tests;
