//! What a cell takes of the lines of its look.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RawAttrs, RawElement, RawNode, SectionKey, Shape, Value};

use super::give_line;

/// A shape with the cells `cells` and one `Geometry` section.
fn shape(cells: &[(&str, f64)]) -> Shape {
    let mut shape = Shape::default();
    let mut sheet = shape.counted_sheet();
    for &(name, value) in cells {
        sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::number9(value))).expect("a cell");
    }
    sheet.section_mut(&SectionKey::new("Geometry", Some(0))).expect("a section");
    shape
}

#[test]
fn what_stands_after_a_section_stays_there_when_the_cell_takes_the_new_cells_of_a_line() {
    let mut cell = shape(&[("Width", 1.0), ("LinePattern", 0.0)]);
    // An element DiaCraft does not read, after the two cells and the section.
    let unknown = RawElement { name: Arc::from("Mark"), attrs: RawAttrs::new(), children: Vec::new() };
    cell.passthrough.push(3, RawNode::Element(unknown));
    let pen = shape(&[("LinePattern", 1.0), ("LineColor", 0.0), ("LineWeight", 0.01)]);
    let _ = give_line(&mut cell, &pen);
    let places: Vec<u32> = cell.passthrough.iter().map(|placed| placed.after).collect();
    // Four cells now, and the section.
    assert_eq!((cell.sheet.cell("LineWeight").is_some(), places), (true, vec![5]));
}
