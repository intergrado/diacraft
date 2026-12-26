//! A page that is read back shape by shape beside the drawing's own: what it holds of its own while it is read.

use std::sync::{Arc, Weak};

use diacraft_doc::{Cell, CellName, Shape, ShapeList, Sheet, Value};
use diacraft_sheetxml::{SheetReader, SheetTally};

use super::{PageTwin, RUN_SHAPES};
use crate::limits::{Caps, Limits};

/// A sheet of its own for each `id`.
fn sheet(id: u32) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(&format!("{id}.5"))));
    sheet
}

fn shape(id: u32, sheet: Arc<Sheet>) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = sheet;
    Arc::new(shape)
}

#[test]
fn a_run_of_shapes_is_let_go_of_once_it_is_whole_by_the_page_and_by_the_table_of_what_was_met() {
    let count = u32::try_from(RUN_SHAPES * 2 + 10).unwrap();
    let held: ShapeList = (0..count).map(|id| shape(id, Arc::new(sheet(id)))).collect();
    let mut sheets = SheetReader::new(Caps::sheets(&Limits::default())).with_sharing();
    let mut twin = PageTwin::new(&held, sheets.units_met());
    let mut shapes: Vec<Arc<Shape>> = Vec::new();
    let mut read: Vec<Weak<Sheet>> = Vec::new();
    for id in 0..count {
        let own = sheets.share_sheet(sheet(id), &SheetTally::default());
        read.push(Arc::downgrade(&own));
        shapes.push(shape(id, own));
        twin.hold_run(&mut sheets, &mut shapes);
        let own = read.iter().filter(|sheet| sheet.strong_count() > 0).count();
        assert_eq!(own, shapes.len() % RUN_SHAPES, "after {} shapes", shapes.len());
    }
    let shared = shapes.iter().zip(&held).take_while(|(read, held)| Arc::ptr_eq(read, held)).count();
    assert_eq!(shared, RUN_SHAPES * 2, "the shapes of the runs that are whole are the drawing's own");
}
