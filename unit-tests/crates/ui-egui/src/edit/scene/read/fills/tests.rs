use diacraft_doc::work::cells_looked_up;
use diacraft_engine::doc::{Owner, SheetRef};
use serde_json::{Value, json};

use crate::edit::scene::Scene;

/// What a drag's beginning reads of a page of 2,000 shapes is the dragged shape's own cells, once: no other shape's, and none of a shape whose every path has a line.
#[test]
fn the_fills_read_when_a_drag_begins_are_the_dragged_shapes_alone_and_once() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let drops: Vec<Value> = (0..2_000_usize)
        .map(|i| {
            let (x, y) = (0.4 + (i % 50) as f64 * 0.25, 0.4 + (i / 50) as f64 * 0.25);
            json!({"command": "shape.drop", "params": {"master": "rectangle", "page": page, "x": x, "y": y}})
        })
        .collect();
    for batch in drops.chunks(250) {
        session.execute("command.batch", &json!({"commands": batch, "label": "Shapes"})).unwrap();
    }
    session.execute("stencil.open", &json!({"id": "valves-1"})).unwrap();
    let params = json!({"stencil": "valves-1", "master": "valves-1.gate-valve", "page": page, "x": 4.0, "y": 5.0});
    let valve = u32::try_from(session.execute("shape.drop", &params).unwrap()["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let rectangle = doc.pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    let at = doc.find_shape(Owner::Page(page), valve).unwrap();
    let scene = Scene::build(doc, page, session.revision()).unwrap();

    let looked = cells_looked_up(|| scene.read_fills(doc, &[valve]));
    let shapes: Vec<_> = looked
        .iter()
        .filter_map(|(sheet, _)| match sheet {
            SheetRef::Shape(read) if matches!(read.owner, Owner::Page(_)) => Some(read),
            _ => None,
        })
        .collect();
    assert!(!shapes.is_empty(), "the valve's fill is read");
    assert!(shapes.iter().all(|read| **read == at), "and no other shape's cells: {shapes:?}");
    assert!(cells_looked_up(|| scene.read_fills(doc, &[valve])).is_empty(), "once for the scene");
    assert!(cells_looked_up(|| scene.read_fills(doc, &[rectangle])).is_empty(), "every path of a rectangle has a line");
}
