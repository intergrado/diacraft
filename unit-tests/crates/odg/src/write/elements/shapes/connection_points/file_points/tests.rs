use std::sync::Arc;

use diacraft_doc::RawAttrs;

use super::*;

/// A shape that keeps the elements called `names`.
fn keeps(names: &[&str]) -> Shape {
    let mut shape = Shape::default();
    for name in names {
        let el = RawElement { name: Arc::from(*name), attrs: RawAttrs::from_pairs([("draw:id", "4")]), children: Vec::new() };
        shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(el));
    }
    shape
}

#[test]
fn a_shape_keeps_points_of_its_file_whatever_prefix_the_file_has_for_them() {
    assert!(has_elements(&keeps(&["svg:title", "draw:glue-point"])) && has_elements(&keeps(&["d:glue-point"])));
    assert!(!has_elements(&keeps(&["svg:title", "draw:glue-points"])) && !has_elements(&Shape::default()));
    assert_eq!(elements_of(&keeps(&["draw:glue-point", "svg:desc", "draw:glue-point"])).count(), 2);
}

#[test]
fn a_connector_names_a_row_by_its_number_only_where_the_row_has_an_element() {
    let place = Place { angle: 0.0, flip: (false, false), boxed: Boxed::Frame };
    let at = |row| GlueRow { row, point: crate::write::elements::geometry::GluePoint { x: 0.5, y: 0.5, way: None } };
    let found = FilePoints { points: vec![at(4), at(7)], frame: GlueFrame { place, size: (1.0, 1.0) }, stands: true };
    let named: Vec<u32> = (0..10).filter(|row| found.has(*row)).collect();
    assert_eq!(named, [4, 7]);
}
