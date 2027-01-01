//! A shape in a lane stays in front of the flowchart: the parts of a flowchart with lanes lie in bands of the drawing order behind the shapes on them,
//! which Bring to Front and Send to Back keep.

use diacraft_engine::Session;
use serde_json::json;

use super::parts::{Parts, flowchart};
use crate::draw::container::container::order;
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::odg_build::Dir;

/// The fill of the shape in the lane, which nothing else of the drawing has.
const FILL: &str = "#C81EC8";
/// The ink of the frame's and the lanes' bars.
const BAR: &str = "#115472";

/// Whether the shape `held` is in front of every part, in the drawing's order and in a picture exported from it.
fn assert_in_front(s: &mut Session, parts: &Parts, held: u32, after: &str) {
    let order = order(doc(s));
    let place = |id: u32| order.iter().position(|other| *other == id).unwrap();
    for part in parts.all() {
        assert!(place(held) > place(part), "{after}: shape {held} is behind part {part}: {order:?}");
    }
    let dir = Dir::new();
    let path = dir.path("page.svg");
    run(s, "file.export", json!({"path": path}));
    let svg = std::fs::read_to_string(&path).unwrap().to_ascii_uppercase();
    let last = |ink: &str| svg.rfind(ink).unwrap_or_else(|| panic!("{after}: the picture shows no {ink}"));
    assert!(last(FILL) > last(BAR), "{after}: the picture draws a bar over the shape");
}

#[test]
fn a_shape_in_a_lane_stays_in_front_of_the_flowchart_after_bring_to_front_and_send_to_back() {
    let (mut s, parts) = flowchart("us", "horizontal");
    let held = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.4})));
    run(&mut s, "shape.format", json!({"ids": [held], "fill": FILL}));
    assert_in_front(&mut s, &parts, held, "dropped");
    for to in ["back", "backward", "front", "forward"] {
        run(&mut s, "shape.order", json!({"ids": [held], "to": to}));
        assert_in_front(&mut s, &parts, held, &format!("the shape sent {to}"));
    }
    for (part, name) in [(parts.lanes[0], "a lane"), (parts.phases[0], "a phase"), (parts.frame, "the frame"), (parts.lane_list, "the list of lanes")]
    {
        for to in ["front", "back"] {
            run(&mut s, "shape.order", json!({"ids": [part], "to": to}));
            assert_in_front(&mut s, &parts, held, &format!("{name} sent {to}"));
        }
    }
}
