//! The work a frame does while the right-click menu and its strip are open over a large selection, **counted** and never timed: the order buttons ask whether a shape stands beside the
//! selected ones, and the answer costs a walk of the selection and not one walk of the page for each shape selected.

use std::time::Instant;

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use super::mini_toolbar::{live, right_click_at, strip};
use crate::files::fixture::{boxed, page_with, write};
use crate::support::large_page::LargePage;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// A window on a page of one box an inch wide at (3, 5) and `n - 1` small ones along the bottom of the page.
fn window_of(dir: &TempDir, n: u32) -> Window {
    let mut shapes = boxed(1, 3.0, 5.0, 1.0, 1.0);
    for i in 1..n {
        let (across, up) = (f64::from(i % 100), f64::from(i / 100));
        shapes.push_str(&boxed(i + 1, 0.1 * across + 0.1, 0.1 * up + 0.1, 0.05, 0.05));
    }
    let path = write(dir.path(), &format!("boxes-{n}.vsdx"), &page_with(&shapes));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    w
}

/// The shapes read out of the page's lists in one still frame with every one of `n` shapes selected and the strip open.
fn read_in_a_frame(n: u32) -> u64 {
    let dir = TempDir::new("mini-order-cost");
    let mut w = window_of(&dir, n);
    run_command(&mut w, "edit.selectAll", json!({}));
    right_click_at(&mut w, 3.5, 5.5);
    assert_eq!(w.state().selection().len(), n as usize, "every box is selected, and a right click on one of them keeps the selection");
    assert!(strip(&w).is_some(), "the strip is open over the menu");
    assert!(!live(&w, "MiniBringToFront.main"), "no shape is left to move past");
    diacraft_doc::work::reset();
    w.step();
    diacraft_doc::work::list_reads()
}

/// With every shape of the page selected the order buttons are greyed, and knowing it costs twice as much for twice the shapes, not four times.
#[test]
fn a_frame_with_the_strip_open_over_every_shape_does_not_walk_the_page_for_each_of_them() {
    let (small, large) = (read_in_a_frame(100), read_in_a_frame(200));
    assert!(large <= 3 * small, "a still frame reads {small} shapes with 100 selected and {large} with 200");
}

/// The table question on a still frame with 200 shapes selected costs one walk of the page and not one for each shape.
#[test]
fn a_frame_with_200_shapes_selected_asks_the_table_question_in_one_walk_of_the_page() {
    let reads = read_in_a_frame(200);
    // Measured: 2,698 shapes with the strip open over 200 selected and the table answer kept, as the frame read before tables were asked for; one walk
    // of the page adds 200. Allow twice of it.
    assert!(reads <= 2 * (2_698 + 200), "a still frame reads {reads} shapes with 200 selected");
}

/// The answer to whether a shape stands beside the selected one is kept: asked again after a frame, at most the one selected is read out of the page's lists, though the walk for it
/// reads every one of them with the last one selected. (A whole frame cannot be counted: other controls look the selected shape up by its `ID`, which reads more the further on it stands.)
#[test]
fn the_order_verdict_asked_again_after_a_frame_does_not_walk_the_page() {
    let dir = TempDir::new("order-kept-cost");
    let mut w = window_of(&dir, 400);
    run_command(&mut w, "edit.select", json!({"ids": [400]}));
    assert_eq!(w.state().selection(), [400]);
    w.step();
    diacraft_doc::work::reset();
    assert_eq!(w.state().command_enabled("arrange.order"), Ok(()));
    assert!(diacraft_doc::work::list_reads() <= 1, "the walk was made for the frame and kept");
}

/// Prints the time the order verdict takes, the shapes a still frame reads and a still frame's time, on a page of 20,000 rectangles with the last one selected.
#[test]
#[ignore = "prints times for a person to read"]
fn the_cost_of_the_order_verdict_on_twenty_thousand_shapes() {
    let page = LargePage::of_rectangles(20_000);
    let last = *page.shapes.last().expect("shapes");
    let mut w = fast_window(DiacraftApp::new(page.session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "edit.select", json!({"ids": [last]}));
    assert_eq!(w.state().selection(), [last]);
    w.rest();
    const ASKS: u32 = 200;
    let asked = Instant::now();
    for _ in 0..ASKS {
        assert_eq!(w.state().command_enabled("arrange.order"), Ok(()));
    }
    let each = asked.elapsed() / ASKS;
    diacraft_doc::work::reset();
    w.step();
    let reads = diacraft_doc::work::list_reads();
    let framed = Instant::now();
    for _ in 0..20 {
        w.step();
    }
    println!(
        "20,000 shapes, the last selected: arrange.order verdict {each:?} each; a still frame reads {reads} shapes and takes {:?}",
        framed.elapsed() / 20
    );
}
