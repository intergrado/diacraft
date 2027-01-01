use std::collections::HashMap;

use diacraft_bpmn::write::model::Key;
use diacraft_doc::{Owner, ShapeRef};

use super::super::wanted::{Kind, PageWanted, Wanted};
use super::*;

/// Outer, middle and inner sub-processes drawn in reverse order are written outer before middle before inner.
#[test]
fn nested_sub_processes_are_written_outer_first() {
    let shape = |rank: usize| (ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(rank).unwrap_or(0)] }, rank);
    let drawn = Drawn { shapes: HashMap::from([(30, shape(2)), (20, shape(1)), (10, shape(0))]) };
    let key = |shape: u32| Key::Shape { page: 1, shape };
    let wanted = |shape: u32, holds: Vec<Key>| Wanted { key: key(shape), shape, kind: Kind::Expandable, attached_to: None, holds };
    let mut page = PageWanted::default();
    page.shapes = vec![wanted(30, vec![key(20)]), wanted(20, vec![key(10)]), wanted(10, Vec::new())];
    arrange(&drawn, &mut page);
    let order: Vec<u32> = page.shapes.iter().map(|shape| shape.shape).collect();
    assert_eq!(order, [30, 20, 10]);
}
