//! The tab's Orientation, Direction and Style, with several flowcharts selected.

use serde_json::{Value as Json, json};

use super::swimlane::{ids, select, settled, undo_steps};
use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, run_command};

/// Orientation, Direction and Style of the tab change every flowchart the selection touches, each in one undo step.
#[test]
fn the_tab_changes_every_flowchart_the_selection_touches_in_one_undo_step() {
    let mut w = edit_window([1400.0, 900.0]);
    let first = w.state_mut().execute("swimlane.create", &json!({"x": 0.5, "y": 8.0, "length": 4.0, "thickness": 1.0, "lanes": 2})).unwrap();
    let second = w.state_mut().execute("swimlane.create", &json!({"x": 5.5, "y": 8.0, "length": 4.0, "thickness": 1.0, "lanes": 2})).unwrap();
    let (a, b) = (ids(&first["lanes"]), ids(&second["lanes"]));
    settled(&mut w);
    let structure = |w: &mut Window, lane: u32| -> Json {
        w.state_mut().execute("swimlane.info", &json!({})).unwrap()["structures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|s| s["lanes"].as_array().is_some_and(|ls| ls.iter().any(|l| l["id"].as_u64() == Some(u64::from(lane)))))
            .cloned()
            .unwrap_or(Json::Null)
    };
    for (op, value, key, want, old) in [
        ("orientation", "vertical", "orientation", "vertical", "horizontal"),
        ("direction", "right_to_left", "direction", "right_to_left", "left_to_right"),
        ("style", "fill-2", "style", "fill-2", "no-fill-1"),
    ] {
        select(&mut w, &[a[0], b[0]]);
        w.rest();
        let steps = undo_steps(&w);
        run_command(&mut w, "window.swimlaneDo", json!({"op": op, "value": value}));
        w.rest();
        assert_eq!(structure(&mut w, a[0])[key], json!(want), "the first flowchart's {key} after {op}");
        assert_eq!(structure(&mut w, b[0])[key], json!(want), "the second flowchart's {key} after {op}");
        assert_eq!(undo_steps(&w), steps + 1, "{op}: one undo step");
        run_command(&mut w, "edit.undo", json!({}));
        w.rest();
        assert_eq!(structure(&mut w, a[0])[key], json!(old), "{op}: the first flowchart is put back");
        assert_eq!(structure(&mut w, b[0])[key], json!(old), "{op}: the second flowchart is put back");
    }
    assert_eq!(w.state().ui_panics(), 0);
}
