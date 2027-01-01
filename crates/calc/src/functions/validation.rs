//! The validation functions: the twelve functions a rule's filter and test may use, and the
//! **set**, the one value they make and take ([`Value::Set`]).
//!
//! **Only in a validation evaluation.** A function here works only when [`EvalOptions::validation`](crate::EvalOptions::validation) is set, which the check of a
//! diagram sets and nothing else does. In any other evaluation (a cell's formula, the formula bar, the oracle) each is [`Value::Unsupported`], **as a function
//! the evaluator does not have is**: the saved value stands and nothing here runs.
//!
//! What each answers is the (the numbers are the reference's, the code is ours), and [`DEFS`] says how each reads the drawing. **Nested evaluations stop
//! at [`MAX_NESTED_EVALUATIONS`]**, and the step budget stops a run that is too long.

mod glue;

pub(crate) use glue::GlueIndex;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, MAX_SHAPES_PER_PAGE, Owner, RowKey, SectionKey, ShapeRef, ShapeType, SheetRef};

use crate::eval::calls::convert::{bad_argument, slot};
use crate::eval::calls::registry::{FnDef, Slots, Spelling, eager};
use crate::eval::values::value::{CellError, Value};
use crate::eval::{Env, Evaluator, Site};
use crate::propagate::affected::page_of;
use crate::rules::{LOOP_ERROR, MAX_NESTED_EVALUATIONS};

use glue::glued;

/// The most layers of a page that `ONLAYER` reads on a page's sheet: the engine's own cap for a layer table.
const MAX_LAYER_ROWS: usize = 4_096;

/// The most numbers of a `LayerMember` list read.
const MAX_MEMBER_NUMBERS: usize = 1_024;

/// The most shapes a set holds. A project rule: a page holds at most [`MAX_SHAPES_PER_PAGE`] shapes, and a set is never bigger than one page of them.
const MAX_SET: usize = MAX_SHAPES_PER_PAGE;

/// The codes of the ties by which a shape names what holds it, in the order `PARENTCONTAINERS` follows them: the container it is in, the list it is in, and the containers on
/// whose left, right, top or bottom edge it sits.
const HOLDER_CODES: &[u32] = &[4, 5, 7, 8, 9, 10];

/// The validation functions, and how each reads the drawing (what each answers):
///
/// * `ROLE()`: 1 for a shape with an end cell, as `IS1D` reads; 2 for a container or a list (`User.msvStructureType`, or a `Relationships` cell with ties of
///   code 1 or 2); 4 for a callout (`User.msvStructureType` or a tie of code 6); 0 else; `#REF!` on a page, a master's sheet or the document.
/// * `ONLAYER(name)`: `Name` or `NameUniv` compared without regard to ASCII letter case (project rule); a shape's layers are read from its `LayerMember`
///   cell, as the layers' commands read them.
/// * `GLUEDSHAPES` and `CONNECTEDSHAPES`: sets from the page's `Connect` records, indexed once for a page and charged by their count. A connector glued to a
///   shape at one end is the shape's incoming one-dimensional shape when its **end** is glued, outgoing when its **begin** is. Directions 3 to 5 are a connector's two ends (4 its
///   begin, 5 its end), and for a two-dimensional shape the two-dimensional shapes glued to it by their pin or a control handle (4), those it is glued to so (5) and both (3), a
///   guide left out. Direction 0 of a two-dimensional shape also holds a connector whose own point the shape's pin is glued to.
/// * `CONTAINERMEMBERS()`, `LISTMEMBERS()`, `CALLOUTS()`, `PARENTCONTAINERS()` and `ONBOUNDARYOF()`: the live targets of the shape's `Relationships` ties of
///   codes 1 and 2 (nested ones followed, each once), 2, 3, [`HOLDER_CODES`] (followed upward, each once) and 7 to 10.
/// * `SHAPESONPAGE()`: the top-level shapes of the page it is asked of, guides and deleted-member markers left out. Asked of a shape it is the empty set: a shape names its page
///   (`ThePage!SHAPESONPAGE()`).
/// * `FILTERSET(set, expression)`: a number that is not 0 counts as TRUE, and an expression that cannot be worked out leaves the shape out. So does one that names a Shape Data row the shape
///   lacks, wherever the row stands in it ([`Evaluator::eval_whole`]).
pub(crate) static DEFS: &[FnDef] = &[
    eager("AGGCOUNT", 1, 1, aggcount),
    eager("CALLOUTS", 0, 0, callouts),
    eager("CONNECTEDSHAPES", 1, 1, connectedshapes),
    eager("CONTAINERMEMBERS", 0, 0, containermembers),
    eager("FILTERSET", 2, 2, filterset).spelled(Spelling::Universal),
    eager("GLUEDSHAPES", 1, 1, gluedshapes),
    eager("LISTMEMBERS", 0, 0, listmembers),
    eager("ONBOUNDARYOF", 0, 0, onboundaryof),
    eager("ONLAYER", 1, 1, onlayer),
    eager("PARENTCONTAINERS", 0, 0, parentcontainers),
    eager("ROLE", 0, 0, role),
    eager("SHAPESONPAGE", 0, 0, shapesonpage),
];

impl Evaluator<'_, '_> {
    /// The text of a user cell of a sheet (`User.msvStructureType`).
    fn user_cell_text(&mut self, sheet: &SheetRef, row: &str) -> Option<Arc<str>> {
        let read = self.read_cell(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
        match &read.view {
            Value::Text(t) => Some(Arc::clone(t)),
            _ => None,
        }
    }

    /// Whether the shape holds a tie of the code in its `Relationships` cell.
    fn holds_tie(&mut self, sheet: &SheetRef, code: u32) -> bool {
        self.ties_of(sheet).is_some_and(|t| t.iter().any(|(c, _)| *c == code))
    }
}

fn reference() -> Value {
    Value::Error(CellError::Ref)
}

/// The value of a set.
fn set_value(items: Vec<SheetRef>) -> Value {
    Value::Set(Arc::new(items))
}

/// The function answers as an unknown one does, outside a validation evaluation.
fn closed(ev: &Evaluator<'_, '_>, name: &'static str) -> Option<Value> {
    if ev.options().validation { None } else { Some(Value::unsupported(name)) }
}

/// The shape a call's sheet is, or the answer that says it is none.
fn on_shape(site: &Site<'_>) -> Result<SheetRef, Value> {
    match &site.target.sheet {
        s @ SheetRef::Shape(_) => Ok(s.clone()),
        _ => Err(reference()),
    }
}

fn role(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ROLE") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let structure = ev.user_cell_text(&me, "msvStructureType");
    let structure = structure.as_deref();
    let code = if ev.has_ends(&me) {
        1.0
    } else if matches!(structure, Some("Container" | "List")) || ev.holds_tie(&me, 1) || ev.holds_tie(&me, 2) {
        2.0
    } else if matches!(structure, Some("Callout")) || ev.holds_tie(&me, 6) {
        4.0
    } else {
        0.0
    };
    Value::num(code)
}

/// The layer numbers a `LayerMember` text lists: digits parted by semicolons, at most [`MAX_MEMBER_NUMBERS`].
fn layer_numbers(text: &str) -> Vec<u32> {
    text.split(';').take(MAX_MEMBER_NUMBERS).filter_map(|t| t.trim().parse::<u32>().ok()).collect()
}

fn onlayer(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ONLAYER") {
        return v;
    }
    let wanted = match ev.arg_text(slots, 0) {
        Ok(t) => t,
        Err(e) => return e,
    };
    let names_it = |ev: &mut Evaluator<'_, '_>, page: &SheetRef, ix: u32| -> bool {
        ["Name", "NameUniv"].iter().any(|cell| {
            let read = ev.read_cell(page, &CellAddr::in_row("Layer", None, RowKey::Ix(ix), cell));
            matches!(&read.view, Value::Text(t) if t.eq_ignore_ascii_case(&wanted))
        })
    };
    match site.target.sheet.clone() {
        SheetRef::Shape(at) => {
            let Some(page) = page_of(&SheetRef::Shape(at.clone())) else { return Value::Bool(false) };
            let me = SheetRef::Shape(at);
            let read = ev.read_cell(&me, &CellAddr::direct("LayerMember"));
            let numbers = match &read.view {
                Value::Text(list) => layer_numbers(list),
                // One layer number alone is a number to the cell.
                Value::Number(q) => layer_numbers(&q.stored.to_string()),
                _ => return Value::Bool(false),
            };
            if !ev.steps(numbers.len().saturating_add(1)) {
                return Value::Error(LOOP_ERROR);
            }
            let page = SheetRef::Page(page);
            Value::Bool(numbers.into_iter().any(|ix| names_it(ev, &page, ix)))
        }
        SheetRef::Page(id) => {
            let page = SheetRef::Page(id);
            let rows = match ev.res.effective_rows_within(&page, &SectionKey::new("Layer", None), MAX_LAYER_ROWS) {
                Some(Ok(rows)) => rows,
                Some(Err(_)) => return Value::Error(LOOP_ERROR),
                None => return Value::Bool(false),
            };
            let ixs: Vec<u32> = rows.iter().filter_map(|r| if let RowKey::Ix(ix) = &r.key { Some(*ix) } else { None }).collect();
            if !ev.steps(ixs.len().saturating_add(1)) {
                return Value::Error(LOOP_ERROR);
            }
            Value::Bool(ixs.into_iter().any(|ix| names_it(ev, &page, ix)))
        }
        _ => reference(),
    }
}

/// The direction argument of `GLUEDSHAPES` and `CONNECTEDSHAPES`: a whole number from 0 to `most` (at most 5), else the bad-argument error.
fn direction(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>, most: u32) -> Result<u32, Value> {
    let n = ev.arg_double(site, slots, 0)?.stored;
    [0_u32, 1, 2, 3, 4, 5].into_iter().take_while(|d| *d <= most).find(|d| f64::from(*d) == n).ok_or_else(bad_argument)
}

fn gluedshapes(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "GLUEDSHAPES") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let d = match direction(ev, site, slots, 5) {
        Ok(d) => d,
        Err(e) => return e,
    };
    match glued(ev, &me, d) {
        Ok(items) => set_value(items),
        Err(e) => e,
    }
}

fn connectedshapes(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CONNECTEDSHAPES") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    let d = match direction(ev, site, slots, 2) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let mut out: Vec<SheetRef> = Vec::new();
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    if ev.has_ends(&me) {
        // A connector connects the shapes at its ends: the begin's is the incoming one, the end's the outgoing one.
        let wanted: &[u32] = match d {
            0 => &[4, 5],
            1 => &[4],
            _ => &[5],
        };
        for w in wanted {
            match glued(ev, &me, *w) {
                Ok(items) => out.extend(items.into_iter().filter(|s| seen.insert(s.clone()))),
                Err(e) => return e,
            }
        }
        return set_value(out);
    }
    // A shape is connected to the shape at the other end of each connector glued to it: a connector that ends here comes from the shape at its begin.
    let directions: &[u32] = match d {
        0 => &[1, 2],
        1 => &[1],
        _ => &[2],
    };
    for w in directions {
        let connectors = match glued(ev, &me, *w) {
            Ok(items) => items,
            Err(e) => return e,
        };
        for connector in connectors {
            // Incoming connectors (their end here) lead to the shape at their begin; outgoing ones (their begin here) to the shape at their end.
            let far = if *w == 1 { 4 } else { 5 };
            match glued(ev, &connector, far) {
                Ok(items) => {
                    for item in items {
                        if seen.insert(item.clone()) {
                            if out.len() >= MAX_SET {
                                return Value::Error(LOOP_ERROR);
                            }
                            out.push(item);
                        }
                    }
                }
                Err(e) => return e,
            }
        }
    }
    set_value(out)
}

/// Every target of the ties of the codes, each once, in the order the formula gives them.
fn tied(ev: &mut Evaluator<'_, '_>, me: &SheetRef, codes: &[u32]) -> Vec<SheetRef> {
    let mut seen: HashSet<SheetRef> = HashSet::new();
    let mut out = Vec::new();
    for code in codes {
        for t in ev.live_targets(me, *code) {
            if seen.insert(t.clone()) {
                out.push(t);
            }
        }
    }
    out
}

fn containermembers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CONTAINERMEMBERS") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    // The members, and the members of the members, each once; the shape itself is no member of itself.
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    let mut out: Vec<SheetRef> = Vec::new();
    let mut queue: Vec<SheetRef> = tied(ev, &me, &[1, 2]);
    queue.reverse();
    while let Some(next) = queue.pop() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        if !seen.insert(next.clone()) {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        let mut deeper = tied(ev, &next, &[1, 2]);
        deeper.reverse();
        queue.extend(deeper);
        out.push(next);
    }
    set_value(out)
}

fn listmembers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "LISTMEMBERS") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[2])),
        Err(e) => e,
    }
}

fn callouts(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "CALLOUTS") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[3])),
        Err(e) => e,
    }
}

fn onboundaryof(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "ONBOUNDARYOF") {
        return v;
    }
    match on_shape(site) {
        Ok(me) => set_value(tied(ev, &me, &[7, 8, 9, 10])),
        Err(e) => e,
    }
}

fn parentcontainers(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "PARENTCONTAINERS") {
        return v;
    }
    let me = match on_shape(site) {
        Ok(me) => me,
        Err(e) => return e,
    };
    // What holds the shape and what holds that, each once: a lane names its list by the list's code, and a shape on a container's edge may name it by the edge's code alone.
    let mut seen: HashSet<SheetRef> = HashSet::new();
    seen.insert(me.clone());
    let mut out: Vec<SheetRef> = Vec::new();
    let mut queue: Vec<SheetRef> = tied(ev, &me, HOLDER_CODES);
    queue.reverse();
    while let Some(next) = queue.pop() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        if !seen.insert(next.clone()) {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        let mut higher = tied(ev, &next, HOLDER_CODES);
        higher.reverse();
        queue.extend(higher);
        out.push(next);
    }
    // A read of ties the budget ended gives no target, which is not the same as none.
    if ev.exhausted() {
        return Value::Error(LOOP_ERROR);
    }
    set_value(out)
}

fn shapesonpage(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, _: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "SHAPESONPAGE") {
        return v;
    }
    let owner = match &site.target.sheet {
        SheetRef::Page(id) => Owner::Page(*id),
        SheetRef::Master(id) => Owner::Master(*id),
        SheetRef::Shape(_) => return set_value(Vec::new()),
        _ => return reference(),
    };
    let doc = ev.doc;
    let Some(list) = doc.shapes_of(owner) else { return reference() };
    if !ev.steps(list.len()) {
        return Value::Error(LOOP_ERROR);
    }
    let mut out: Vec<SheetRef> = Vec::new();
    for (at, shape) in list.iter().enumerate() {
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        if out.len() >= MAX_SET {
            return Value::Error(LOOP_ERROR);
        }
        out.push(SheetRef::Shape(ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX))));
    }
    set_value(out)
}

/// The set an argument is, or the answer that says it is none.
fn set_arg(slots: Slots<'_>, i: usize) -> Result<Arc<Vec<SheetRef>>, Value> {
    match slot(slots, i)? {
        Value::Set(s) => Ok(Arc::clone(s)),
        _ => Err(bad_argument()),
    }
}

#[expect(clippy::cast_precision_loss, reason = "a set holds far fewer than 2^53 sheets")]
fn aggcount(ev: &mut Evaluator<'_, '_>, _: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "AGGCOUNT") {
        return v;
    }
    match set_arg(slots, 0) {
        Ok(s) => Value::num(s.len() as f64),
        Err(e) => e,
    }
}

/// Whether a value is TRUE for `FILTERSET`: a Boolean, or a number that is not 0.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(q) => q.stored != 0.0 && !q.stored.is_nan(),
        _ => false,
    }
}

fn filterset(ev: &mut Evaluator<'_, '_>, site: &Site<'_>, slots: Slots<'_>) -> Value {
    if let Some(v) = closed(ev, "FILTERSET") {
        return v;
    }
    let set = match set_arg(slots, 0) {
        Ok(s) => s,
        Err(e) => return e,
    };
    let text = match ev.arg_text(slots, 1) {
        Ok(t) => t,
        Err(e) => return e,
    };
    if site.env.nested + 1 > MAX_NESTED_EVALUATIONS {
        return Value::Error(LOOP_ERROR);
    }
    let mut out: Vec<SheetRef> = Vec::new();
    for member in set.iter() {
        if !ev.steps(1) {
            return Value::Error(LOOP_ERROR);
        }
        let mut env = Env::new(member.clone(), None);
        env.nested = site.env.nested + 1;
        let kept = match ev.read_string_formula(&text, &env) {
            Some(Ok((expr, inner))) => ev.universally(|ev| truthy(&ev.eval_whole(&expr, &inner))),
            _ => false,
        };
        // A run the budget ended says nothing of the members after it: the whole call is the loop error.
        if ev.exhausted() {
            return Value::Error(LOOP_ERROR);
        }
        if kept {
            out.push(member.clone());
        }
    }
    set_value(out)
}
