//! A drag from an AutoConnect arrow glues its end by the boxes under Glue to, as the Connector tool glues an end.

use diacraft_engine::draw::connection_points;
use egui::{Modifiers, Pos2};
use serde_json::json;

use super::autoconnect::{arrow, end_glue, glide, glued, page_id, rectangle_at, rest_at, show_arrows};
use crate::edit::text::editing::{at, edit_window, edit_window_on, hold, shape_ids};
use crate::support::{Rest, TempDir, Window, button, run_command};

/// A source rectangle at (3, 4), with arrows, and a drawn rectangle from (6, 3) to (8, 4), with no connection point.
fn put_arrow_and_drawn_box(w: &mut Window) -> (u32, u32) {
    let page = page_id(w);
    run_command(w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[6.0, 3.0], [8.0, 4.0]]}));
    let target = *shape_ids(w).last().unwrap();
    let source = rectangle_at(w, 3.0, 4.0);
    w.rest();
    (source, target)
}

fn arrow_and_drawn_box() -> (Window, u32, u32) {
    let mut w = edit_window([1100.0, 800.0]);
    let (source, target) = put_arrow_and_drawn_box(&mut w);
    (w, source, target)
}

fn pinned_arrow_and_drawn_box() -> (Window, u32, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.pin_clock(Some(1_700_000_000));
    let mut w = edit_window_on(session, [1100.0, 800.0]);
    let (source, target) = put_arrow_and_drawn_box(&mut w);
    (w, source, target)
}

/// Drags the `side` arrow of the dropped rectangle at `source` to the page point `to`, with `modifiers` held.
fn drag_arrow_from(w: &mut Window, source: (f64, f64), side: &str, to: (f64, f64), modifiers: Modifiers) -> Pos2 {
    let on = at(w, source.0, source.1);
    show_arrows(w, on);
    let from = arrow(w, side);
    let onto = at(w, to.0, to.1);
    rest_at(w, from);
    hold(w, modifiers);
    button(w, from, true);
    glide(w, from, onto);
    w.step();
    onto
}

fn release_arrow(w: &mut Window, onto: Pos2) {
    button(w, onto, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

fn drawn_points(w: &Window, id: u32) -> usize {
    connection_points(w.state().session().document().unwrap(), 1, id).len()
}

#[test]
fn a_drag_from_an_arrow_onto_an_edge_with_shape_geometry_ticked_glues_there_and_marks_it() {
    let (mut w, source, target) = arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": true}));
    let edge = (6.0, 3.0 + 1.0 / 3.0);
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", edge, Modifiers::NONE);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!((preview.end_on, preview.end_glued), (Some(target), None), "the edge is the target: {preview:?}");
    let end = preview.end.expect("the end is on the edge");
    assert!((end.0 - 6.0).abs() < 0.02 && (end.1 - edge.1).abs() < 0.02, "the preview ends on the edge: {end:?}");
    assert_eq!(w.state().window_state()["snapTip"], json!("Glue to Geometry"));
    diacraft_ui_egui::work::reset();
    w.step();
    assert!(diacraft_ui_egui::work::work().points_marked >= 1, "the place is marked");
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target)));
    let (to, cell, part) = end_glue(&w, made).expect("the end is glued");
    assert_eq!((to, cell.as_deref(), part), (target, Some("Connections.X1"), Some(100)));
    assert_eq!(drawn_points(&w, target), 1);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_drag_from_an_arrow_onto_an_edge_with_shape_geometry_clear_joins_the_whole_shape_and_saves_as_before() {
    let (mut w, source, target) = pinned_arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": false}));
    let edge = (6.0, 3.0 + 1.0 / 3.0);
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", edge, Modifiers::NONE);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!((preview.end, preview.end_glued, preview.end_on), (None, Some((target, None)), None), "the whole shape is the target");
    assert_eq!(w.state().window_state()["snapTip"], json!(null));
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target)));
    assert_eq!(end_glue(&w, made).and_then(|(_, _, part)| part), Some(3));
    assert_eq!(drawn_points(&w, target), 0);
    let dir = TempDir::new("arrow-byte");
    let saved = dir.file("drag.vsdx");
    run_command(&mut w, "file.save_as", json!({"path": saved.to_str().unwrap()}));
    let (mut plain, source2, target2) = pinned_arrow_and_drawn_box();
    assert_eq!((source2, target2), (source, target));
    run_command(&mut plain, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": false}));
    run_command(&mut plain, "connector.autoconnect", json!({"from": source2, "direction": "right", "to": target2, "page": 1}));
    let plain_file = dir.file("plain.vsdx");
    run_command(&mut plain, "file.save_as", json!({"path": plain_file.to_str().unwrap()}));
    assert_eq!(std::fs::read(&saved).unwrap(), std::fs::read(&plain_file).unwrap(), "the same saved bytes as the command the drag sends");
}

#[test]
fn a_drag_from_an_arrow_onto_an_edge_with_glue_off_joins_the_whole_shape_without_an_edge() {
    let (mut w, source, target) = arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": false, "glue_geometry": true, "glue_vertices": true}));
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", (6.0, 3.0 + 1.0 / 3.0), Modifiers::NONE);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!((preview.end, preview.end_glued, preview.end_on), (None, Some((target, None)), None), "a whole shape, no edge");
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target)));
    assert_eq!(end_glue(&w, made).and_then(|(_, _, part)| part), Some(3));
    assert_eq!(drawn_points(&w, target), 0);
}

#[test]
fn a_drag_from_an_arrow_onto_a_connection_point_takes_it_with_geometry_ticked_and_with_glue_off() {
    for (glue, geometry) in [(true, true), (false, true)] {
        let mut w = edit_window([1100.0, 800.0]);
        let source = rectangle_at(&mut w, 3.0, 4.0);
        let target = rectangle_at(&mut w, 7.0, 7.0);
        run_command(&mut w, "snap.set", json!({"glue": glue, "glue_connection_points": true, "glue_geometry": geometry}));
        let before = drawn_points(&w, target);
        let onto = drag_arrow_from(&mut w, (3.0, 4.0), "up", (7.0, 7.5), Modifiers::NONE);
        let preview = w.state().drag_preview().expect("the drag is on");
        assert_eq!(preview.end_glued.map(|(id, _)| id), Some(target), "the point is the target: {preview:?}");
        assert!(preview.end_glued.and_then(|(_, point)| point).is_some(), "an existing point is named: {preview:?}");
        assert_eq!(w.state().window_state()["snapTip"], json!("Glue to Connection Point"));
        release_arrow(&mut w, onto);
        let made = *shape_ids(&w).last().unwrap();
        assert_eq!(glued(&w, made), (Some(source), Some(target)));
        let (_, cell, part) = end_glue(&w, made).expect("the end is glued");
        assert!(cell.as_deref().is_some_and(|c| c.starts_with("Connections.X")), "{cell:?}");
        assert!(part.is_some_and(|p| p >= 100), "{part:?}");
        assert_eq!(drawn_points(&w, target), before, "no new point is made");
    }
}

#[test]
fn a_drag_from_an_arrow_onto_a_corner_glues_there_with_shape_vertices_ticked() {
    let (mut w, source, target) = arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": false, "glue_vertices": true}));
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", (6.0, 4.0), Modifiers::NONE);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!((preview.end_on, preview.end_glued), (Some(target), None), "the corner is the target: {preview:?}");
    assert_eq!(w.state().window_state()["snapTip"], json!("Glue to Vertex"));
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target)));
    let (_, cell, part) = end_glue(&w, made).expect("the end is glued");
    assert_eq!((cell.as_deref(), part), (Some("Connections.X1"), Some(100)));
    assert_eq!(drawn_points(&w, target), 1);
}

#[test]
fn a_drag_from_an_arrow_onto_a_corner_with_shape_vertices_clear_takes_the_whole_shape() {
    let (mut w, source, target) = arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": true, "glue_vertices": false}));
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", (6.0, 4.0), Modifiers::NONE);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!((preview.end, preview.end_glued, preview.end_on), (None, Some((target, None)), None), "the whole shape is the target");
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target)));
    assert_eq!(end_glue(&w, made).and_then(|(_, _, part)| part), Some(3));
    assert_eq!(drawn_points(&w, target), 0);
}

#[test]
fn a_drag_from_an_arrow_with_alt_held_follows_the_connector_tools_rule() {
    let (mut w, _, target) = arrow_and_drawn_box();
    run_command(&mut w, "snap.set", json!({"glue": false, "glue_geometry": true}));
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", (6.0, 3.0 + 1.0 / 3.0), Modifiers::ALT);
    assert!(w.state().autoconnect_drag_target().is_none(), "with Glue off the Connector tool glues nothing");
    release_arrow(&mut w, onto);
    assert_eq!(shape_ids(&w).len(), 2, "no connector is made");
    let (mut w, source, target2) = arrow_and_drawn_box();
    assert_eq!(target2, target);
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": true}));
    let edge = (6.0, 3.0 + 1.0 / 3.0);
    let onto = drag_arrow_from(&mut w, (3.0, 4.0), "right", edge, Modifiers::ALT);
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!(preview.end_on, Some(target2), "the edge is glued as the Connector tool glues it: {preview:?}");
    release_arrow(&mut w, onto);
    let made = *shape_ids(&w).last().unwrap();
    assert_eq!(glued(&w, made), (Some(source), Some(target2)));
    assert_eq!(end_glue(&w, made).and_then(|(_, _, part)| part), Some(100));
}
