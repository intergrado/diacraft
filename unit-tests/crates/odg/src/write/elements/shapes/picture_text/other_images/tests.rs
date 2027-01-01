use std::sync::Arc;

use diacraft_doc::{ForeignData, Placed, RawAttrs};

use super::*;

/// A frame that keeps the elements `kept`, each with whether it stood after the picture shown.
fn frame(kept: &[(&str, u32)]) -> Shape {
    let mut shape = Shape { foreign: Some(Arc::new(ForeignData::default())), ..Shape::new(1) };
    let nodes = kept.iter().map(|(name, after)| {
        let element = RawElement { name: Arc::from(*name), attrs: RawAttrs::from_pairs([("xlink:href", "Pictures/b.png")]), children: Vec::new() };
        Placed { after: *after, node: RawNode::Element(element) }
    });
    shape.ext.make_mut().odf.kept.kept = diacraft_doc::Passthrough::from_nodes(nodes.collect());
    shape
}

#[test]
fn the_images_of_a_frame_are_told_from_its_other_children_with_their_places() {
    let shape = frame(&[("draw:image", 0), ("svg:title", 1), ("d:image", 1), ("draw:glue-point", 1)]);
    let found: Vec<(bool, &str)> = images_of(&shape).map(|(is_after, el)| (is_after, &*el.name)).collect();
    assert_eq!(found, [(false, "draw:image"), (true, "d:image")]);
    assert!(holds_another(&shape));
}

#[test]
fn a_frame_of_one_picture_and_a_shape_that_shows_none_hold_no_other() {
    assert!(!holds_another(&frame(&[("svg:title", 1)])));
    assert!(!holds_another(&Shape::new(1)));
    assert!(!holds_another(&Shape { foreign: None, ..frame(&[("draw:image", 1)]) }));
}
