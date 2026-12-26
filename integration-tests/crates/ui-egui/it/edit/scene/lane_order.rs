//! The order of the pointer's scene on a flowchart with lanes: a shape in a lane is in front of every part of the flowchart, so that a click meets it, after Bring to Front and Send to Back too.

use diacraft_engine::Session;
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

#[test]
fn a_shape_in_a_lane_is_in_front_of_the_flowchart_in_the_scene_after_bring_to_front_and_send_to_back() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let made = session.execute("swimlane.create", &json!({"x": 1.0, "y": 7.0, "length": 6.0, "lanes": 2, "phases": 2})).unwrap();
    let (frame, lane) = (made["frame"].clone(), made["lanes"][0].clone());
    let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 4.0, "y": 6.4})).unwrap();
    let held = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let foremost = |session: &Session| {
        let scene = Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
        scene.items.iter().next_back().map(|item| item.id)
    };
    assert_eq!(foremost(&session), Some(held), "dropped");
    for (id, to) in [(json!(held), "back"), (lane.clone(), "front"), (lane, "back"), (frame, "front")] {
        session.execute("shape.order", &json!({"ids": [id], "to": to})).unwrap();
        assert_eq!(foremost(&session), Some(held), "shape {id} sent to the {to}");
    }
}
