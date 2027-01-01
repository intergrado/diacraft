//! Connections worked out from glue formulas (`docs/commands/connectors.md`, "Connections a file's
//! formulas make").
//!
//! A shape whose cells place it on a Connection row `k` of another shape `T` is connected to `T` whether or not the page holds a `Connect` element
//! for the pair. There are three forms: **(a)** a 1-D end whose two cells are
//! `PAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk))`, one record for each end; **(b)** a pin of `LOCTOPAR(PNT(…), Sheet.T!…, …)` and an
//! `ANGLETOPAR` angle read in `T`'s frame, two records, the pin's and the angle's; **(c)** a pin that `PNTX` and `PNTY` pick out of such a
//! `LOCTOPAR`, plus or minus a length, or a bare `LOCTOPAR` pin with a free angle, one record. When a page is opened, [`derive_document`] adds a
//! [`Connect::derived`] record for each glue no `Connect` of the page records for the same shape and cell, and
//! no writer stores one ([`Connects::written`]): a `.diacraft` save keeps the formulas, and the next open derives it again.

mod glued;
mod silent;
mod target_rows;

pub use glued::{FROM_BEGIN, FROM_END};
pub use silent::{CONNECTS_KEY, ListAt, drop_naming, drop_stale, silent_rows};

use glued::Glued;
use target_rows::{MAX_TARGET_ROWS, TargetRows};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_formula::{BinaryOp, Call, CellRef, Expr, Qualifier};

use crate::parts::document::Document;
use crate::parts::part::{Connect, Connects, Page};
use crate::parts::shape::{Shape, ShapeList};
use crate::sheet::cell::{Cell, FormulaSlot};
use crate::sheet::resolve::Resolver;
use crate::sheet::sheet_ref::{Owner, ShapeRef, SheetRef};
use crate::sheet::{RowKey, SectionKey};

/// `ToPart` of a target's first Connection row: the row with `IX` `n` is 100 + `n`.
pub(crate) const TO_CONNECTION_BASE: u32 = 100;

/// The most `+` and `-` terms an offset pin may add before its `PNTX` or `PNTY` (form (c)): a pin of more is no glue of the forms.
const MAX_OFFSET_TERMS: usize = 8;

/// A glue a formula names: the target shape's `ID` and the Connection row, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    shape: u32,
    row: u32,
}

impl Target {
    /// The `ToPart` of the row.
    fn part(self) -> u32 {
        TO_CONNECTION_BASE.saturating_add(self.row.saturating_sub(1))
    }
}

/// Adds the derived records of every page of `doc` and says how many it added: [`derived_by_page`], then [`put_derived`].
///
/// A record is what give a 1-D end: `FromCell` `BeginX` (`FromPart` 9) or `EndX` (12), `ToCell`
/// `Connections.Xk` and `ToPart` 100 + k − 1. A pin's is `FromCell` `PinX` (`FromPart` 14) and an angle's `FromCell` `Angle` (`FromPart` 13), each
/// with the same `ToCell` and `ToPart`; the spec's Q2 leaves these two open, and they are ours until it is settled. `BeginX` and `BeginY` are one
/// end, `EndX` and `EndY` the other and `PinX` and `PinY` the pin, and a record with no `FromCell` says which by its `FromPart`.
///
/// **What makes no record**, and no warning, the cells keeping what the file holds: a target that is not a shape of the page, the
/// shape itself, a row the target does not have (its own, its master's or a style's), two cells of one end or of the pin that name different targets
/// or rows, a cell whose formula is inherited (a member of a master formula names the master's shapes), and any other formula. The forms are matched
/// on the parsed tree a cell holds, never on its text.
///
/// **Cost.** One walk of each page's shapes, with no recursion. A cell is looked at only when its formula is local and parsed, and the match walks a
/// few nodes of it. The rows of a target are read once for each target, and only up to `MAX_TARGET_ROWS`.
pub fn derive_document(doc: &mut Document) -> usize {
    let found = derived_by_page(doc);
    put_derived(doc, found)
}

/// The derived records of each page of `doc` that has some or held some before, by the page's place in [`Document::pages`]: what [`put_derived`] puts in. A reader that keeps a
/// budget charges them between the two.
pub fn derived_by_page(doc: &Document) -> Vec<(usize, Vec<Connect>)> {
    let res = Resolver::new(doc);
    let mut found = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let records = derive_page(&res, page);
        if !records.is_empty() || page.connects.has_derived() {
            found.push((at, records));
        }
    }
    found
}

/// Makes the derived records of each page listed what `found` says: the page's own records stay, in their order, and the derived ones follow them, the ones it held before
/// dropped (so working a page out twice adds nothing). Says how many records it put in. **A record that no formula bears out goes the other way**: one from the text handle of an event whose
/// handle stands elsewhere is taken out ([`crate::handle_glue::drop_loose`]), so every reader that works the glue out drops it too.
pub fn put_derived(doc: &mut Document, found: Vec<(usize, Vec<Connect>)>) -> usize {
    crate::handle_glue::drop_loose(doc);
    let mut added = 0usize;
    for (at, records) in found {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        let page = Arc::make_mut(page);
        added = added.saturating_add(records.len());
        let list: Vec<Connect> = page.connects.iter().filter(|c| !c.derived).cloned().chain(records).collect();
        page.connects = Connects::from_vec(list);
    }
    added
}

/// The derived records of one page, in the order of its shapes (a parent before its members), each shape's begin, end, pin and angle in that order. The page's own records
/// (those not derived) say which cells already have one.
pub(crate) fn derive_page(res: &Resolver<'_>, page: &Page) -> Vec<Connect> {
    derive_page_within(res, page, usize::MAX)
}

/// `derive_page`, stopping once `most` records are made: what a reader that keeps a budget asks, so that it makes no more of them than it can pay for and one.
pub fn derive_page_within(res: &Resolver<'_>, page: &Page, most: usize) -> Vec<Connect> {
    let refs = shape_refs(page);
    let recorded: HashSet<(u32, Glued)> =
        page.connects.iter().filter(|c| !c.derived).filter_map(|c| Some((c.from_sheet, Glued::of_record(c)?))).collect();
    let mut rows = TargetRows { res, refs: &refs, known: HashMap::new() };
    let mut out = Vec::new();
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev());
        if shape.del {
            continue;
        }
        for (glued, target) in glues_of(shape) {
            if out.len() >= most {
                return out;
            }
            if target.shape == shape.id || recorded.contains(&(shape.id, glued)) || !rows.has(target) {
                continue;
            }
            out.push(record(shape.id, glued, target));
        }
    }
    out
}

/// The shapes at the top of `page` whose pin stands on a connection point of another shape of it (forms (b) and (c)), whether a record says so or not. A pin that cannot be worked out, for its
/// shape or its row is not there, is no such pin.
pub fn pins_on_points(res: &Resolver<'_>, page: &Page) -> HashSet<u32> {
    let refs = shape_refs(page);
    let mut rows = TargetRows { res, refs: &refs, known: HashMap::new() };
    let shapes = page.shapes.iter().filter(|shape| !shape.del);
    let on_point = |shape: &&Arc<Shape>| {
        let pin = glues_of(shape).into_iter().find(|(glued, _)| *glued == Glued::Pin);
        pin.is_some_and(|(_, target)| target.shape != shape.id && rows.has(target))
    };
    shapes.filter(on_point).map(|shape| shape.id).collect()
}

/// The connection point that the pin of `shape` stands on by its own formulas (forms (b) and (c)): the `ID` of the shape that has the point, and the number of the point's row, from 1. Neither is
/// looked for.
pub fn pin_point(shape: &Shape) -> Option<(u32, u32)> {
    glues_of(shape).into_iter().find(|(glued, _)| *glued == Glued::Pin).map(|(_, target)| (target.shape, target.row))
}

/// What the own formulas of each of `ends` (a shape of `page`, and whether the end is the one that it begins at) glue it to, as an open of the page works it out (form (a)): the `ID` of the shape and
/// the `ToPart` of its point. `None` for an end whose formulas are no glue, or name a shape or a row that is not there.
///
/// One walk of the page for all of them, and none when no formula is a glue. Whether a record of the page glues the end is not asked.
pub fn ends_on_points(res: &Resolver<'_>, page: &Page, ends: &[(&Shape, bool)]) -> Vec<Option<(u32, u32)>> {
    let named = |(shape, begin): &(&Shape, bool)| {
        let end = if *begin { Glued::Begin } else { Glued::End };
        glues_of(shape).into_iter().find(|(glued, _)| *glued == end).map(|(_, target)| target).filter(|target| target.shape != shape.id)
    };
    let targets: Vec<Option<Target>> = ends.iter().map(named).collect();
    if targets.iter().all(Option::is_none) {
        return vec![None; ends.len()];
    }
    let refs = shape_refs(page);
    let mut rows = TargetRows { res, refs: &refs, known: HashMap::new() };
    targets.into_iter().map(|target| target.filter(|target| rows.has(*target)).map(|target| (target.shape, target.part()))).collect()
}

/// The derived record of the shape `from`, whose pin's formulas put it on the connection point `row` (from 1) of the shape `to`: what an open of the page works out for it.
pub fn pin_record(from: u32, to: u32, row: u32) -> Connect {
    record(from, Glued::Pin, Target { shape: to, row })
}

/// The record of one glue.
fn record(from: u32, glued: Glued, target: Target) -> Connect {
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(glued.cell_name())),
        from_part: Some(glued.part_code()),
        to_sheet: target.shape,
        to_cell: Some(Arc::from(format!("Connections.X{}", target.row))),
        to_part: Some(target.part()),
        derived: true,
        ..Connect::default()
    }
}

/// Where each shape of a page is, by `ID` (the first, where a hostile file repeats one), walked with no recursion.
pub(crate) fn shape_refs(page: &Page) -> HashMap<u32, ShapeRef> {
    refs_in(Owner::Page(page.id), &page.shapes)
}

/// [`shape_refs`] for the shapes `shapes` of the page or master `owner`.
fn refs_in(owner: Owner, shapes: &ShapeList) -> HashMap<u32, ShapeRef> {
    let mut refs = HashMap::new();
    let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
    for (at, shape) in shapes.iter().enumerate().rev() {
        stack.push((ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX)), shape));
    }
    while let Some((at, shape)) = stack.pop() {
        for (i, child) in shape.children.iter().enumerate().rev() {
            stack.push((at.child(u32::try_from(i).unwrap_or(u32::MAX)), child));
        }
        if !shape.del {
            refs.entry(shape.id).or_insert(at);
        }
    }
    refs
}

/// The glues a shape's own formulas make, in the order begin, end, pin, angle.
fn glues_of(shape: &Shape) -> Vec<(Glued, Target)> {
    let sheet = &shape.sheet;
    let local = |name: &str| -> Option<&Expr> {
        match &sheet.cell(name)?.formula {
            FormulaSlot::Local(formula) => formula.ast.as_ref().ok(),
            _ => None,
        }
    };
    let mut out = Vec::new();
    for (glued, x, y) in [(Glued::Begin, "BeginX", "BeginY"), (Glued::End, "EndX", "EndY")] {
        if let (Some(fx), Some(fy)) = (local(x), local(y))
            && let (Some(a), Some(b)) = (end_glue(fx), end_glue(fy))
            && a == b
        {
            out.push((glued, a));
        }
    }
    if let (Some(fx), Some(fy)) = (local("PinX"), local("PinY"))
        && let (Some(a), Some(b)) = (pin_glue(fx, "PNTX"), pin_glue(fy, "PNTY"))
        && a == b
    {
        out.push((Glued::Pin, a));
        if local("Angle").is_some_and(|angle| angle_in_frame_of(angle, a.shape)) {
            out.push((Glued::Angle, a));
        }
    }
    out
}

/// The shape and the `Connection` row, counted from 1, that the formula of `cell` names as the glue of an end (form (a)), whether or not the shape has the row and whether or not the end's other cell names it too.
pub fn end_point(cell: &Cell) -> Option<(u32, u32)> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let target = end_glue(formula.ast.as_ref().ok()?)?;
    Some((target.shape, target.row))
}

/// Whether `shape` is a shape of `page` and has no `Connection` row `row`, counted from 1, by its own sheet, its master's or a style's: false for a shape the page does not hold and for one with more rows than a glue is read with ([`MAX_TARGET_ROWS`]).
pub fn page_lacks_point(res: &Resolver<'_>, page: &Page, shape: u32, row: u32) -> bool {
    let refs = shape_refs(page);
    let Some(at) = refs.get(&shape) else { return false };
    let sheet = SheetRef::Shape(at.clone());
    let section = SectionKey::new("Connection", None);
    if res.rows_held(&sheet, &section).is_none_or(|held| held > MAX_TARGET_ROWS) {
        return false;
    }
    let Some(rows) = res.effective_row_keys(&sheet, &section) else { return false };
    rows.iter().enumerate().all(|(position, found)| {
        let number = match &found.key {
            RowKey::Ix(ix) => ix.saturating_add(1),
            RowKey::Name(_) => u32::try_from(position).unwrap_or(u32::MAX).saturating_add(1),
        };
        number != row
    })
}

/// Form (a): `PAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk))`.
fn end_glue(expr: &Expr) -> Option<Target> {
    let par = call(expr, "PAR", 1)?;
    point_on_row(par.args.first()?.as_ref()?)
}

/// Forms (b) and (c) for one pin cell: `LOCTOPAR(PNT(...), Sheet.T!..., ...)` as it is, or `pick` (`PNTX` for `PinX`, `PNTY` for `PinY`) of it plus or minus lengths.
fn pin_glue(expr: &Expr, pick: &str) -> Option<Target> {
    let mut at = expr;
    for _ in 0..=MAX_OFFSET_TERMS {
        match at {
            Expr::Binary(BinaryOp::Add | BinaryOp::Sub, left, _) => at = left,
            _ => break,
        }
    }
    let inner = match call(at, pick, 1) {
        Some(picked) => picked.args.first()?.as_ref()?,
        // The offset form must pick the coordinate: a bare `LOCTOPAR` plus a length is no glue of the forms.
        None if std::ptr::eq(at, expr) => at,
        None => return None,
    };
    let loc = call(inner, "LOCTOPAR", 3)?;
    let target = point_on_row(loc.args.first()?.as_ref()?)?;
    // The point is read in the target's frame: the second argument is a cell of `Sheet.T`.
    (sheet_of(loc.args.get(1)?.as_ref()?) == Some(target.shape)).then_some(target)
}

/// Whether an `Angle` formula is `ANGLETOPAR(…, Sheet.T!…, …)`: an angle read in the target's frame (form (b)).
fn angle_in_frame_of(expr: &Expr, target: u32) -> bool {
    call(expr, "ANGLETOPAR", 3).and_then(|c| c.args.get(1)?.as_ref()).and_then(sheet_of) == Some(target)
}

/// `PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk)`: one row of one shape, both coordinates.
fn point_on_row(expr: &Expr) -> Option<Target> {
    let pnt = call(expr, "PNT", 2)?;
    let (x, y) = (row_cell(pnt.args.first()?.as_ref()?)?, row_cell(pnt.args.get(1)?.as_ref()?)?);
    match (x, y) {
        ((tx, 'X', kx), (ty, 'Y', ky)) if tx == ty && kx == ky => Some(Target { shape: tx, row: kx }),
        _ => None,
    }
}

/// `Sheet.T!Connections.Xk` or `Sheet.T!Connections.Yk`: the shape, the letter (in capitals) and the row.
fn row_cell(expr: &Expr) -> Option<(u32, char, u32)> {
    let Expr::Ref(r) = expr else { return None };
    let shape = sheet_id(r)?;
    let [section, cell] = r.path.as_slice() else { return None };
    if section.index.is_some() || cell.index.is_some() || !section.name.eq_ignore_ascii_case("Connections") {
        return None;
    }
    let mut chars = cell.name.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let digits = chars.as_str();
    if !matches!(letter, 'X' | 'Y') || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let row: u32 = digits.parse().ok()?;
    (row >= 1).then_some((shape, letter, row))
}

/// The `ID` a reference is qualified by when it is a cell of `Sheet.N`.
fn sheet_of(expr: &Expr) -> Option<u32> {
    match expr {
        Expr::Ref(r) => sheet_id(r),
        _ => None,
    }
}

/// `N` of a reference qualified by `Sheet.N!` alone.
fn sheet_id(r: &CellRef) -> Option<u32> {
    let [Qualifier::Path(segments)] = r.qualifiers.as_slice() else { return None };
    let [word, id] = segments.as_slice() else { return None };
    if word.index.is_some() || id.index.is_some() || !word.name.eq_ignore_ascii_case("Sheet") || !id.name.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    id.name.parse().ok()
}

/// The call `name` (any letter case) with `arity` arguments and no qualifier, as the expression itself.
fn call<'e>(expr: &'e Expr, name: &str, arity: usize) -> Option<&'e Call> {
    match expr {
        Expr::Call(c) if c.is(name) && c.qualifiers.is_empty() && c.args.len() == arity => Some(c),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/doc/src/formula_glue/tests.rs"]
mod tests;
