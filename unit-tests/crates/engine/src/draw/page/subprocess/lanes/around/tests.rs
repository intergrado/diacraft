//! Unit tests of what is met round the shapes that move, on pages that no command makes.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, Value};
use diacraft_testkit::fixtures::blank_document;

use super::Around;
use crate::draw::container::{EditWork, Holders};
use crate::draw::page_mut;

/// A shape with its middle at (1, 1) that the container `holder` holds, typed `Container` when `container` says so.
fn held(id: u32, holder: Option<u32>, container: bool) -> Shape {
    let mut shape = Shape::new(id);
    for (name, value) in [("PinX", 1.0), ("PinY", 1.0), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.5), ("LocPinY", 0.5)] {
        shape.counted_sheet().set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(value).unwrap())).unwrap();
    }
    if container {
        let row = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
        shape.counted_sheet().set_cell(&row, Cell::with_formula("\"Container\"", Some(Value::from_text("Container")))).unwrap();
    }
    if let Some(holder) = holder {
        let ties = Cell::with_formula(&format!("SUM(DEPENDSON(4,Sheet.{holder}!SheetRef()))"), Some(Value::from_text("0")));
        shape.counted_sheet().set_cell(&CellAddr::direct("Relationships"), ties).unwrap();
    }
    shape
}

/// Containers 1 to `depth`, each in the next one, and `shapes` shapes after them that the container 1 holds.
fn nested(depth: u32, shapes: u32) -> Document {
    let mut doc = blank_document();
    let page = page_mut(&mut doc, 1).unwrap();
    for id in 1..=depth {
        page.shapes.push(Arc::new(held(id, (id < depth).then_some(id + 1), true)));
    }
    for id in depth + 1..=depth + shapes {
        page.shapes.push(Arc::new(held(id, Some(1), false)));
    }
    doc
}

#[test]
fn every_container_out_from_a_shape_is_met_once() {
    let doc = nested(3, 1);
    let holders = Holders::read(&doc, 1).unwrap();
    let going = HashSet::from([4]);
    let met = Around::new(&holders, &going).of(4).unwrap();
    assert_eq!(met.len(), 1);
    assert_eq!((met[0].holders.clone(), met[0].lanes.len()), (vec![1, 2, 3], 0));
    // A container that goes is met by nothing: what it holds goes with it.
    let going = HashSet::from([1, 4]);
    assert!(Around::new(&holders, &going).of(4).unwrap().is_empty());
}

/// A thousand shapes in the innermost of a thousand containers: what is met is read once, and gone through for each shape.
#[test]
fn what_was_read_before_is_charged_again_for_each_shape() {
    const N: u32 = 1_000;
    let doc = nested(N, N);
    let going: HashSet<u32> = (N + 1..=2 * N).collect();
    let _budget = EditWork::enter_with(300_000);
    let holders = Holders::read(&doc, 1).unwrap();
    let mut around = Around::new(&holders, &going);
    around.of(N + 1).expect("one shape is within the budget");
    let refused = (N + 1..=2 * N).find_map(|shape| around.of(shape).err());
    assert!(refused.is_some_and(|problem| problem.message.contains("steps of work")), "a million looks are not made for nothing");
}
