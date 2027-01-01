//! The numbers that a shape of an OpenDocument file keeps in it when it is a member of a group.
//!
//! The commands that put a shape in a group tie its size and its place to the group. An `.odg` says the four numbers in the markup of the shape, and a formula beside a number rides on a style
//! of the shape's own. **A shape of another program keeps its element and its style byte for byte when it is grouped**, so the file holds the numbers. A shape that DiaCraft wrote has a style of its own with
//! DiaCraft's data, and one that the file does not hold yet is written with one: their ties ride there, as those of an instance of a master do. **A flat drawing takes no tie**: the formula names the group by
//! its `ID`, and a flat file has no document file to keep the `ID` of a group in.

use std::collections::HashMap;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeRef, SheetRef, WriteOrigin,
};
use diacraft_odg::{HeldPage, PageShapes};

use super::OdgState;
use super::flatten::Flattened;
use crate::draw::is_tie_to;

/// The cells that a tie to the group is written in.
const TIED: [&str; 4] = ["Width", "Height", "PinX", "PinY"];

/// A page of the file that a save writes into: the shapes the file holds, those that an earlier save flattened, and the page as the file has it.
struct Held<'a> {
    shapes: &'a PageShapes,
    flattened: &'a Flattened,
    page: Option<&'a Page>,
    flat: bool,
}

/// The shapes of a page as the file has it, by `ID`, each with the group it is in.
pub(super) type OfFile<'a> = HashMap<u32, (&'a Shape, Option<u32>)>;

impl Held<'_> {
    /// Whether the file takes the tie in the cell `name` of the shape `id`, which it holds, or which is new to a flat drawing, to the group `group` of the page `page`: the file has a formula there already,
    /// or the shape is one that DiaCraft wrote and that came into the group since. (A shape that was in the group with a number keeps it, so that a save with no edit stays one.)
    fn takes_tie(&self, of_file: &OfFile<'_>, (id, group): (u32, u32), name: &str, page: u32) -> bool {
        match of_file.get(&id) {
            Some((shape, _)) if holds_formula(shape, name) => true,
            Some((_, round)) => !self.flat && *round != Some(group) && (self.shapes.has_tier2(id) || self.flattened.was_flattened(page, id)),
            None => !self.flat,
        }
    }
}

/// `doc` with the number in place of each tie to its group that the file is not given, or `None` when there is none. `state` is what the engine keeps of the file, and `baseline` the drawing as it was last
/// read or saved.
pub(super) fn with_held_numbers(doc: &Document, state: &OdgState, baseline: Option<&Document>, flat: bool) -> Option<Document> {
    let ids: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let aligned = state.index().aligned_to(&ids);
    let index = aligned.as_ref().unwrap_or(state.index());
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(shapes) = index.page(at) else { continue };
        let read = shapes.held_page().map(HeldPage::page).or_else(|| baseline?.pages.iter().find(|of_file| of_file.id == page.id));
        writes_of_page(page, &Held { shapes, flattened: state.flattened(), page: read.map(|page| &**page), flat }, &mut writes);
    }
    if writes.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    out.write_batch(writes).ok()?;
    Some(out)
}

/// Adds the numbers of the page's members to `writes`. One look at each member of a group.
fn writes_of_page(page: &Page, held: &Held<'_>, writes: &mut Vec<(SheetRef, CellWrite)>) {
    let mut of_file: Option<OfFile<'_>> = None;
    let mut groups: Vec<(Vec<u32>, &Shape)> = Vec::new();
    for (step, shape) in (0_u32..).zip(page.shapes.iter()).filter(|(_, shape)| !shape.children.is_empty()) {
        groups.push((vec![step], shape));
    }
    while let Some((path, group)) = groups.pop() {
        for (step, member) in (0_u32..).zip(group.children.iter()).filter(|(_, member)| !member.del) {
            let place = || path.iter().copied().chain([step]).collect::<Vec<u32>>();
            if !member.children.is_empty() && path.len() < MAX_SHAPE_DEPTH {
                groups.push((place(), member));
            }
            // An instance of a master carries its ties, as DiaCraft's data of the instance.
            if member.master.is_some() || member.master_shape.is_some() {
                continue;
            }
            let ties = TIED.into_iter().filter_map(|name| Some((name, member.sheet.cell(name).filter(|cell| is_tie(cell, group.id))?)));
            for (name, cell) in ties {
                if !held.flat && held.shapes.ordinal(member.id).is_none() {
                    continue;
                }
                if held.takes_tie(of_file.get_or_insert_with(|| by_id(held.page)), (member.id, group.id), name, page.id) {
                    continue;
                }
                let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: place() });
                let number = Cell { formula: FormulaSlot::Absent, error: None, ..cell.clone() };
                writes.push((sheet, CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(number), origin: WriteOrigin::Drawing }));
            }
        }
    }
}

/// Whether the cell is a tie to the group `group` and has a number to keep.
fn is_tie(cell: &Cell, group: u32) -> bool {
    matches!(&cell.formula, FormulaSlot::Local(formula) if is_tie_to(&formula.source, group))
        && cell.value.as_ref().is_some_and(|value| value.number().is_some())
}

/// Whether the shape holds the cell `name` with a formula of its own.
fn holds_formula(shape: &Shape, name: &str) -> bool {
    shape.sheet.cell(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

/// The shapes of `page` with the group each is in.
pub(super) fn by_id(page: Option<&Page>) -> OfFile<'_> {
    let mut shapes = HashMap::new();
    let Some(page) = page else { return shapes };
    let mut lists = vec![(&page.shapes, None)];
    while let Some((list, round)) = lists.pop() {
        for shape in list.iter() {
            shapes.entry(shape.id).or_insert((&**shape, round));
            if !shape.children.is_empty() {
                lists.push((&shape.children, Some(shape.id)));
            }
        }
    }
    shapes
}
