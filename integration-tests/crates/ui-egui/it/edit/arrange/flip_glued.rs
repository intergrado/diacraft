//! Home, Arrange, Flip Horizontal on a glued connector: the row is on, and it mirrors the connector and lets go of its glue.

use serde_json::json;

use crate::commands::reverse_ends::{ends, near, select, undo_steps, window_with_a_connector};
use crate::support::run_command;

#[test]
fn flip_is_on_for_a_glued_connector_and_lets_it_go() {
    let (mut w, _, _, c, _) = window_with_a_connector();
    select(&mut w, &[c]);
    assert_eq!(w.state().command_enabled("arrange.flip"), Ok(()), "the ribbon's rows are on");
    let (begin, end) = ends(&w, c);
    let steps = undo_steps(&w);
    run_command(&mut w, "arrange.flip", json!({"axis": "horizontal"}));
    let (now_begin, now_end) = ends(&w, c);
    assert!(near(now_begin, (end.0, begin.1)) && near(now_end, (begin.0, end.1)), "{now_begin:?} {now_end:?} from {begin:?} {end:?}");
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    assert!(page.connects.iter().all(|row| row.from_sheet != c), "the glue goes");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
}
