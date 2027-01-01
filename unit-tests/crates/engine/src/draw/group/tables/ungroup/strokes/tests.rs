//! The strokes of a table's lines, as they are written back.

use diacraft_doc::{Cell, CellAddr, SectionKey, Shape, Value};

use super::Frame;
use crate::draw::group::tables::ungroup::cover::{Axis, Piece};

#[test]
fn strokes_are_written_into_the_outline_they_were_read_from() {
    let mut lines = Shape::default();
    let mut sheet = lines.counted_sheet();
    for (name, value) in [("PinX", 1.0), ("PinY", 0.5), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 2.0), ("Height", 1.0)] {
        sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::number9(value))).expect("a cell");
    }
    // An outline another program numbered.
    sheet.section_mut(&SectionKey::new("Geometry", Some(1))).expect("a section");
    Frame { width: 2.0, height: 1.0 }.write_strokes(&mut lines, &[Piece { axis: Axis::Across, at: 0.0, from: 0.0, to: 1.0 }]);
    let outlines: Vec<_> = lines.sheet.sections.iter().map(|section| (section.ix, section.rows.len())).collect();
    assert_eq!(outlines, [(Some(1), 2)]);
}
