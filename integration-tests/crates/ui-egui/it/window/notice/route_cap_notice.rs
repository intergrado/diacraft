//! A page too large to be read whole for routing is said in the status bar: the engine says it once in the answer, and the window shows it.

use diacraft_engine::Session;
use diacraft_engine::test_support::RouteCap;
use serde_json::{Value, json};

use crate::support::{Rest, Window};

/// The window of a page with three boxes, two of them joined by a connector, whose scene reads at most two shapes: the window and the joined boxes.
fn cut_window() -> (Window, u32, u32) {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let id = |v: Value| u32::try_from(v["id"].as_u64().unwrap()).unwrap();
    let mut at = |x: f64, y: f64| id(session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap());
    let (p, q, _) = (at(1.0, 4.0), at(9.0, 4.0), at(5.0, 8.0));
    session.execute("connector.add", &json!({"from": {"id": p}, "to": {"id": q}})).unwrap();
    session.lower_route_cap(RouteCap::Shapes, 2);
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window(app, [1400.0, 900.0]);
    w.rest();
    (w, p, q)
}

#[test]
fn a_move_that_meets_a_cap_says_so_in_the_status_bar_once() {
    let (mut w, p, _) = cut_window();
    w.state_mut().execute("shape.move", &json!({"ids": [p], "dx": 0.0, "dy": 0.5})).unwrap();
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("the page was read in part for routing"), "{notice}");
    // Something done takes the notice away, and it is not said again.
    w.state_mut().execute("shape.move", &json!({"ids": [p], "dx": 0.0, "dy": -0.25})).unwrap();
    assert!(!w.state().notice().unwrap_or_default().contains("read in part"), "{:?}", w.state().notice());
}

/// A window command that wraps an engine one takes the notice away when it succeeds, and the engine says the words only once: they outlast it.
#[test]
fn a_window_command_that_wraps_the_move_keeps_the_words() {
    let (mut w, p, q) = cut_window();
    w.state_mut().select(&[p, q]);
    w.rest();
    let before = w.state().session().revision();
    w.state_mut().execute("window.autoSpace", &json!({})).unwrap();
    assert_ne!(w.state().session().revision(), before, "the boxes were spaced");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.starts_with("the page was read in part for routing"), "{notice}");
}
