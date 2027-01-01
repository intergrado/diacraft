//! The borders between the spaces of the dock: a pointer, a finger or the arrow keys move one, a double click makes the spaces equal again, and the heights a person gave are kept
//! while the program runs.

use egui::{Key, Modifiers, Pos2, Rect, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, button, click, drag, move_to, run_command};

/// The least height of a space, in points.
const LEAST: f32 = 80.0;
/// What one press of an arrow key moves a border by, in points.
const STEP: f32 = 16.0;

const TWO: [&str; 2] = ["drawing_explorer", "size_position"];

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

/// Drawing Explorer over Size & Position, in a tall window.
fn two_panes() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "drawing_explorer");
    open(&mut w, "size_position");
    w
}

fn heights(w: &Window, panes: &[&str]) -> Vec<f32> {
    panes.iter().map(|p| rect_of(w, &format!("pane.{p}")).height()).collect()
}

fn border(w: &Window, at: usize) -> Pos2 {
    rect_of(w, &format!("panes.border.{at}")).center()
}

/// Where the first shape of page 1 stands, across the page.
fn pin_x(w: &Window) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    doc.shape(&at).unwrap().sheet.cell("PinX").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.5
}

#[test]
fn a_border_stands_between_two_spaces_and_none_is_drawn_for_one() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w, "drawing_explorer");
    assert!(w.state().element("panes.border.0").is_none());
    open(&mut w, "size_position");
    let equal = heights(&w, &TWO);
    assert!(close_to(equal[0], equal[1]), "the spaces begin equal: {equal:?}");
    let at = border(&w, 0);
    let (top, under) = (rect_of(&w, "pane.drawing_explorer"), rect_of(&w, "pane.size_position"));
    assert!(at.y >= top.bottom() - 4.0 && at.y <= under.top() + 4.0, "between the two: {at:?}");
}

#[test]
fn dragging_a_border_gives_height_from_one_space_to_the_next() {
    let mut w = two_panes();
    let before = heights(&w, &TWO);
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, 100.0));
    w.rest();
    let after = heights(&w, &TWO);
    assert!(close_to(after[0], before[0] + 100.0), "{before:?} {after:?}");
    assert!(close_to(after[1], before[1] - 100.0), "{before:?} {after:?}");
    assert_eq!(state(&w)["panes"], json!([["drawing_explorer"], ["size_position"]]), "`panes` says what it said");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_border_stops_at_the_least_height_of_a_space() {
    let mut w = two_panes();
    let all: f32 = heights(&w, &TWO).iter().sum();
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, 2_000.0));
    w.rest();
    let after = heights(&w, &TWO);
    assert!(close_to(after[1], LEAST) && close_to(after[0], all - LEAST), "{after:?}");
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, -2_000.0));
    w.rest();
    let after = heights(&w, &TWO);
    assert!(close_to(after[0], LEAST) && close_to(after[1], all - LEAST), "{after:?}");
}

#[test]
fn a_double_click_on_a_border_makes_the_spaces_equal_again() {
    let mut w = two_panes();
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, 150.0));
    w.rest();
    let at = border(&w, 0);
    click(&mut w, at);
    click(&mut w, at);
    w.rest();
    let after = heights(&w, &TWO);
    assert!(close_to(after[0], after[1]), "{after:?}");
}

#[test]
fn a_border_of_three_spaces_moves_the_two_beside_it_alone() {
    let mut w = two_panes();
    open(&mut w, "pan_zoom");
    let three = ["drawing_explorer", "size_position", "pan_zoom"];
    let before = heights(&w, &three);
    let at = border(&w, 1);
    drag(&mut w, at, vec2(0.0, 60.0));
    w.rest();
    let after = heights(&w, &three);
    assert!(close_to(after[0], before[0]), "{before:?} {after:?}");
    assert!(close_to(after[1], before[1] + 60.0) && close_to(after[2], before[2] - 60.0), "{before:?} {after:?}");
}

/// The border takes the keyboard, the arrows move it, and they move no shape of the drawing.
#[test]
fn the_arrow_keys_move_a_border_that_has_the_keyboard() {
    let mut w = two_panes();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
    let (x, before) = (pin_x(&w), heights(&w, &TWO));
    let at = border(&w, 0);
    click(&mut w, at);
    w.rest();
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    let moved = heights(&w, &TWO);
    assert!(close_to(moved[0], before[0] + STEP) && close_to(moved[1], before[1] - STEP), "{before:?} {moved:?}");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let moved = heights(&w, &TWO);
    assert!(close_to(moved[0], before[0] - STEP), "{before:?} {moved:?}");
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(pin_x(&w), x, "the arrows were the border's");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A finger moves a border as the pointer does: egui is told of the touch and of the pointer it stands for.
#[test]
fn a_finger_drags_a_border() {
    let mut w = two_panes();
    let before = heights(&w, &TWO);
    let from = border(&w, 0);
    let to = from + vec2(0.0, 90.0);
    let touch = |w: &mut Window, phase: egui::TouchPhase, pos: Pos2| {
        w.input_mut().events.push(egui::Event::Touch { device_id: egui::TouchDeviceId(1), id: egui::TouchId::from(1u64), phase, pos, force: None });
    };
    touch(&mut w, egui::TouchPhase::Start, from);
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=6 {
        let at = pos2(from.x, from.y + 15.0 * step as f32);
        touch(&mut w, egui::TouchPhase::Move, at);
        move_to(&mut w, at);
    }
    touch(&mut w, egui::TouchPhase::End, to);
    button(&mut w, to, false);
    w.input_mut().events.push(egui::Event::PointerGone);
    w.rest();
    let after = heights(&w, &TWO);
    assert!(close_to(after[0], before[0] + 90.0), "{before:?} {after:?}");
}

/// The heights a person gave stay when another drawing is opened, and the window state says them.
#[test]
fn the_heights_are_kept_while_the_program_runs_and_said_to_a_program() {
    let mut w = two_panes();
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, 120.0));
    w.rest();
    let resized = heights(&w, &TWO);
    let shares: Vec<f64> = state(&w)["paneShares"].as_array().expect("paneShares").iter().filter_map(Value::as_f64).collect();
    assert_eq!(shares.len(), 2);
    assert!((shares[0] + shares[1] - 1.0).abs() < 0.01 && shares[0] > shares[1], "{shares:?}");
    let of = f64::from(resized[0]) / f64::from(resized[0] + resized[1]);
    assert!((shares[0] - of).abs() < 0.01, "{shares:?} {resized:?}");
    run_command(&mut w, "file.new", json!({}));
    let after = heights(&w, &TWO);
    assert!(close_to(after[0], resized[0]) && close_to(after[1], resized[1]), "{resized:?} {after:?}");
}

/// A space that shares a pane keeps its height: docking and closing change no share of the others.
#[test]
fn a_pane_that_joins_a_space_keeps_its_height() {
    let mut w = two_panes();
    let at = border(&w, 0);
    drag(&mut w, at, vec2(0.0, 120.0));
    w.rest();
    let before = heights(&w, &TWO);
    open(&mut w, "pan_zoom");
    run_command(&mut w, "window.paneDock", json!({"pane": "pan_zoom", "with": "size_position"}));
    let after = heights(&w, &["drawing_explorer", "pan_zoom"]);
    assert!(close_to(after[0], before[0]) && close_to(after[1], before[1]), "{before:?} {after:?}");
}
