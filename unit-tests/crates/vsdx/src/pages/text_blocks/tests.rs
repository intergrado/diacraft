//! Which blocks a save into a file leaves as the file holds them, where the walk over a drawing decides.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Shape, ShapeList};

use super::text_blocks;

/// A shape of 2 by 1 that says one of the seven cells of its block.
fn with_a_part(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    for (name, value) in [("Width", 2.0), ("Height", 1.0), ("TxtPinY", 1.2)] {
        cells.insert(CellName::new(name), Cell::number(value));
    }
    shape
}

fn page(name: &str, shapes: Vec<Shape>) -> Arc<Page> {
    Arc::new(Page { shapes: ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect()), ..Page::new(1, name) })
}

/// A damaged file has two pages of one number, and the second holds none of the shapes of the first.
#[test]
fn a_page_is_held_against_the_first_page_of_its_number_in_the_file() {
    let of = |first: Vec<Shape>| {
        let mut doc = Document::empty();
        doc.pages.push(page("P", first));
        doc.pages.push(page("Q", vec![Shape::new(2)]));
        doc
    };
    let held = of(vec![with_a_part(1)]);
    assert!(text_blocks(&held, Some(&held)).is_none(), "a save with no edit writes no cell");
    let doc = of(vec![with_a_part(1), Shape::new(3)]);
    assert!(text_blocks(&doc, Some(&held)).is_none(), "nor does one that adds a shape beside it");
    assert!(text_blocks(&held, None).is_some(), "a new file has the whole block");
}
