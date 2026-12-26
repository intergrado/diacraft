//! **The cells that tell the time, as a VSDX file holds them** (of `docs/commands/clipboard.md`).
//!
//! An edit works its cells out with no clock, and a built-in master is built with none, so a cell that calls `NOW()` holds no value in the drawing, or a 0 that stands for one. The program that
//! opens a VSDX file works such a cell out on the page that it opens first and shows a stored 0 on the others, as 30 December 1899 in a date field. A saved `NOW()` is the moment of the save, so
//! the file holds what each such cell reads then.
//!
//! * **It is the file's and not the drawing's**: [`put_in`] gives it to the copy that is written, in the masters and on the pages.
//! * A cell that the file saved into holds with the same formula has the value it has there, so a save with no edit writes the bytes it wrote.
//! * A cell with no answer is written as it is: the print date of a drawing that was never printed, and a cell past the steps of a save.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, Evaluator, cached_unit, encode, utc_iso};
use diacraft_doc::{
    CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Lookup, MAX_SHAPE_DEPTH, Owner, Resolver, SectionKey, Shape, ShapeList,
    ShapeRef, Sheet, SheetRef, Value, WriteOrigin,
};

use crate::draw::fields::{CLOCK_CALLS, Env};

/// The steps of the evaluator that one save may spend on these cells: those of one commit.
const STEPS: u64 = Budget::DEFAULT_STEPS;

/// A cell that calls the clock and holds no value.
struct Lacking<'d> {
    sheet: SheetRef,
    addr: CellAddr,
    cell: &'d Cell,
}

/// The shapes of a file, by the page or the master they are in and their `ID`.
type Filed<'d> = HashMap<(Owner, u32), &'d Shape>;

/// The drawing with a value in each cell that calls the clock and holds none, or `None` when no cell is given one. `file` is the drawing as its file reads, for a save into that file, and `env` says
/// the moment of the save.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>, env: &Env) -> Option<Document> {
    // With no file to ask, a 0 in the drawing of another program is the value that its file held.
    let zero_too = file.is_some() || diacraft_doc::units_are_ours_to_state(doc);
    let lacking = lacking(doc, zero_too);
    if lacking.is_empty() {
        return None;
    }
    let held = file.map(|file| (file, filed(file)));
    // The last save, for the cells that ask for it, is this one.
    let mut saved = doc.clone();
    if let Some(iso) = env.now.and_then(utc_iso) {
        Arc::make_mut(&mut saved.props).modified = Some(Arc::from(iso));
    }
    let saved = env.document(&saved);
    let mut ctx = EvalCtx::new(env.options(), Budget::with_steps(STEPS));
    let resolver = Resolver::new(&saved);
    let mut evaluator = Evaluator::new(&saved, &mut ctx);
    let mut writes = Vec::new();
    for Lacking { sheet, addr, cell } in lacking {
        let there = held.as_ref().and_then(|(file, shapes)| cell_there(file, shapes, doc, &sheet, &addr));
        let edit = if let Some(there) = there.filter(|there| there.formula.text() == cell.formula.text()) {
            as_there(there, cell)
        } else {
            let value = evaluator.evaluate(&CellAddress::new(sheet.clone(), addr.clone()));
            if evaluator.exhausted() {
                break;
            }
            encode(&value).map(|result| {
                let unit = cached_unit(&resolver, &sheet, &addr, &result, false);
                CellEdit::Cached { value: Value::from_text(&result.v), error: None, unit }
            })
        };
        writes.extend(edit.map(|edit| (sheet, CellWrite { addr, edit, origin: WriteOrigin::Evaluation })));
    }
    if writes.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    if let Err(why) = out.write_batch(writes) {
        log::warn!("the cells that tell the time were written as they are: {why}");
        return None;
    }
    Some(out)
}

/// The write that gives `cell` the value it has in the file, or `None` where it has that one or the file holds none.
fn as_there(there: &Cell, cell: &Cell) -> Option<CellEdit> {
    let value = there.value.clone().filter(|value| cell.value.as_ref() != Some(value))?;
    Some(CellEdit::Cached { value, error: there.error.clone(), unit: there.unit.clone().map_or(CachedUnit::Keep, CachedUnit::Set) })
}

/// The cell of `file` at the address that `addr` is in `doc`: a shape is found by its `ID`.
fn cell_there<'f>(file: &'f Document, shapes: &Filed<'f>, doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<&'f Cell> {
    let held: &'f Sheet = match sheet {
        SheetRef::Shape(at) => &shapes.get(&(at.owner, doc.shape(at)?.id))?.sheet,
        other => file.sheet_of(other)?,
    };
    if let Lookup::Found(cell) = held.lookup(addr) { Some(cell) } else { None }
}

/// The shapes of `file`: the first with an `ID`, if a page or a master repeats it.
fn filed(file: &Document) -> Filed<'_> {
    let mut shapes = Filed::new();
    for (owner, list) in lists(file) {
        for (shape, _) in list.walk() {
            shapes.entry((owner, shape.id)).or_insert(&**shape);
        }
    }
    shapes
}

/// The shapes of each page and of each master.
fn lists(doc: &Document) -> impl Iterator<Item = (Owner, &ShapeList)> {
    let pages = doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes));
    pages.chain(doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes)))
}

/// The cells of `doc` that call the clock and hold no value, `zero_too` with those that hold a 0 with no unit.
fn lacking(doc: &Document, zero_too: bool) -> Vec<Lacking<'_>> {
    let mut found = Vec::new();
    in_sheet(&doc.sheet, zero_too, || SheetRef::Document, &mut found);
    for page in doc.pages.iter() {
        in_sheet(&page.sheet, zero_too, || SheetRef::Page(page.id), &mut found);
    }
    for master in doc.masters.iter() {
        in_sheet(&master.sheet, zero_too, || SheetRef::Master(master.id), &mut found);
    }
    for (owner, list) in lists(doc) {
        in_list(list, owner, &mut Vec::new(), zero_too, &mut found);
    }
    found
}

fn in_list<'d>(list: &'d ShapeList, owner: Owner, path: &mut Vec<u32>, zero_too: bool, found: &mut Vec<Lacking<'d>>) {
    if path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (place, shape) in (0u32..).zip(list.iter()).filter(|(_, shape)| !shape.del) {
        path.push(place);
        in_sheet(&shape.sheet, zero_too, || SheetRef::Shape(ShapeRef { owner, path: path.clone() }), found);
        in_list(&shape.children, owner, path, zero_too, found);
        path.pop();
    }
}

fn in_sheet<'d>(sheet: &'d Sheet, zero_too: bool, at: impl Fn() -> SheetRef, found: &mut Vec<Lacking<'d>>) {
    for (name, cell) in sheet.cells.iter().filter(|(_, cell)| lacks(cell, zero_too)) {
        found.push(Lacking { sheet: at(), addr: CellAddr { section: None, row: None, cell: name.clone() }, cell });
    }
    for section in sheet.sections.iter().filter(|section| !section.del) {
        let key = || Some(SectionKey { name: section.name.clone(), ix: section.ix });
        for (name, cell) in section.cells.iter().filter(|(_, cell)| lacks(cell, zero_too)) {
            found.push(Lacking { sheet: at(), addr: CellAddr { section: key(), row: None, cell: name.clone() }, cell });
        }
        for row in section.rows.iter().filter(|row| !row.del) {
            for (name, cell) in row.cells.iter().filter(|(_, cell)| lacks(cell, zero_too)) {
                if let Some(row) = row.key(section.name.as_str()) {
                    found.push(Lacking { sheet: at(), addr: CellAddr { section: key(), row: Some(row), cell: name.clone() }, cell });
                }
            }
        }
    }
}

/// Whether `cell` calls the clock and holds no value, or, with `zero_too`, a 0 with no unit.
fn lacks(cell: &Cell, zero_too: bool) -> bool {
    let empty = cell.value.as_ref().is_none_or(|value| zero_too && cell.unit.is_none() && value.number() == Some(0.0));
    empty && matches!(&cell.formula, FormulaSlot::Local(formula) if formula.calls_any(&CLOCK_CALLS))
}
