//! The run of an action cell when its item is chosen: what its formula asks for, made as it is reached.
//!
//! * [`run_action`] works the formula out once, on the sheet that holds the row, as a cell's own formula is worked out. **Each `SETF` it reaches writes at that moment** on a copy of the drawing that
//!   the rest of the working-out reads (`action/writes.rs`): a later call, and a formula that depends on the written cell, read what it wrote. What was read before a write stays as
//!   it was read. The caller's drawing takes the copy at the end, and takes nothing where the budget ran out or the caller gives the run up.
//! * A `DOCMD` waits until the working-out has ended: its number is handed back, in the order the calls were reached. So do `HYPERLINK` and `GOTOPAGE`: where they say to go is handed back.
//! * What follows a write in a drawing (the formulas that read the cell and their own `SETF`, the glued lines, the containers) is the caller's ([`ActionSink::follow`]).
//! * No recalculation comes here: `cells.rs` gives an action cell its saved value.

mod writes;

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, SheetRef};
use diacraft_formula::Call;

use crate::eval::calls::setf::OpenCalls;
use crate::eval::values::value::Value;
use crate::eval::{Budget, CellAddress, Env, EvalCtx, EvalOptions, Evaluator, OperandMode, SetfMode};
use crate::rules::{BAD_ARGUMENT_ERROR, LOOP_ERROR, MAX_SETF_QUEUED};

pub(crate) use writes::{Writes, write_now};

/// What the caller of [`run_action`] answers for.
pub trait ActionSink {
    /// Whether the write to `target` is to be left out, as one to a shape on a locked layer is.
    fn bars(&self, target: &CellAddress) -> bool;

    /// Makes of `after`, the drawing with the cell `written` just written, what follows from it as after any write; `before` is the drawing without the write. → `false` to give the whole run up.
    fn follow(&self, before: &Document, after: &mut Document, written: &CellAddress) -> bool;
}

/// Where a `HYPERLINK` or a `GOTOPAGE` call says to go. Nothing here follows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Go {
    /// The address and the place inside it that `HYPERLINK` gives, each empty where the call gives none.
    Link { address: String, sub_address: String, extra_info: String, new_window: bool, frame: String },
    /// The name of a page that `GOTOPAGE` gives: empty where the call gives no text.
    Page { name: String },
}

/// What a run did and what it asked for.
#[derive(Debug, Default)]
pub struct ActionRun {
    /// The cells that were given another formula, each once, in the order they were first written.
    pub written: Vec<CellAddress>,
    /// The writes made: a cell written twice counts twice.
    pub writes: usize,
    /// The numbers of the commands asked for, in the order their calls were reached. Nothing here runs one.
    pub commands: Vec<u32>,
    /// Where the calls say to go, in the order they were reached.
    pub goes: Vec<Go>,
    /// The `SETF` calls that asked for a write, those the sink barred not counted.
    pub asked: u64,
    /// The `SETF` calls that came to an error: each changes no cell.
    pub failed: u64,
    /// The calls not made: those past [`MAX_SETF_WRITES`](crate::rules::MAX_SETF_WRITES) writes, and those past [`MAX_SETF_QUEUED`] calls.
    pub dropped: u64,
    /// The writes the document refused (a row marked deleted, a limit of a sheet).
    pub refused: u64,
    /// The writes the sink barred.
    pub barred: u64,
    /// Whether the formula as a whole came to an error.
    pub in_error: bool,
    /// Whether the budget ran out: the drawing is as it was.
    pub exhausted: bool,
    /// Whether the sink gave the run up: the drawing is as it was.
    pub given_up: bool,
}

/// Works out the formula of the action cell `at`, which its sheet or its master holds, and makes its writes on `doc`. `None` for a cell with no formula that parses.
pub fn run_action(doc: &mut Document, at: &CellAddress, options: &EvalOptions, budget: &Budget, sink: &dyn ActionSink) -> Option<ActionRun> {
    let options = EvalOptions { operands: OperandMode::Live, setf: SetfMode::Perform, validation: false, ..options.clone() };
    let mut ctx = EvalCtx::new(options, *budget);
    let start = writes::first(doc.clone());
    let (in_error, made) = {
        let mut ev = Evaluator::new(&start.doc, &mut ctx);
        let found = ev.res.resolve(&at.sheet, &at.addr)?;
        let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
        let formula = Arc::clone(formula);
        let Ok(expr) = &formula.ast else { return None };
        let on: SheetRef = found.on.clone();
        let mut env = Env::new(on, found.rebind.clone());
        env.cell = Some(at.addr.clone());
        ev.work_named(&formula, &env);
        ev.writes = Some(Box::new(Writes::new(&start, sink, Arc::clone(&formula), env.clone())));
        ev.ctx.calls = OpenCalls { commands: Some(Vec::new()), ..OpenCalls::default() };
        let in_error = ev.eval(expr, &env).is_failure();
        (in_error, ev.writes.take()?)
    };
    let OpenCalls { commands, goes, failed, over, .. } = std::mem::take(&mut ctx.calls);
    let exhausted = ctx.stats.budget_exhausted;
    let (mut run, ended, given_up) = made.end();
    if !exhausted && !given_up {
        *doc = ended.clone();
    }
    run.commands = commands.unwrap_or_default();
    run.goes = goes;
    run.failed = failed;
    run.dropped = run.dropped.saturating_add(over);
    run.in_error = in_error;
    run.exhausted = exhausted;
    run.given_up = given_up;
    Some(run)
}

/// A call of an action cell whose item was chosen that acts outside the drawing: `DOCMD`, `HYPERLINK` or `GOTOPAGE`, each worth 0 and kept for the caller. `None` for any other call, and in any other cell.
pub(crate) fn command(ev: &mut Evaluator<'_, '_>, c: &Call, env: &Env) -> Option<Value> {
    if ev.ctx.calls.commands.is_none() || !c.qualifiers.is_empty() {
        return None;
    }
    // An earlier release spelled the functions that act with an underscore before the name.
    let name = c.name.strip_prefix('_').unwrap_or(&c.name);
    if name.eq_ignore_ascii_case("HYPERLINK") || name.eq_ignore_ascii_case("GOTOPAGE") {
        return Some(go(ev, c, env, name.eq_ignore_ascii_case("HYPERLINK")));
    }
    if !c.is("DOCMD") {
        return None;
    }
    docmd(ev, c, env)
}

/// `DOCMD(id)`: 0, and the number kept when it is a whole one.
// Limits the command to a whole u32.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the command is a whole from 0 to u32::MAX")]
fn docmd(ev: &mut Evaluator<'_, '_>, c: &Call, env: &Env) -> Option<Value> {
    let [Some(id)] = c.args.as_slice() else { return Some(Value::Error(BAD_ARGUMENT_ERROR)) };
    let value = ev.eval(id, env);
    if value.is_failure() {
        return Some(value);
    }
    let number = match ev.read_double_arith(&value, env) {
        Ok(quantity) => quantity.stored,
        Err(error) => return Some(error),
    };
    if number.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&number) {
        return Some(Value::num(0.0));
    }
    let calls = &mut ev.ctx.calls;
    if let Some(commands) = calls.commands.as_mut() {
        if commands.len() < MAX_SETF_QUEUED {
            commands.push(number as u32);
        } else {
            calls.over = calls.over.saturating_add(1);
        }
    }
    Some(Value::num(0.0))
}

/// `HYPERLINK` (`link`) or `GOTOPAGE`: 0, and where it says to go kept. A call in error is the value of the error; a call whose address is no text goes nowhere.
fn go(ev: &mut Evaluator<'_, '_>, c: &Call, env: &Env, link: bool) -> Value {
    if c.args.is_empty() || c.args.len() > if link { 5 } else { 1 } {
        return Value::Error(BAD_ARGUMENT_ERROR);
    }
    let mut texts = [String::new(), String::new(), String::new(), String::new()];
    let mut new_window = false;
    for (at, arg) in c.args.iter().enumerate() {
        let Some(arg) = arg else { continue };
        let value = ev.eval(arg, env);
        if value.is_failure() {
            return value;
        }
        if at == 3 {
            new_window = match ev.read_bool(&value, env) {
                Ok(open) => open,
                Err(error) => return error,
            };
            continue;
        }
        // The four texts are the address, the place, the extra information and the frame, the window standing between the third and the fourth.
        let Some(text) = texts.get_mut(if at == 4 { 3 } else { at }) else { continue };
        let Value::Text(found) = value else {
            // An argument that is no text gives 0 and nothing; `GOTOPAGE` then names no page, which is said when it is chosen.
            if link {
                return Value::num(0.0);
            }
            continue;
        };
        if !ev.work(found.len()) {
            return Value::Error(LOOP_ERROR);
        }
        *text = found.to_string();
    }
    let [address, sub_address, extra_info, frame] = texts;
    let go = if link {
        // Neither an address nor a place inside one: there is nothing to follow.
        if address.trim().is_empty() && sub_address.trim().is_empty() {
            return Value::num(0.0);
        }
        Go::Link { address, sub_address, extra_info, new_window, frame }
    } else {
        Go::Page { name: address }
    };
    let calls = &mut ev.ctx.calls;
    if calls.goes.len() < MAX_SETF_QUEUED {
        calls.goes.push(go);
    } else {
        calls.over = calls.over.saturating_add(1);
    }
    Value::num(0.0)
}
