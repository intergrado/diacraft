//! The whole text block that a shape holding a part of one is written with.
//!
//! The seven `Text Transform` cells place one block. A shape that holds none of them, itself or by its master, reads the formula of each,
//! and DiaCraft reads a cell that is missing beside others the same way. **The program that opens the file reads such a cell as 0**: a
//! block that says how high it is and not how wide is 0 wide, and puts one letter on a line. A shape that states one of the seven is therefore written with
//! all of them, each length with its own formula and the value that gives and the angle as 0, so that both programs place the block alike.
//!
//! A block that the file saved into holds as it is stays so, whoever wrote it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, Page, Resolver, Shape, ShapeRef, SheetRef, Value, cell_info};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;

/// The lengths of a block, the size before the local pins, which are shares of it.
const LENGTHS: [Length; 6] = [
    Length { name: "TxtWidth", of: "Width", share: 1.0 },
    Length { name: "TxtHeight", of: "Height", share: 1.0 },
    Length { name: "TxtPinX", of: "Width", share: 0.5 },
    Length { name: "TxtPinY", of: "Height", share: 0.5 },
    Length { name: "TxtLocPinX", of: "TxtWidth", share: 0.5 },
    Length { name: "TxtLocPinY", of: "TxtHeight", share: 0.5 },
];
const ANGLE: &str = "TxtAngle";
/// The most XML items that this pass gives one shape: the six lengths and the angle, each a cell with four attributes at the most.
pub(crate) const MOST_ITEMS_A_SHAPE: u64 = 7 * 5;
/// The most bytes of the unit of a size that is copied to the cells of the block: the longest unit is 8.
const MAX_UNIT_BYTES: usize = 8;

/// What a drawing's blocks are read with, and what the walk of it has found.
struct Walk<'d> {
    resolver: Resolver<'d>,
    /// The formula of each of [`LENGTHS`], parsed once and shared by the cells.
    formulas: [FormulaSlot; 6],
    /// The master shapes that hold a part of a block, with the cells each is given: none for one that stays as the file holds it.
    masters: HashMap<ShapeRef, Vec<Named>>,
    found: Vec<(ShapeRef, Vec<Named>)>,
}

/// A cell of the block that no sheet holds is `share` of the cell `of` (the formula the catalogue prints for it, as a number).
struct Length {
    name: &'static str,
    of: &'static str,
    share: f64,
}

/// A cell to write, with its name.
type Named = (&'static str, Cell);

impl<'d> Walk<'d> {
    fn of(doc: &'d Document) -> Walk<'d> {
        let formulas = LENGTHS.each_ref().map(|length| {
            let printed = cell_info(None, length.name).default_formula;
            printed.map_or(FormulaSlot::Absent, |source| Cell::with_formula(source, None).formula)
        });
        Walk { resolver: Resolver::new(doc), formulas, masters: HashMap::new(), found: Vec::new() }
    }

    /// The master shapes that hold a part of a block.
    fn masters(&mut self, held: Option<&Document>) {
        for master in self.resolver.document().masters.iter() {
            if !self.resolver.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
                continue;
            }
            let filed = Filed::of(held.and_then(|doc| doc.master(master.id)).map(|old| &old.shapes));
            each_shape(&master.shapes, |path, shape| {
                if !holds_a_part(shape) {
                    return;
                }
                let at = ShapeRef { owner: Owner::Master(master.id), path: path.to_vec() };
                let cells = if is_filed(&filed, shape) { Vec::new() } else { self.missing(&at, |name| holds(shape, name)) };
                if !cells.is_empty() {
                    self.found.push((at.clone(), cells.clone()));
                }
                self.masters.insert(at, cells);
            });
        }
    }

    /// The shapes of the page that hold a part of a block, themselves or by their masters.
    fn page(&mut self, page: &'d Page, old: Option<&Page>) {
        // An instance has the values of its own size to say when its master shape is given cells: only then has a page that is as the file holds it something to write.
        if self.masters.values().all(Vec::is_empty) && old.is_some_and(|old| old.shapes == page.shapes) {
            return;
        }
        let filed = Filed::of(old.map(|old| &old.shapes));
        each_shape(&page.shapes, |path, shape| {
            let linked = shape.master.is_some() || shape.master_shape.is_some();
            if shape.del || !(holds_any(shape) || (linked && !self.masters.is_empty())) {
                return;
            }
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
            let cells = self.cells_of(&at, shape, &filed);
            if !cells.is_empty() {
                self.found.push((at, cells));
            }
        });
    }

    /// The cells the shape at `at` of a page is given.
    fn cells_of(&self, at: &ShapeRef, shape: &Shape, filed: &Filed<'_>) -> Vec<Named> {
        let step = self.resolver.master_step(at).ok().flatten();
        if let Some(given) = step.as_ref().and_then(|step| self.masters.get(&step.shape)).filter(|given| !given.is_empty()) {
            return self.values_of_its_own(at, shape, given);
        }
        let master = step.as_ref().and_then(|step| self.resolver.shape(&step.shape)).map(|shape| &**shape);
        let either = |name: &str| holds(shape, name) || master.is_some_and(|master| holds(master, name));
        let none = !holds_any(shape) && !master.is_some_and(holds_any);
        if none || is_whole(either) || is_filed(filed, shape) { Vec::new() } else { self.missing(at, either) }
    }

    /// The cells of the block that `held` says the shape at `at` lacks: each length with its formula and the value that gives there, and the angle 0. A length whose size is no number is
    /// left out.
    fn missing(&self, at: &ShapeRef, held: impl Fn(&str) -> bool) -> Vec<Named> {
        let sheet = SheetRef::Shape(at.clone());
        let mut made: Vec<Named> = Vec::new();
        for (length, formula) in LENGTHS.iter().zip(&self.formulas).filter(|(length, _)| !held(length.name)) {
            let Some((value, unit)) = self.value(&sheet, length, &made) else { continue };
            made.push((length.name, Cell { formula: formula.clone(), value: Some(value), unit, ..Cell::default() }));
        }
        if !held(ANGLE) {
            made.push((ANGLE, Cell::angle(0.0)));
        }
        made
    }

    /// The cells of an instance whose master shape is given `given`: the ones whose value is another at the instance's own size, as the recalculation writes a cell that
    /// the master holds.
    fn values_of_its_own(&self, at: &ShapeRef, shape: &Shape, given: &[Named]) -> Vec<Named> {
        let sheet = SheetRef::Shape(at.clone());
        let mut worked: Vec<Named> = Vec::new();
        for length in LENGTHS.iter().filter(|length| !holds(shape, length.name) && given.iter().any(|(name, _)| *name == length.name)) {
            let Some((value, unit)) = self.value(&sheet, length, &worked) else { continue };
            worked.push((length.name, Cell { formula: FormulaSlot::Inherit, value: Some(value), unit, ..Cell::default() }));
        }
        // The size is needed for the local pins, whether or not it is written itself.
        worked.retain(|(name, cell)| given.iter().any(|(given, master)| given == name && master.value != cell.value));
        worked
    }

    /// What `length` works out to on the sheet, with the unit of the size it is a share of. The size is one of `made`, or what the sheet reads.
    fn value(&self, sheet: &SheetRef, length: &Length, made: &[Named]) -> Option<(Value, Option<Arc<str>>)> {
        let size = match made.iter().find(|(name, _)| *name == length.of) {
            Some((_, cell)) => cell,
            None => self.resolver.resolve(sheet, &CellAddr::direct(length.of))?.value.cell?,
        };
        let value = Value::from_number(size.value.as_ref()?.number()? * length.share)?;
        Some((value, size.unit.as_ref().filter(|unit| unit.len() <= MAX_UNIT_BYTES).cloned()))
    }
}

/// The drawing `doc` with the block of every shape whole, or `None` when no shape holds a part of one (the common case, which copies nothing).
///
/// `held` is the drawing the file reads as, for a save into it: a block that it holds as the drawing does is left as it is. With no `held`, every block is written.
///
/// A master shape is given its cells first, with their formulas, and an instance of it the values that are others at its own size. An instance of a master shape that
/// the file holds in part is given the cells itself.
pub(crate) fn text_blocks(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let mut walk = Walk::of(doc);
    walk.masters(held);
    // Of two pages of one number the first counts, in the file as in the drawing.
    let held = held.map(Resolver::new);
    for page in doc.pages.iter() {
        if walk.resolver.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            walk.page(page, held.as_ref().and_then(|held| held.page(page.id)).map(Arc::as_ref));
        }
    }
    if walk.found.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for (shape, cells) in walk.found {
        // The walk found the shape in the drawing this is a copy of. The unknown nodes of its element are counted on past the new cells.
        let Some(mut counted) = out.counted_mut(&SheetRef::Shape(shape)) else { continue };
        for (name, cell) in cells {
            // Refused only where the shape holds as many cells as one may: one more would make a file that no reader opens, so it goes without.
            let _ = counted.set_cell(&CellAddr::direct(name), cell);
        }
    }
    Some(out)
}

fn holds(shape: &Shape, name: &str) -> bool {
    shape.sheet.cells.contains_key(name)
}

fn holds_any(shape: &Shape) -> bool {
    LENGTHS.iter().any(|length| holds(shape, length.name)) || holds(shape, ANGLE)
}

/// Whether the shape of a master holds a part of a block and not the whole: the shapes that a save gives cells.
fn holds_a_part(shape: &Shape) -> bool {
    !shape.del && holds_any(shape) && !is_whole(|name| holds(shape, name))
}

/// Whether `held` says that all seven cells are there.
fn is_whole(held: impl Fn(&str) -> bool) -> bool {
    LENGTHS.iter().all(|length| held(length.name)) && held(ANGLE)
}

/// Whether the file holds the block of `shape` as the drawing does: the same cells, on a shape of the same `ID` that stands for the same master shape.
fn is_filed(filed: &Filed<'_>, shape: &Shape) -> bool {
    filed.shape(shape.id).is_some_and(|old| {
        let same = |name: &str| old.sheet.cells.get(name) == shape.sheet.cells.get(name);
        (old.master, old.master_shape) == (shape.master, shape.master_shape) && LENGTHS.iter().all(|length| same(length.name)) && same(ANGLE)
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vsdx/src/pages/text_blocks/tests.rs"]
mod tests;
