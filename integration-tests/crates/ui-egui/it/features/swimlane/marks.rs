//! In the window: what the Orientation and Direction menus of the Cross-Functional Flowchart tab mark, and what the window state says, when a page has two flowcharts: the value that
//! every flowchart of the selection has, and nothing when they differ.

use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value as Json, json};

use super::swimlane::{TAB, ids, select};
use crate::edit::text::editing::{edit_window, edit_window_on, key};
use crate::support::large_page::plain_page;
use crate::support::{Rest, Window, press, run_command};

const ORIENTATION: Menu = ("SwimlaneOrientation", ["Horizontal", "Vertical"]);
const DIRECTION: Menu = ("SwimlaneDirection", ["Left to Right", "Right to Left"]);
const NONE_MARKED: [&str; 0] = [];

/// A flowchart of two lanes on the page: its frame and its lanes.
struct Flowchart {
    frame: u32,
    lanes: Vec<u32>,
}

/// A menu of the tab's Arrange group: its button, and the words of its two rows.
type Menu = (&'static str, [&'static str; 2]);

/// A window whose page has two flowcharts side by side → the window, the left one and the right one. A new flowchart goes to the back of the page, so the right
/// one, made last, is the page's first.
fn two_flowcharts(left: &str, right: &str) -> (Window, Flowchart, Flowchart) {
    let mut w = edit_window([1400.0, 900.0]);
    let a = flowchart(&mut w, 0.75, left);
    let b = flowchart(&mut w, 5.0, right);
    let found = w.state_mut().execute("swimlane.info", &json!({})).unwrap();
    let frames = [&found["structures"][0]["frame"], &found["structures"][1]["frame"]];
    assert_eq!(frames, [&json!(b.frame), &json!(a.frame)], "the fixture: the page's order");
    (w, a, b)
}

fn flowchart(w: &mut Window, x: f64, orientation: &str) -> Flowchart {
    let params = json!({"x": x, "y": 9.0, "length": 3.0, "thickness": 1.5, "lanes": 2, "orientation": orientation});
    let made = w.state_mut().execute("swimlane.create", &params).unwrap();
    Flowchart { frame: made["frame"].as_u64().unwrap() as u32, lanes: ids(&made["lanes"]) }
}

/// Selects `chosen`, opens the menu and reads which of its rows are marked, and closes the menu again.
fn marked(w: &mut Window, chosen: &[u32], (button, rows): Menu) -> Vec<&'static str> {
    select(w, chosen);
    w.rest();
    run_command(w, "window.tab", json!({"tab": TAB}));
    press(w, &format!("ribbon.{TAB}.{button}"));
    w.rest();
    let found = rows.into_iter().filter(|row| w.get_by_label(row).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)).collect();
    key(w, egui::Key::Escape, egui::Modifiers::NONE);
    w.rest();
    found
}

/// What the window state says under `of` (`orientation` or `direction`) with `chosen` selected.
fn told(w: &mut Window, chosen: &[u32], of: &str) -> Json {
    select(w, chosen);
    w.rest();
    w.state().window_state()["swimlane"][of].clone()
}

/// What the menu's row sends, with `chosen` selected.
fn choose(w: &mut Window, chosen: &[u32], op: &str, value: &str) {
    select(w, chosen);
    w.rest();
    run_command(w, "window.swimlaneDo", json!({"op": op, "value": value}));
}

#[test]
fn two_flowcharts_of_different_orientation_mark_neither() {
    let (mut w, a, b) = two_flowcharts("horizontal", "vertical");
    for chosen in [[a.frame, b.frame], [b.frame, a.frame], [a.lanes[1], b.lanes[0]]] {
        assert_eq!(marked(&mut w, &chosen, ORIENTATION), NONE_MARKED, "{chosen:?}");
        assert_eq!(told(&mut w, &chosen, "orientation"), Json::Null, "{chosen:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_flowcharts_of_one_orientation_are_marked_until_one_of_them_is_turned() {
    let (mut w, a, b) = two_flowcharts("horizontal", "horizontal");
    let both = [a.frame, b.frame];
    assert_eq!(marked(&mut w, &both, ORIENTATION), ["Horizontal"]);
    assert_eq!(told(&mut w, &both, "orientation"), "horizontal");
    // The one turned is not the page's first, which stays horizontal.
    choose(&mut w, &[a.frame], "orientation", "vertical");
    assert_eq!(marked(&mut w, &both, ORIENTATION), NONE_MARKED);
    assert_eq!(told(&mut w, &both, "orientation"), Json::Null);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(marked(&mut w, &both, ORIENTATION), ["Horizontal"], "one undo, and they agree again");
    assert_eq!(told(&mut w, &both, "orientation"), "horizontal");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn one_flowchart_selected_of_two_has_its_own_orientation_marked_and_with_none_selected_the_pages_first() {
    let (mut w, a, b) = two_flowcharts("horizontal", "vertical");
    for (chosen, row, word) in
        [(vec![a.frame], "Horizontal", "horizontal"), (vec![b.frame], "Vertical", "vertical"), (vec![], "Vertical", "vertical")]
    {
        assert_eq!(marked(&mut w, &chosen, ORIENTATION), [row], "{chosen:?}");
        assert_eq!(told(&mut w, &chosen, "orientation"), word, "{chosen:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_lane_and_a_shape_of_one_flowchart_mark_that_flowcharts_orientation() {
    let (mut w, a, _b) = two_flowcharts("horizontal", "vertical");
    let lane = a.lanes[0];
    let found = w.state_mut().execute("swimlane.info", &json!({})).unwrap();
    let at = &found["structures"][1]["lanes"][0];
    assert_eq!(at["id"], lane, "the fixture: the left flowchart's first lane: {found}");
    let middle = |from: usize| (at["rect"][from].as_f64().unwrap() + at["rect"][from + 2].as_f64().unwrap()) / 2.0;
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": middle(0), "y": middle(1)})).unwrap();
    let shape = dropped["id"].as_u64().unwrap() as u32;
    let held = w.state_mut().execute("container.info", &json!({"ids": [lane]})).unwrap()["containers"][0]["members"].clone();
    assert_eq!(held, json!([shape]), "the fixture: the lane holds the shape");
    assert_eq!(marked(&mut w, &[lane, shape], ORIENTATION), ["Horizontal"]);
    assert_eq!(told(&mut w, &[lane, shape], "orientation"), "horizontal");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Catches a press that goes to the page's first flowchart where the selection is of more shapes than the tab reads each time it changes.
#[test]
fn with_more_than_a_thousand_shapes_selected_a_press_works_on_the_flowchart_selected() {
    let (session, many) = plain_page(1_001);
    let mut w = edit_window_on(session, [1400.0, 900.0]);
    let a = flowchart(&mut w, 0.75, "horizontal");
    let b = flowchart(&mut w, 5.0, "horizontal");
    let chosen: Vec<u32> = std::iter::once(a.lanes[0]).chain(many).collect();
    choose(&mut w, &chosen, "orientation", "vertical");
    assert_eq!(told(&mut w, &[a.frame], "orientation"), "vertical", "the one selected");
    assert_eq!(told(&mut w, &[b.frame], "orientation"), "horizontal", "the page's first, which is not");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_flowcharts_that_run_different_ways_mark_neither_direction() {
    let (mut w, a, b) = two_flowcharts("horizontal", "horizontal");
    let both = [a.frame, b.frame];
    assert_eq!(marked(&mut w, &both, DIRECTION), ["Left to Right"]);
    choose(&mut w, &[b.frame], "direction", "right_to_left");
    assert_eq!(marked(&mut w, &both, DIRECTION), NONE_MARKED);
    assert_eq!(told(&mut w, &both, "direction"), Json::Null);
    assert_eq!(marked(&mut w, &[b.frame], DIRECTION), ["Right to Left"]);
    assert_eq!(told(&mut w, &[b.frame], "direction"), "right_to_left");
    assert_eq!(w.state().ui_panics(), 0);
}
