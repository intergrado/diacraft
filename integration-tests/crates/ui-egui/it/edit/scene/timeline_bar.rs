//! A timeline's bar is a thing: a click in its middle takes it, and so does a press that drags it. The bar of the Line timeline is a line, and takes a click on it alone.

use diacraft_engine::draw::shape_corners;
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

use crate::edit::text::editing::{click_at, edit_window, shape_ids};
use crate::support::{Window, run_command};

/// A place in the middle of a timeline from (1, 5) to (6, 5), between its first two interim marks.
const MIDDLE: (f64, f64) = (1.4, 5.0);

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A window with the timeline `master` from (1, 5) to (6, 5), and the marks its drop places. → the window and the timeline's `ID`.
fn timeline(master: &str) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let answer = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": 4.0, "y": 5.0})).unwrap();
    let line = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    for (end, x) in [("begin", 1.0), ("end", 6.0)] {
        run_command(&mut w, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 5.0}, "page": page}));
    }
    w.state_mut().select(&[]);
    (w, line)
}

/// A click in the middle of the bar of `master` takes the timeline.
fn a_click_in_the_middle_takes(master: &str) {
    let (mut w, line) = timeline(master);
    click_at(&mut w, MIDDLE.0, MIDDLE.1);
    assert_eq!(w.state().selection(), [line], "{master}: a click at {MIDDLE:?} takes the timeline");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_click_in_the_middle_of_a_block_timeline_takes_it() {
    a_click_in_the_middle_takes("timeline.block-timeline");
}

#[test]
fn a_click_in_the_middle_of_a_cylindrical_timeline_takes_it() {
    a_click_in_the_middle_takes("timeline.cylindrical-timeline");
}

#[test]
fn a_click_in_the_middle_of_a_rule_or_a_divided_timeline_takes_it() {
    a_click_in_the_middle_takes("timeline.rule-timeline");
    // Off the line that runs along its middle, so that only the bar is under the pointer.
    let (w, line) = timeline("timeline.divided-timeline");
    let scene = Scene::build(w.state().session().document().unwrap(), page_id(&w), 0).unwrap();
    assert_eq!(scene.hit((MIDDLE.0, 5.09), 0.01).map(|item| item.id), Some(line));
}

#[test]
fn a_line_timeline_is_taken_by_its_line_and_not_beside_it() {
    let (w, line) = timeline("timeline.line-timeline");
    let scene = Scene::build(w.state().session().document().unwrap(), page_id(&w), 0).unwrap();
    assert_eq!(scene.hit(MIDDLE, 0.01).map(|item| item.id), Some(line));
    assert_eq!(scene.hit((MIDDLE.0, 5.12), 0.01).map(|item| item.id), None, "beside the line");
}

/// What lies behind the bar is hidden by it and takes no click there.
#[test]
fn a_rectangle_behind_a_timelines_bar_does_not_take_a_click_on_the_bar() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let behind = w.state_mut().execute("shape.draw", &json!({"tool": "rectangle", "points": [[1.0, 4.0], [3.0, 6.0]], "page": page})).unwrap();
    let behind = u32::try_from(behind["id"].as_u64().unwrap()).unwrap();
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "timeline.block-timeline", "page": page, "x": 5.0, "y": 5.0})).unwrap();
    let line = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    assert!(shape_ids(&w).contains(&behind));
    let scene = Scene::build(w.state().session().document().unwrap(), page, 0).unwrap();
    let corners = shape_corners(w.state().session().document().unwrap(), page, line).unwrap();
    // Above the middle of the bar, where no tick of a mark reaches.
    let on_the_bar = (corners[0].0.max(1.2), (corners[0].1 + corners[2].1) / 2.0 + 0.09);
    assert_eq!(scene.hit(on_the_bar, 0.01).map(|item| item.id), Some(line), "at {on_the_bar:?}");
}
