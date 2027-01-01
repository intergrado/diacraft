use diacraft_calc::Budget;
use diacraft_doc::Document;
use diacraft_vdx::Limits;

use super::*;

/// Two connectors of page 1 with no path, each with a corner to turn: from (1, 5) to (4, 2), and from (5, 5) to (8, 2).
fn two_connectors() -> Document {
    let connector = |id: u32, x: u32| {
        format!(
            "<Shape ID='{id}' Type='Shape'><XForm1D><BeginX>{x}</BeginX><BeginY>5</BeginY><EndX>{}</EndX><EndY>2</EndY></XForm1D><Misc><ObjType>2</ObjType></Misc><Geom IX='0'/></Shape>",
            x + 3
        )
    };
    let xml = format!(
        "<VisioDocument xmlns='http://schemas.microsoft.com/visio/2003/core'><Pages><Page ID='1' NameU='P' Name='P'><Shapes>{}{}</Shapes></Page></Pages></VisioDocument>",
        connector(1, 1),
        connector(2, 5)
    );
    diacraft_vdx::read(xml.as_bytes(), &Limits::default()).unwrap().into_parts().0
}

/// How many rows the path of shape `id` has.
fn rows(doc: &Document, id: u32) -> usize {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == PATH).map(|section| section.rows.len()).sum()
}

#[test]
fn past_the_most_a_connector_gets_the_straight_line() {
    let mut doc = two_connectors();
    route(&mut doc, u64::MAX, Budget::DEFAULT_STEPS, 1).unwrap();
    assert!(rows(&doc, 1) > 2, "routed: {}", rows(&doc, 1));
    assert_eq!(rows(&doc, 2), 2, "straight");
}

#[test]
fn past_the_steps_every_connector_gets_the_straight_line() {
    let mut doc = two_connectors();
    route(&mut doc, u64::MAX, 0, 100).unwrap();
    assert_eq!((rows(&doc, 1), rows(&doc, 2)), (2, 2));
}

#[test]
fn a_drawing_with_no_such_connector_is_left_as_it_is() {
    let mut doc = two_connectors();
    route(&mut doc, u64::MAX, Budget::DEFAULT_STEPS, 100).unwrap();
    assert!(rows(&doc, 1) > 0, "routed once");
    let routed = doc.clone();
    route(&mut doc, u64::MAX, Budget::DEFAULT_STEPS, 100).unwrap();
    assert_eq!(doc, routed);
}
