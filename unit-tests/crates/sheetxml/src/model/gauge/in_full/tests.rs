//! The figures of a drawing as a `.vsdx` file says it: a shared sheet counts in every shape, and what the writer may give is counted for each thing.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Section, Shape, ShapeList, Sheet};

use super::{save_figures_in_full, save_growth_in_full};
use crate::model::{Allowance, save_figures};

/// The shapes of the page.
const SHAPES: u32 = 20;

/// A sheet of a path and two other sections, of a cell each.
fn sheet() -> Arc<Sheet> {
    let section = |name: &str| {
        let mut section = Section::new(name, None);
        section.cells.insert(CellName::new("NoShow"), Cell::number(0.0));
        Arc::new(section)
    };
    Arc::new(Sheet { sections: ["Geometry", "Scratch", "User"].map(section).into_iter().collect(), ..Sheet::default() })
}

/// A page of shapes that all hold one sheet, or each a sheet of its own that says the same.
fn drawing(shared: bool) -> Document {
    let one = sheet();
    let shapes = (1..=SHAPES)
        .map(|id| {
            let mut shape = Shape::new(id);
            shape.sheet = if shared { Arc::clone(&one) } else { sheet() };
            Arc::new(shape)
        })
        .collect();
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(shapes);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn a_sheet_that_several_shapes_hold_is_counted_in_each_of_them() {
    let nothing = Allowance::default();
    let (shared, apart) = (save_figures_in_full(&drawing(true), nothing), save_figures_in_full(&drawing(false), nothing));
    assert_eq!((shared.part_items, shared.part_bytes), (apart.part_items, apart.part_bytes));
    assert!(save_figures(&drawing(true)).part_items < shared.part_items, "a `.diacraft` file says the sheet once");
}

#[test]
fn what_the_writer_may_give_is_counted_for_each_shape_and_path() {
    let doc = drawing(true);
    let items = |allowance| save_figures_in_full(&doc, allowance).part_items;
    let nothing = items(Allowance::default());
    assert_eq!(items(Allowance { shape: 7, ..Allowance::default() }) - nothing, u64::from(SHAPES) * 7);
    assert_eq!(items(Allowance { path: 1000, ..Allowance::default() }) - nothing, u64::from(SHAPES) * 1000);
}

#[test]
fn an_edit_that_gives_a_shape_a_path_of_its_own_grows_by_what_the_writer_may_give_it() {
    let before = drawing(true);
    let mut next = before.clone();
    let page = Arc::make_mut(next.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let path = Arc::make_mut(&mut Arc::make_mut(&mut shape.sheet).sections[0]);
    path.cells.insert(CellName::new("NoLine"), Cell::number(1.0));
    let allowance = Allowance { path: 1000, ..Allowance::default() };
    assert!(save_growth_in_full(&before, &next, allowance).items >= 1000);
}
