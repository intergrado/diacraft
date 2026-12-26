//! The titles `swimlane.info` tells of a flowchart that another program made as groups: the label stands in the member that is marked as the heading.
//! The model is `swimlane_cells.rs`' sample, its lanes and phases made groups.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeType, Text, TextPart};
use serde_json::json;

use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::{opened, sample, shape_at, typed};
use crate::run;

/// `shape` with the text `text`.
fn saying(mut shape: Shape, text: &str) -> Shape {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }));
    shape
}

/// Makes the shape `id` of the first page a group of an outline and `label`.
fn make_group(doc: &mut Document, id: u32, label: Shape) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    shape.kind = ShapeType::Group;
    shape.children.push(Arc::new(shape_at(id * 10, (0.0, 0.0, 1.0, 1.0))));
    shape.children.push(Arc::new(label));
}

#[test]
fn the_title_of_a_lane_and_of_a_phase_made_as_groups_is_their_heading_members() {
    let mut doc = sample(true);
    let heading = |id: u32| typed(shape_at(id, (0.0, 0.0, 0.5, 1.0)), "Heading");
    // The lanes' master is a group too, whose heading says what a lane says until a person types another title.
    let at = doc.masters.iter().position(|m| m.id == 4).unwrap();
    let lane = Arc::make_mut(doc.masters.get_mut(at).unwrap());
    let shape = Arc::make_mut(lane.shapes.get_mut(0).unwrap());
    shape.kind = ShapeType::Group;
    shape.children.push(Arc::new(saying(heading(2), "Function")));
    make_group(&mut doc, 4, saying(heading(42), "Sales"));
    make_group(&mut doc, 5, saying(shape_at(52, (0.0, 0.0, 0.5, 1.0)), "a member that is no heading"));
    let mut inherits = Shape::new(62);
    inherits.kind = ShapeType::Shape;
    inherits.master_shape = Some(2);
    make_group(&mut doc, 6, inherits);
    make_group(&mut doc, 7, saying(heading(72), "Start"));
    let (mut s, _dir, _path) = opened(&doc);
    let st = structure(&mut s);
    let texts = |part: &str| st[part].as_array().unwrap().iter().map(|p| p["text"].as_str().unwrap().to_owned()).collect::<Vec<_>>();
    assert_eq!(texts("lanes"), ["Sales", "", "Function"], "{st}");
    assert_eq!(texts("phases"), ["Start", ""], "{st}");
    // A lane DiaCraft adds holds its label itself.
    let new = run(&mut s, "swimlane.insert", json!({}))["id"].clone();
    let st = structure(&mut s);
    let added = st["lanes"].as_array().unwrap().iter().find(|lane| lane["id"] == new).unwrap();
    assert_eq!(added["text"], "Function");
}
