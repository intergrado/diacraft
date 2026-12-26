//! The Cross-Functional Flowchart tab's Page on a flowchart that runs from right to left.

use serde_json::{Value as Json, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, press, run_command};

const TAB: &str = "Cross-Functional Flowchart";

fn page_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.iter().map(|page| page.id).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The first structure of `page`, as `swimlane.info` tells it.
fn structure(w: &mut Window, page: u32) -> Json {
    w.state_mut().execute("swimlane.info", &json!({"page": page})).unwrap()["structures"][0].clone()
}

#[test]
fn the_tabs_page_of_a_flowchart_that_runs_from_right_to_left_makes_one_that_does_too() {
    for orientation in ["horizontal", "vertical"] {
        let mut w = edit_window([1400.0, 900.0]);
        let asked = json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 1, "orientation": orientation});
        let made = w.state_mut().execute("swimlane.create", &asked).unwrap();
        w.state_mut().execute("swimlane.direction", &json!({"direction": "right_to_left"})).unwrap();
        run_command(&mut w, "edit.select", json!({"ids": [made["lanes"][0]]}));
        run_command(&mut w, "window.tab", json!({"tab": TAB}));
        w.rest();
        let steps = undo_steps(&w);
        press(&mut w, &format!("ribbon.{TAB}.InsertPage"));
        w.rest();
        let pages = page_ids(&w);
        assert_eq!(pages.len(), 2, "{orientation}: Page added a page");
        let copy = structure(&mut w, pages[1]);
        assert_eq!(copy["direction"], "right_to_left", "{orientation}: {copy}");
        if orientation == "horizontal" {
            assert_eq!(copy["lanes"][0]["heading"], "right", "the lane titles are at the right: {copy}");
        } else {
            let left = |lane: usize| copy["lanes"][lane]["rect"][0].as_f64().unwrap();
            assert!(left(0) > left(1), "standing lanes run from the right: {copy}");
        }
        assert_eq!(undo_steps(&w), steps + 1, "{orientation}: one step");
        assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("New Page"));
        run_command(&mut w, "edit.undo", json!({}));
        w.rest();
        assert_eq!(page_ids(&w).len(), 1, "{orientation}: one Undo takes the page away");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
