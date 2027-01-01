//! The handles of the parts of a flowchart with lanes: a lane, a phase and a list of a file hold `NoObjHandles` 1 and show their handles all the
//! same, and any other shape that holds it shows none.

use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

fn shown(scene: &Scene, id: u32) -> bool {
    !scene.get(id).unwrap().no_obj_handles
}

#[test]
fn a_part_of_a_flowchart_with_lanes_shows_its_handles_whatever_its_cell_holds_and_another_shape_does_not() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let made = session.execute("swimlane.create", &json!({"x": 1.0, "y": 7.0, "length": 6.0, "lanes": 2, "phases": 2})).unwrap();
    let mut parts: Vec<u32> = ["frame", "lane_list", "phase_list"].iter().map(|key| u32::try_from(made[*key].as_u64().unwrap()).unwrap()).collect();
    for key in ["lanes", "phases"] {
        parts.extend(made[key].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()));
    }
    assert_eq!(parts.len(), 7, "{made}");
    let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 9.0, "y": 2.0})).unwrap();
    let other = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let all: Vec<u32> = parts.iter().copied().chain([other]).collect();
    session.execute("shape.set_behavior", &json!({"ids": all, "show_handles": false})).unwrap();
    let scene = Scene::build(session.document().unwrap(), page, session.revision()).unwrap();
    for id in &parts {
        assert!(shown(&scene, *id), "part {id} of {made}");
    }
    assert!(!shown(&scene, other), "a shape of no flowchart is as its cell says");
    // A scene built after a change of another shape keeps them.
    session.execute("shape.move", &json!({"ids": [other], "dx": 0.5, "dy": 0.0})).unwrap();
    let after = Scene::build_after(Some(&scene), session.document().unwrap(), page, session.revision()).unwrap();
    assert!(after.reads.kept > 0, "the scene is built from the one before it: {:?}", after.reads);
    for id in &parts {
        assert!(shown(&after, *id), "part {id} after a change of another shape");
    }
    assert!(!shown(&after, other));
}
