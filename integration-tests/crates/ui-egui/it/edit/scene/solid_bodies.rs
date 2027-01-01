//! A built-in shape that looks solid is a thing for the pointer: a click on its body, away from its lines, takes it, and what lies behind it is not taken there.

use diacraft_engine::draw::shape_corners;
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

use crate::edit::text::editing::{click_at, edit_window, shape_ids};

/// The reach of a click in this test, in inches: smaller than the window's, so that a line near the place does not take it.
const NEAR: f64 = 0.005;

/// Shapes of different kinds, each with a place on its body where it draws no line, in shares of its box: a block arrow of one dimension, a 3-D box, a symbol with solid marks, one of lines alone in a
/// group, one with marks on its own figure, a fluid power symbol of one dimension, a sign, a body whose outlines cross, furniture drawn to a scale, a plain figure.
const BODIES: [(&str, (f64, f64)); 10] = [
    ("arrows.block-single", (0.692, 0.508)),
    ("servers-3d.web-server", (0.708, 0.525)),
    ("ee-semiconductors.diode", (0.508, 0.275)),
    ("ee-composite-assemblies.amplifier", (0.392, 0.508)),
    ("ee-rotating-mechanical.armature", (0.508, 0.492)),
    ("me-fluid-power-equipment.accumulator", (0.258, 0.508)),
    ("symbols.coffee", (0.758, 0.758)),
    ("landmark-shapes.bus", (0.442, 0.392)),
    ("cubicles.straight-workstation", (0.275, 0.775)),
    ("drawing-tools.rectangle", (0.508, 0.408)),
];

#[test]
fn a_click_on_the_body_of_a_solid_shape_takes_it_and_not_what_lies_behind() {
    for (master, (across, up)) in BODIES {
        let mut w = edit_window([1280.0, 900.0]);
        let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
        let behind = json!({"tool": "rectangle", "points": [[1.0, 2.0], [7.0, 7.0]], "page": page});
        let behind = u32::try_from(w.state_mut().execute("shape.draw", &behind).unwrap()["id"].as_u64().unwrap()).unwrap();
        // A metric page: the shares above are places on the figures that drops have there.
        let scale = json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"});
        w.state_mut().execute("page.scale", &scale).unwrap();
        let answer = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": 4.0, "y": 5.0})).unwrap();
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        assert!(shape_ids(&w).contains(&behind));
        let corners = shape_corners(w.state().session().document().unwrap(), page, id).unwrap();
        let along = |a: f64, b: f64, c: f64| a + across * (b - a) + up * (c - a);
        let at = (along(corners[0].0, corners[1].0, corners[3].0), along(corners[0].1, corners[1].1, corners[3].1));
        let scene = Scene::build(w.state().session().document().unwrap(), page, 0).unwrap();
        assert_eq!(scene.hit(at, NEAR).map(|item| item.id), Some(id), "{master} at {at:?}, before the shape {behind}");
        w.state_mut().select(&[]);
        click_at(&mut w, at.0, at.1);
        assert_eq!(w.state().selection(), [id], "{master}: a click at {at:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
