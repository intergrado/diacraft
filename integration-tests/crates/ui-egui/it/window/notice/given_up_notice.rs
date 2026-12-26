//! The connectors and groups an edit gave up are said in the status bar: the engine lists them in `groups_left`, and the window says how many and what
//! became of them. A test lowers what one edit may do (`edit_caps`), so that a drawing of a few shapes gives some up.

use diacraft_engine::Session;
use diacraft_engine::test_support::{RouteCap, edit_caps};
use diacraft_ui_egui::DiacraftApp;
use egui::Modifiers;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_with, edit_window_on};
use crate::support::{Rest, Window, call, controlled, fast_window};

const NOT_LAID: &str = "1 connector was not laid again: this page needs more work than one edit may do.";
const NOT_AROUND: &str = "1 connector was laid without going round other shapes: this page needs more work than one edit may do.";

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drop_box(session: &mut Session, x: f64, y: f64) -> u32 {
    id_of(&session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap())
}

fn join(session: &mut Session, from: u32, to: u32) {
    session.execute("connector.add", &json!({"from": {"id": from}, "to": {"id": to}})).unwrap();
}

fn new_session() -> Session {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
}

/// A box joined to `targets` others, and the box.
fn hub(session: &mut Session, targets: u32) -> u32 {
    let hub = drop_box(session, 2.0, 4.0);
    for n in 0..targets {
        let target = drop_box(session, 6.0 + f64::from(n % 10) * 0.25, 1.0 + f64::from(n / 10) * 0.25);
        join(session, hub, target);
    }
    hub
}

fn window_on(session: Session) -> Window {
    let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = fast_window(app, [1400.0, 900.0]);
    w.rest();
    w
}

fn move_up(w: &mut Window, id: u32) {
    w.state_mut().execute("shape.move", &json!({"ids": [id], "dx": 0.0, "dy": 0.5})).unwrap();
    w.rest();
}

fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// A window whose edits route no connector again, on a box joined to `targets` others.
fn given_up_window(targets: u32) -> (Window, u32) {
    let mut session = new_session();
    let hub = hub(&mut session, targets);
    let w = window_on(session);
    edit_caps::lower_tries(0);
    (w, hub)
}

#[test]
fn one_connector_left_as_it_was_is_said() {
    let (mut w, hub) = given_up_window(1);
    move_up(&mut w, hub);
    assert_eq!(notice(&w), NOT_LAID);
}

#[test]
fn several_connectors_left_are_counted() {
    let (mut w, hub) = given_up_window(12);
    move_up(&mut w, hub);
    assert_eq!(notice(&w), "12 connectors were not laid again: this page needs more work than one edit may do.");
}

#[test]
fn a_full_list_says_more_than_a_hundred() {
    let (mut w, hub) = given_up_window(101);
    move_up(&mut w, hub);
    assert_eq!(notice(&w), "More than 100 connectors were not laid again: this page needs more work than one edit may do.");
}

/// A connector laid straight through a shape is not one that kept its old route: the words differ.
#[test]
fn a_connector_laid_without_going_round_has_words_of_its_own() {
    let mut session = new_session();
    let (a, b, wall) = (drop_box(&mut session, 3.0, 4.0), drop_box(&mut session, 9.0, 4.0), drop_box(&mut session, 6.0, 4.0));
    session.execute("shape.set_behavior", &json!({"ids": [wall], "placement": "route_around"})).unwrap();
    join(&mut session, a, b);
    let mut w = window_on(session);
    edit_caps::lower_work(10);
    move_up(&mut w, a);
    assert_eq!(notice(&w), NOT_AROUND);
}

#[test]
fn a_group_left_as_it_was_is_said() {
    let mut session = new_session();
    let (a, b) = (drop_box(&mut session, 3.0, 4.0), drop_box(&mut session, 6.0, 4.0));
    session.execute("shape.group", &json!({"page": 1, "ids": [a, b]})).unwrap();
    let mut w = window_on(session);
    edit_caps::lower_members(1);
    move_up(&mut w, a);
    assert_eq!(notice(&w), "1 group was not fitted to its members: this page needs more work than one edit may do.");
}

/// The page's words, which the engine says once, come first, and the connectors' words follow on the same line.
#[test]
fn a_page_read_in_part_and_a_connector_given_up_share_one_line() {
    let mut session = new_session();
    let hub = hub(&mut session, 2);
    session.lower_route_cap(RouteCap::Shapes, 2);
    let mut w = window_on(session);
    edit_caps::lower_tries(1);
    move_up(&mut w, hub);
    let said = notice(&w);
    assert!(said.starts_with("the page was read in part for routing"), "{said}");
    assert!(said.ends_with(&format!("what they hold {NOT_LAID}")), "{said}");
}

/// Each command that gives some up says so, and one that gives none up says nothing of them.
#[test]
fn the_words_come_with_each_command_that_gives_up_and_not_with_one_that_gives_none_up() {
    let mut session = new_session();
    let hub = hub(&mut session, 1);
    let lone = drop_box(&mut session, 3.0, 7.0);
    let mut w = window_on(session);
    edit_caps::lower_tries(0);
    move_up(&mut w, hub);
    assert_eq!(notice(&w), NOT_LAID);
    move_up(&mut w, lone);
    assert!(!notice(&w).contains("laid"), "{}", notice(&w));
    move_up(&mut w, hub);
    assert_eq!(notice(&w), NOT_LAID);
}

#[test]
fn an_edit_that_gives_nothing_up_says_nothing() {
    let mut session = new_session();
    let hub = hub(&mut session, 1);
    let mut w = window_on(session);
    move_up(&mut w, hub);
    assert!(!notice(&w).contains("laid"), "{}", notice(&w));
}

#[test]
fn undo_and_redo_say_nothing() {
    let (mut w, hub) = given_up_window(1);
    move_up(&mut w, hub);
    for command in ["edit.undo", "edit.redo"] {
        w.state_mut().execute(command, &json!({})).unwrap();
        w.rest();
        assert!(!notice(&w).contains("laid"), "{command}: {}", notice(&w));
    }
}

/// A window command that wraps an engine one takes the notice away when it succeeds: the words outlast it.
#[test]
fn a_window_command_that_wraps_the_move_keeps_the_words() {
    let mut session = new_session();
    let (p, q) = (drop_box(&mut session, 1.0, 4.0), drop_box(&mut session, 9.0, 4.0));
    drop_box(&mut session, 5.0, 8.0);
    join(&mut session, p, q);
    let mut w = window_on(session);
    edit_caps::lower_tries(0);
    w.state_mut().select(&[p, q]);
    w.rest();
    let before = w.state().session().revision();
    w.state_mut().execute("window.autoSpace", &json!({})).unwrap();
    w.rest();
    assert_ne!(w.state().session().revision(), before, "the boxes were spaced");
    assert_eq!(notice(&w), NOT_LAID);
}

#[test]
fn a_drag_of_a_shape_says_it() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let (p, q) = (drop_box(&mut session, 3.0, 6.0), drop_box(&mut session, 7.0, 6.0));
    join(&mut session, p, q);
    let mut w = edit_window_on(session, [1400.0, 900.0]);
    edit_caps::lower_tries(0);
    let revision = w.state().session().revision();
    drag_with(&mut w, (3.0, 6.0), (3.0, 5.0), Modifiers::NONE);
    assert_ne!(w.state().session().revision(), revision, "the box was dragged");
    assert_eq!(notice(&w), NOT_LAID);
}

/// A program's command over the control channel is said like any other, and a batch that moves a box twice counts its connector once.
#[test]
fn a_command_of_a_program_says_it() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap_or_else(|e| panic!("`{command}` failed: {e}"))
    };
    run(&mut w, "file.new", json!({}));
    let p = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0})));
    let q = id_of(&run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0})));
    run(&mut w, "connector.add", json!({"from": {"id": p}, "to": {"id": q}}));
    edit_caps::lower_tries(0);
    run(&mut w, "shape.move", json!({"ids": [p], "dx": 0.0, "dy": 0.5}));
    assert_eq!(notice(&w), NOT_LAID);
    let step = json!({"command": "shape.move", "params": {"ids": [p], "dx": 0.0, "dy": 0.25}});
    run(&mut w, "command.batch", json!({"commands": [step.clone(), step]}));
    assert_eq!(notice(&w), NOT_LAID);
}
