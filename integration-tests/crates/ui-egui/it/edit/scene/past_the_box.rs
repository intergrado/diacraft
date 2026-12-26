//! A click on the part of a picture that stands outside the box of its shape takes the shape: a hook of a coat rack, the edge of a gate that is thicker than its box, the swing of that gate. And no click takes a part out of such a picture.

use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

/// How near the pointer must be to a line to meet it, in inches.
const TOL: f64 = 0.01;

/// Each master with a point of its picture, in shares of the longer side of its box from the middle of the box.
const POINTS: [(&str, (f64, f64)); 4] = [
    ("office-accessories.coat-rack", (0.189, 0.109)),
    ("office-accessories-classic.coat-rack", (0.188, 0.108)),
    ("garden-accessories-classic.chain-link-gate", (0.2, 0.027)),
    // Its swing, a curve. The pointer looks for a part of a group no farther from the frame than half the longer side, so the upper part of the swing takes no click.
    ("garden-accessories-classic.chain-link-gate", (0.3865, 0.352)),
];

#[test]
fn a_click_on_a_picture_outside_its_box_takes_the_shape() {
    for (master, (across, up)) in POINTS {
        let mut session = landscape_session();
        let page = session.document().unwrap().pages.get(0).unwrap().id;
        let answer = session.execute("shape.drop", &json!({"master": master, "page": page, "x": 5.5, "y": 4.25})).unwrap();
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        let doc = session.document().unwrap();
        let per_inch = units_per_inch(doc, page);
        let corners = shape_corners(doc, page, id).unwrap().map(|(x, y)| (x / per_inch, y / per_inch));
        let (width, height) = (corners[2].0 - corners[0].0, corners[2].1 - corners[0].1);
        let middle = (corners[0].0 + width / 2.0, corners[0].1 + height / 2.0);
        let long = width.max(height);
        let at = (middle.0 + across * long, middle.1 + up * long);
        assert!((at.0 - middle.0).abs() > width / 2.0 || (at.1 - middle.1).abs() > height / 2.0, "{master}: the point is outside the box");
        let scene = Scene::build(doc, page, session.revision()).unwrap();
        assert_eq!(scene.hit(at, TOL).map(|item| item.id), Some(id), "{master}: a click at {at:?}");
        assert!(scene.hit_child(id, at, TOL).is_none(), "{master}: a second click takes a part of the picture");
        // Beside the picture there is nothing to take.
        assert!(scene.hit((middle.0 + 0.7 * long, middle.1 + 0.7 * long), TOL).is_none(), "{master}: a click beside it");
    }
}
