use std::sync::Arc;

use diacraft_doc::{Cell, CellName, ForeignData, Media, RawAttrs, RawElement, RawNode, Value};

use super::*;

/// A foreign shape whose image has the attributes `attrs` and shows no picture that is held.
fn unheld(attrs: &[(&str, &str)]) -> Shape {
    let mut foreign = ForeignData::default();
    foreign.ext.make_mut().odf.raw = RawAttrs::from_pairs(attrs.iter().copied());
    Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::new(1) }
}

#[test]
fn a_picture_that_is_not_held_is_linked_where_its_image_says() {
    let linked = unheld(&[("xlink:type", "simple"), ("xlink:href", "../plan.svg")]);
    assert_eq!(address(&linked), Some("../plan.svg"));
    assert!(shows_picture(&linked));
}

#[test]
fn a_shape_with_no_address_that_a_file_can_hold_shows_no_linked_picture() {
    for shape in [Shape::new(1), unheld(&[]), unheld(&[("xlink:href", "")]), unheld(&[("xlink:href", "a\u{1}.png")])] {
        assert_eq!(address(&shape), None, "{:?}", shape.foreign);
        assert!(!shows_picture(&shape));
    }
}

#[test]
fn a_picture_that_is_held_is_no_linked_one() {
    let mut held = unheld(&[("xlink:href", "a.png")]);
    let media = Media { part: Arc::from("a.png"), content_type: Arc::from("image/png"), bytes: Arc::from([1u8, 2, 3]) };
    Arc::make_mut(held.foreign.as_mut().unwrap()).picture = Some(Arc::new(media));
    assert_eq!(address(&held), None);
    assert!(shows_picture(&held));
}

/// The picture of an object stands for the object, a line is written as a line, and a group as its members.
#[test]
fn the_frame_of_an_object_a_line_and_a_group_are_no_linked_pictures() {
    let linked = || unheld(&[("xlink:href", "a.png")]);
    let mut object = linked();
    let element = RawElement { name: "draw:object".into(), attrs: RawAttrs::default(), children: Vec::new() };
    object.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(element));
    assert_eq!(not_held(&object), Some("a.png"), "the frame of the object names it still");
    let mut line = linked();
    Arc::make_mut(&mut line.sheet).cells.insert(CellName::new("BeginX"), Cell::constant(Value::from_number(1.0).unwrap()));
    let mut group = linked();
    group.children.push(Arc::new(Shape::new(2)));
    for shape in [object, line, group] {
        assert_eq!(address(&shape), None);
    }
}
