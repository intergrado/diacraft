//! Linked clicks, selection handles and the pointer with Area Select and Lasso Select.

use diacraft_engine::draw::shape_frame;
use egui::{CursorIcon, Modifiers, Pos2, Vec2, vec2};
use serde_json::{Value, json};

use crate::edit::select_look::selection_look::{handles, three};
use crate::edit::text::editing::{at, click_with, drag_with, edit_window, edit_window_on, frame_of, hold};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, move_to, run_command};

const TOOLS: [&str; 2] = ["tool.area_select", "tool.lasso_select"];

fn tool_name(command: &str) -> &str {
    command.strip_prefix("tool.").unwrap_or_default()
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A drawing with a linked rectangle and another rectangle on the first of two pages.
fn linked_window() -> (Window, u32, u32, u32) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let first = session.document().unwrap().pages.get(0).unwrap().id;
    let second = id_of(&session.execute("page.add", &json!({})).unwrap());
    let linked = id_of(&session.execute("shape.drop", &json!({"master": "rectangle", "page": first, "x": 3.0, "y": 5.0})).unwrap());
    let other = id_of(&session.execute("shape.drop", &json!({"master": "rectangle", "page": first, "x": 6.5, "y": 5.0})).unwrap());
    let second_name = session.document().unwrap().page(second).unwrap().name.to_string();
    session.execute("hyperlink.add", &json!({"ids": [linked], "page": first, "links": [{"sub_address": second_name}]})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "page.select", json!({"id": first}));
    w.rest();
    w.state_mut().select(&[]);
    w.rest();
    (w, first, linked, other)
}

/// A Shift-click on a linked rectangle adds it or takes it away and follows no link.
#[test]
fn shift_click_on_a_linked_shape_adds_or_takes_away_without_following_the_link_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, first, linked, _) = linked_window();
        run_command(&mut w, command, json!({}));
        click_with(&mut w, (3.0, 5.0), Modifiers::SHIFT);
        assert_eq!(w.state_mut().current_page(), Some(first), "{command}: the link was not followed");
        assert_eq!(w.state().selection(), &[linked], "{command}: Shift adds the linked shape");
        assert_eq!(w.state().window_state()["tool"], tool_name(command));

        let (mut w, first, linked, other) = linked_window();
        run_command(&mut w, command, json!({}));
        w.state_mut().select(&[other]);
        w.rest();
        click_with(&mut w, (3.0, 5.0), Modifiers::SHIFT);
        assert_eq!(w.state_mut().current_page(), Some(first), "{command}: the link was not followed");
        assert_eq!(w.state().selection(), &[other, linked], "{command}: Shift adds the linked shape to another selected one");

        let (mut w, first, linked, other) = linked_window();
        run_command(&mut w, command, json!({}));
        w.state_mut().select(&[other, linked]);
        w.rest();
        click_with(&mut w, (3.0, 5.0), Modifiers::SHIFT);
        assert_eq!(w.state_mut().current_page(), Some(first), "{command}: the link was not followed");
        assert_eq!(w.state().selection(), &[other], "{command}: Shift takes the linked shape away");
    }
}

/// A Ctrl-click on a linked rectangle with nothing selected follows the link, as the Pointer Tool's does.
#[test]
fn ctrl_click_on_a_linked_shape_with_nothing_selected_follows_the_link_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, first, _, _) = linked_window();
        run_command(&mut w, command, json!({}));
        click_with(&mut w, (3.0, 5.0), ctrl());
        assert_ne!(w.state_mut().current_page(), Some(first), "{command}: Ctrl-click follows the link");
        assert!(w.state().selection().is_empty(), "{command}: and selects nothing");
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}

fn angle_of(w: &Window, id: u32) -> f64 {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    shape_frame(doc, page, id).unwrap().angle.to_degrees()
}

fn press_drag(w: &mut Window, from: Pos2, by: Vec2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + by * (step as f32 / 5.0));
    }
}

fn rotation_handle(w: &Window, id: u32) -> Pos2 {
    let (x, y, width, height) = frame_of(w, id);
    at(w, x + width / 2.0, y + height) - vec2(0.0, diacraft_ui_egui::theme::select::ROTATE_CENTRE)
}

/// A press on the rotation handle turns the selected shape with either tool.
#[test]
fn the_rotation_handle_takes_the_press_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, ids) = three();
        w.state_mut().select(&ids[..1]);
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        let spot = rotation_handle(&w, ids[0]);
        let before = angle_of(&w, ids[0]);
        let revision = w.state().session().revision();
        press_drag(&mut w, spot, vec2(100.0, 80.0));
        button(&mut w, spot + vec2(100.0, 80.0), false);
        w.rest();
        assert_eq!(w.state().selection(), &ids[..1], "{command}: the selection stays");
        assert_eq!(w.state().session().revision(), revision + 1, "{command}: one turn command");
        assert!((angle_of(&w, ids[0]) - before).abs() > 1.0, "{command}: the shape turned: {}", angle_of(&w, ids[0]));
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}

/// A press on a corner of the box round two shapes stretches them with either tool.
#[test]
fn a_corner_of_the_box_round_two_shapes_takes_the_press_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, ids) = three();
        w.state_mut().select(&ids[..2]);
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        let before: Vec<_> = ids[..2].iter().map(|id| frame_of(&w, *id)).collect();
        let corner = handles(&w).into_iter().map(|(c, _)| c).max_by(|a, b| (a.x - a.y).total_cmp(&(b.x - b.y))).unwrap();
        let revision = w.state().session().revision();
        press_drag(&mut w, corner, vec2(170.0, -60.0));
        button(&mut w, corner + vec2(170.0, -60.0), false);
        w.rest();
        assert_eq!(w.state().selection(), &ids[..2], "{command}: the selection stays");
        assert_eq!(w.state().session().revision(), revision + 1, "{command}: one resize command");
        let after: Vec<_> = ids[..2].iter().map(|id| frame_of(&w, *id)).collect();
        assert!(
            before.iter().zip(&after).any(|(old, new)| (new.2 - old.2).abs() > 1e-3 || (new.3 - old.3).abs() > 1e-3),
            "{command}: the shapes stretched: {before:?} -> {after:?}"
        );
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}

/// A press on the free end of a selected connector moves it with either tool.
#[test]
fn an_end_of_a_selected_connector_takes_the_press_with_either_selection_tool() {
    for command in TOOLS {
        let mut w = edit_window([1280.0, 900.0]);
        let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
        let answer =
            w.state_mut().execute("connector.add", &json!({"from": {"x": 3.0, "y": 3.0}, "to": {"x": 6.0, "y": 5.0}, "page": page})).unwrap();
        let id = id_of(&answer);
        w.rest();
        w.state_mut().select(&[id]);
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        let revision = w.state().session().revision();
        let from = at(&w, 3.0, 3.0) + vec2(-6.0, 0.0);
        press_drag(&mut w, from, vec2(-30.0, 30.0));
        button(&mut w, from + vec2(-30.0, 30.0), false);
        w.rest();
        assert_eq!(w.state().selection(), &[id], "{command}: the connector stays selected");
        assert_eq!(w.state().session().revision(), revision + 1, "{command}: one reconnect command");
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}

/// A press on bare page beside the selection still draws a net and clears the selection.
#[test]
fn a_press_on_bare_page_beside_the_selection_still_draws_a_net_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, ids) = three();
        w.state_mut().select(&ids[..1]);
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        drag_with(&mut w, (1.0, 3.0), (1.6, 3.6), Modifiers::NONE);
        assert!(w.state().selection().is_empty(), "{command}: the net cleared the selection");
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}

fn cursor_at(w: &mut Window, p: Pos2) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, p);
    }
    w.output().platform_output.cursor_icon
}

/// Presses at `from`, drags by `by` with `modifiers` held, leaves the button down, and reads the pointer.
fn drag_pointer(w: &mut Window, from: Pos2, by: Vec2, modifiers: Modifiers) -> CursorIcon {
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + by * (step as f32 / 5.0));
    }
    let icon = w.output().platform_output.cursor_icon;
    button(w, from + by, false);
    hold(w, Modifiers::NONE);
    w.rest();
    icon
}

/// Over bare page and a shape not selected the pointer is the crosshair; over a selected shape it is the Pointer Tool's move pointer, and during a move and a Ctrl drag it is the move and copy pointers.
#[test]
fn the_pointer_over_the_selection_and_its_drags_is_the_pointer_tool_s_with_either_selection_tool() {
    for command in TOOLS {
        let (mut w, ids) = three();
        w.state_mut().select(&ids[..1]);
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        let bare = at(&w, 8.5, 1.5);
        assert_eq!(cursor_at(&mut w, bare), CursorIcon::Crosshair, "{command}: bare page");
        let unselected = at(&w, 7.0, 6.0);
        assert_eq!(cursor_at(&mut w, unselected), CursorIcon::Crosshair, "{command}: a shape not selected");
        let selected = at(&w, 3.0, 6.0);
        assert_eq!(cursor_at(&mut w, selected), CursorIcon::Move, "{command}: the selected shape");
        let move_icon = drag_pointer(&mut w, selected, vec2(40.0, -30.0), Modifiers::NONE);
        assert_eq!(move_icon, CursorIcon::Move, "{command}: during a move");
        let (x, y, width, height) = frame_of(&w, ids[0]);
        let centre = at(&w, x + width / 2.0, y + height / 2.0);
        let copy_icon = drag_pointer(&mut w, centre, vec2(40.0, 0.0), ctrl());
        assert_eq!(copy_icon, CursorIcon::Copy, "{command}: during a Ctrl drag");
        assert_eq!(w.state().window_state()["tool"], tool_name(command));
    }
}
