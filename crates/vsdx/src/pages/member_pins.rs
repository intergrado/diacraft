//! The local pin a grouped instance is written with, so that a program that works no formulas out puts the part where it belongs.
//!
//! A member of a group that comes from a master holds its own `PinX`, `PinY`, `Width` or `Height` and leaves `LocPinX` and `LocPinY` to the master. LibreOffice
//! Draw takes a local pin the member does not hold as 0 and draws the part half its size off; a shape on the page itself it reads right. The member is therefore
//! written both cells, **with the value that holds and `F="Inh"`**: the cell says nothing of its own, and the master's formula still runs when the part changes size.
//!
//! The value is the one the drawing reads for the member: the master's saved value, since a member whose own result differs holds its own `Inh` cell already (the
//! recalculation writes it). A master that holds no such cell gives the member none.

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeRef, SheetRef, Source};

use crate::pages::follow::each_shape;

/// The cells a member holds that move or size it: a member that holds one is read with its own box, and needs its local pin written.
const BOX_CELLS: [&str; 4] = ["PinX", "PinY", "Width", "Height"];
/// The most XML items that this pass gives one shape: two cells, each with four attributes at the most.
pub(crate) const MOST_ITEMS_A_SHAPE: u64 = 2 * 5;
/// The cells written.
const PIN_CELLS: [&str; 2] = ["LocPinX", "LocPinY"];
/// The most bytes of a master's value and unit that are copied to its members. A file sets the text and every member gets a copy, so a long one is not copied: the
/// longest number a cell holds is 24 bytes and the longest unit 8.
const MAX_VALUE_BYTES: usize = 32;
const MAX_UNIT_BYTES: usize = 8;

/// The cells to give one member, and its sheet.
struct Work {
    member: SheetRef,
    cells: Vec<(&'static str, Cell)>,
}

/// The drawing `doc` with the local pin on every grouped instance that needs it, or `None` when no member does (the common case, which copies nothing).
///
/// `held` is the drawing the file reads as, for a save into it: a page whose shapes and connections are the file's is not written again, so it is left as it is. With
/// no `held`, every page is written.
///
/// A member is a shape inside a group, at any depth; it needs the cells when it inherits from a master (its own `Master`, or the `MasterShape` of an ancestor's
/// `Master`) and holds one of `PinX`, `PinY`, `Width` and `Height` itself. A cell it holds already, whatever it says, stays. A page whose `ID` another page has is left
/// alone: the master of a member is found by the page's `ID`.
pub(crate) fn member_pins(doc: &Document, held: Option<&Document>) -> Option<Document> {
    // Of two pages of one number the first counts, in the file as in the drawing.
    let held = held.map(Resolver::new);
    let resolver = Resolver::new(doc);
    let mut found = Vec::new();
    for page in doc.pages.iter() {
        if held.as_ref().and_then(|held| held.page(page.id)).is_some_and(|old| old.shapes == page.shapes && old.connects == page.connects) {
            continue;
        }
        if resolver.page(page.id).is_some_and(|first| std::ptr::eq(first.as_ref(), page.as_ref())) {
            each_shape(&page.shapes, |path, shape| {
                found.extend(pins(&resolver, page.id, path, shape));
            });
        }
    }
    if found.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for work in found {
        // A member the walk found is there in the copy, which is the drawing it walked. The unknown nodes of its element are counted on past the new cells.
        let Some(mut counted) = out.counted_mut(&work.member) else { continue };
        for (name, cell) in work.cells {
            // Refused only where the member holds as many cells as a shape may: one more would make a file that no reader opens, so it goes without.
            let _ = counted.set_cell(&CellAddr::direct(name), cell);
        }
    }
    Some(out)
}

/// The cells the shape at `path` of the page `page` is to be given, or `None` when it needs none.
fn pins(resolver: &Resolver<'_>, page: u32, path: &[u32], shape: &Shape) -> Option<Work> {
    // A path of one step is a shape on the page itself.
    if path.len() < 2 || shape.del || !BOX_CELLS.iter().any(|name| shape.sheet.cells.contains_key(*name)) {
        return None;
    }
    let missing: Vec<&str> = PIN_CELLS.into_iter().filter(|name| !shape.sheet.cells.contains_key(*name)).collect();
    if missing.is_empty() {
        return None;
    }
    let member = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
    let cells: Vec<(&'static str, Cell)> = missing.into_iter().filter_map(|name| Some((name, pin_of(resolver, &member, name)?))).collect();
    (!cells.is_empty()).then_some(Work { member, cells })
}

/// The `Inh` cell that says what `name` holds on the member at `at`: the value and the unit of its master shape's cell. `None` when the master has none, or its
/// value is no short number or its unit is long.
fn pin_of(resolver: &Resolver<'_>, at: &SheetRef, name: &str) -> Option<Cell> {
    let found = resolver.resolve(at, &CellAddr::direct(name))?;
    if !matches!(found.value.source, Source::Master(_)) {
        return None;
    }
    let master = found.value.cell?;
    let value = master.value.as_ref().filter(|v| v.text().len() <= MAX_VALUE_BYTES && v.number().is_some())?;
    if master.unit.as_ref().is_some_and(|unit| unit.len() > MAX_UNIT_BYTES) {
        return None;
    }
    Some(Cell { formula: FormulaSlot::Inherit, value: Some(value.clone()), unit: master.unit.clone(), ..Cell::default() })
}
