//! A shape of GlueType 8 and a callout show no AutoConnect arrows. The arrow of a neighbour, and a master let go on one, join the whole of it. The Connector tool takes only its points.

use diacraft_ui_egui::edit::autoconnect::ARROWS_DELAY;
use egui::Modifiers;
use serde_json::json;

use super::autoconnect::{arrow, end_glue, glide, glued, page_id, rectangle_at, rest_at, show_arrows};
use crate::edit::text::editing::{at, drag_with, edit_window, frame_of, shape_ids};
use crate::support::{Rest, Window, button, click, run_command};

const MILESTONE: &str = "timeline.pin-milestone";

fn drop_at(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    run_command(w, "shape.drop", json!({"page": page, "master": master, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

#[test]
fn a_pin_milestone_has_no_autoconnect_arrows_because_it_is_a_group() {
    let mut w = edit_window([1100.0, 800.0]);
    drop_at(&mut w, MILESTONE, 4.0, 4.0);
    let middle = at(&w, 4.0, 4.0);
    show_arrows(&mut w, middle);
    // The milestone is a group and has no arrows of its own.
    assert!(w.state().elements().iter().all(|e| !e.name.starts_with("autoconnect.arrow.")));
}

#[test]
fn a_callout_has_no_arrows_and_a_connector_drawn_to_it_joins_the_whole_of_it() {
    let mut w = edit_window([1100.0, 800.0]);
    let rectangle = rectangle_at(&mut w, 2.0, 4.0);
    let page = page_id(&w);
    run_command(&mut w, "callout.insert", json!({"page": page, "x": 6.0, "y": 4.0, "style": "speech_round_box"}));
    let callout = *shape_ids(&w).last().unwrap();
    let middle = at(&w, 6.0, 4.0);
    show_arrows(&mut w, middle);
    assert_eq!(w.state().window_state()["autoConnect"]["arrows"], json!(null));
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (2.0, 4.0), (6.0, 4.0), Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the rectangle, the callout and the connector: {ids:?}");
    assert_eq!(glued(&w, ids[2]), (Some(rectangle), Some(callout)));
}

#[test]
fn a_text_annotation_has_no_arrows_and_a_task_beside_it_has_them() {
    let mut w = edit_window([1100.0, 800.0]);
    drop_at(&mut w, "bpmn.text-annotation", 3.0, 4.0);
    let task = drop_at(&mut w, "bpmn.task", 6.0, 4.0);
    for (x, arrows) in [(3.0, json!(null)), (6.0, json!(task)), (3.0, json!(null))] {
        let over = at(&w, x, 4.0);
        show_arrows(&mut w, over);
        assert_eq!(w.state().window_state()["autoConnect"]["arrows"], arrows, "the pointer at {x}");
    }
}

#[test]
fn an_expanded_sub_process_has_no_arrows_and_the_arrow_of_a_neighbour_joins_the_whole_of_it() {
    let mut w = edit_window([1100.0, 800.0]);
    let neighbour = rectangle_at(&mut w, 2.0, 4.0);
    let process = drop_at(&mut w, "bpmn.expanded-sub-process", 7.0, 4.0);
    let doc = w.state().session().document().unwrap();
    assert!(diacraft_engine::draw::takes_points_only(doc, page_id(&w), process));
    let (x, y, width, height) = frame_of(&w, process);
    for (what, px, py) in [("the frame", x + width, y + height / 2.0), ("the empty inside", x + width / 2.0, y + height / 2.0)] {
        let over = at(&w, px, py);
        show_arrows(&mut w, over);
        assert_eq!(w.state().window_state()["autoConnect"]["arrows"], json!(null), "{what}");
    }
    let middle = at(&w, 2.0, 4.0);
    show_arrows(&mut w, middle);
    assert_eq!(w.state().window_state()["autoConnect"]["arrows"], json!(neighbour));
    let right = arrow(&w, "right");
    glide(&mut w, middle, right);
    click(&mut w, right);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the rectangle, the sub-process and the connector: {ids:?}");
    let connector = ids[2];
    assert_eq!(glued(&w, connector), (Some(neighbour), Some(process)));
    assert_eq!(end_glue(&w, connector).and_then(|(_, _, part)| part), Some(3));
}

#[test]
fn the_connector_tool_leaves_an_end_free_inside_a_milestone_away_from_its_points() {
    let mut w = edit_window([1100.0, 800.0]);
    let rectangle = rectangle_at(&mut w, 3.0, 4.0);
    drop_at(&mut w, MILESTONE, 7.0, 4.0);
    run_command(
        &mut w,
        "snap.set",
        json!({"glue": true, "glue_connection_points": true, "glue_geometry": false, "glue_vertices": false, "glue_handles": false}),
    );
    run_command(&mut w, "tool.connector", json!({}));
    drag_with(&mut w, (3.0, 4.0), (7.0, 4.0), Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the milestone, the rectangle and the connector: {ids:?}");
    assert_eq!(glued(&w, ids[2]), (Some(rectangle), None));
}

#[test]
fn a_bpmn_group_dragged_onto_an_arrow_is_placed_and_joined() {
    let mut w = edit_window([1100.0, 800.0]);
    let a = rectangle_at(&mut w, 4.0, 4.0);
    run_command(&mut w, "stencil.open", json!({ "id": "bpmn" }));
    run_command(&mut w, "window.stencil", json!({ "stencil": "bpmn" }));
    run_command(&mut w, "stencil.add_quick", json!({ "stencil": "bpmn", "master": "bpmn.group", "at": 0 }));
    w.rest();
    let tile = w.state().element("shapes.tile.Group").expect("the tile").clone();
    let start = tile.rect.center();
    let middle = at(&w, 4.0, 4.0);
    rest_at(&mut w, start);
    button(&mut w, start, true);
    glide(&mut w, start, middle);
    w.advance(ARROWS_DELAY);
    w.step();
    let target = arrow(&w, "right");
    glide(&mut w, middle, target);
    button(&mut w, target, false);
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 3, "the rectangle, the group and the connector: {ids:?}");
    let group = ids[1];
    let connector = ids[2];
    assert_eq!(glued(&w, connector), (Some(a), Some(group)));
    assert_eq!(end_glue(&w, connector).and_then(|(_, _, part)| part), Some(3));
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let placed = page.shapes.iter().find(|s| s.id == group).and_then(|s| s.master).and_then(|m| doc.masters.iter().find(|x| x.id == m));
    assert_eq!(placed.and_then(|m| m.name.as_deref()), Some("Group"));
}
