use std::sync::Arc;

use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::copy_shapes;

#[test]
fn a_copy_holds_the_data_of_the_drawing_as_it_was_and_makes_none_of_its_own() {
    let shape = ShapeBuilder::new(1).cell_u("PinX", "1", "IN").cell_u("PinY", "1", "IN").cell_u("Width", "1", "IN").cell_u("Height", "1", "IN");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    assert!(copy_shapes(&doc, 1, &[1]).unwrap().contents.from.diacraft.is_none());
    assert!(doc.set_diacraft_child_as_given("simulation", Some(Vec::new())));
    let held = Arc::clone(doc.diacraft.as_ref().unwrap());
    let clip = copy_shapes(&doc, 1, &[1]).unwrap();
    assert!(doc.set_diacraft_child_as_given("simulation", None));
    assert!(Arc::ptr_eq(&held, clip.contents.from.diacraft.as_ref().unwrap()));
}
