//! A page shared with a drawing's a run of shapes at a time: it holds what a page shared whole holds.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Section, Shape, ShapeList, Sheet, Value};

use super::HeldShapes;
use crate::model::hold_shapes_once;

/// A shape as a reader makes one, whose sheet holds `value` and a section.
fn shape(id: u32, value: u32) -> Arc<Shape> {
    let mut sheet = Sheet::default();
    for name in ["PinX", "Width"] {
        sheet.cells.insert_read(CellName::new(name), Cell::constant(Value::from_text(&format!("{value}.{}", name.len()))));
    }
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert_read(CellName::new("NoFill"), Cell::constant(Value::from_text(&value.to_string())));
    sheet.sections.push(Arc::new(section));
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(sheet);
    Arc::new(shape)
}

/// The place in `held` of the shape that is the very allocation of each of `read`.
fn places(read: &[Arc<Shape>], held: &ShapeList) -> Vec<Option<usize>> {
    read.iter().map(|shape| held.iter().position(|other| Arc::ptr_eq(shape, other))).collect()
}

#[test]
fn a_page_shared_a_run_at_a_time_holds_what_one_shared_whole_holds() {
    let held: ShapeList = (0..10).map(|id| shape(id, 100 + id)).collect();
    // The page says shape 3 otherwise, has the last shape in front of the others' place, and has one that the drawing has not.
    let page = [0u32, 9, 1, 2, 3, 4, 5, 6, 7, 8, 77];
    let read = || -> Vec<Arc<Shape>> { page.iter().map(|id| shape(*id, if *id == 3 { 5 } else { 100 + *id })).collect() };
    let mut whole = ShapeList::from_vec(read());
    let _twins = hold_shapes_once(&mut whole, &held);
    let whole = places(&whole.iter().cloned().collect::<Vec<_>>(), &held);
    assert_eq!(whole, [Some(0), Some(9), Some(1), Some(2), None, Some(4), Some(5), Some(6), Some(7), Some(8), None]);
    for run in [1, 3, 4, 100] {
        let mut shapes = read();
        let mut page = HeldShapes::new(&held);
        for from in (0..shapes.len()).step_by(run) {
            let to = (from + run).min(shapes.len());
            let read: Vec<usize> = shapes[from..to].iter().map(|shape| Arc::as_ptr(&shape.sheet).addr()).collect();
            let twins = page.hold_run(&mut shapes[from..to], from);
            let shared = places(&shapes[from..to], &held).iter().flatten().count();
            assert_eq!((twins.sheets.len(), twins.sections.len()), (shared, shared), "a run of {run} from {from}");
            assert!(twins.sheets.keys().all(|sheet| read.contains(sheet)), "a twin stands for a sheet that was read");
        }
        assert_eq!(places(&shapes, &held), whole, "runs of {run}");
    }
}
