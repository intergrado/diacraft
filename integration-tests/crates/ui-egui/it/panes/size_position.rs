//! Size & Position of a selected guide in the window: it shows its place, moves by a typed value and
//! turns by the Orientation list; and of a wide arrow, whose Height is its width. The pointer and the keys are given to egui as a
//! person's would be, and what is checked is the document the commands changed.

pub(crate) mod pin_grid;
pub(crate) mod units;

use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::snap::Axis;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use egui::Key;
use egui_kittest::kittest::{By, Queryable as _};
use serde_json::{Value, json};

use crate::edit::guides::guides::{add_guide, guides, page_id};
use crate::edit::text::editing::{click_at, drag_tile_to, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::fixture;
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, is_enabled, open, shown_in, type_in, undo, window_of};
use crate::support::{Rest, TempDir, Window, run_command};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The window's guide points as `guide.list` gives them: x and y in paper inches.
fn points(w: &mut Window) -> Vec<(f64, f64)> {
    let page = page_id(w);
    let answer = w.state_mut().execute("guide.list", &json!({"page": page})).unwrap();
    answer["points"].as_array().unwrap().iter().map(|p| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap())).collect()
}

fn execute(w: &mut Window, command: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(command, &params).unwrap();
    w.rest();
    answer
}

/// The guides selected as Select by Type takes them: all of the page's.
fn select_guides(w: &mut Window) {
    run_command(w, "edit.selectByType", json!({"types": ["guide"]}));
}

/// A window with Size & Position open and the one guide of `orientation` at `at` selected.
fn window_with_a_guide(orientation: &str, at: f64) -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let id = add_guide(&mut w, orientation, at);
    select_guides(&mut w);
    open(&mut w, "size_position");
    (w, id)
}

fn xy(w: &Window) -> (String, String) {
    (shown_in(w, "pane.size.x"), shown_in(w, "pane.size.y"))
}

/// The rectangle at (3, 6) and the diamond at (7, 6), with the rectangle selected and Size & Position open.
fn two_shapes_and_the_pane() -> (Window, Vec<u32>) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 6.0);
    drag_tile_to(&mut w, "Diamond", 7.0, 6.0);
    let ids = shape_ids(&w);
    w.state_mut().select(&[ids[0]]);
    open(&mut w, "size_position");
    w.rest();
    (w, ids)
}

/// Types `text` in the field `name` and leaves the box open.
fn type_only(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    w.rest();
}

/// Presses the control whose accessibility node has `author` as its author id, without a pointer, and lets the window settle.
fn press_accesskit_author(w: &mut Window, author: &str) {
    let node = w.query_all(By::new().predicate(move |node| node.author_id() == Some(author))).next();
    node.unwrap_or_else(|| panic!("no control with author id {author}")).click_accesskit();
    w.step();
    w.rest();
}

fn choose(w: &mut Window, item: usize) {
    click_on(w, "pane.size.orientation");
    click_on(w, &format!("pane.size.orientation.item.{item}"));
}

#[test]
fn a_level_guide_shows_its_pin_angle_and_orientation_and_a_typed_y_moves_it() {
    let (mut w, g) = window_with_a_guide("horizontal", 5.0);
    w.get_by_label(&format!("Size & Position - Sheet.{g}"));
    assert_eq!(xy(&w), ("0 in".to_owned(), "5 in".to_owned()));
    assert_eq!((shown_in(&w, "pane.size.angle"), shown_in(&w, "pane.size.orientation")), ("0 deg".to_owned(), "Horizontal".to_owned()));
    for name in ["pane.size.x", "pane.size.y", "pane.size.angle", "pane.size.orientation"] {
        assert!(is_enabled(&w, name), "{name} works");
    }
    assert!(w.state().element("pane.size.width").is_none() && w.state().element("pane.size.height").is_none(), "no size");
    let before = w.state().session().revision();
    type_in(&mut w, "pane.size.y", "6");
    assert!(near(guides(&w)[0].at, 6.0), "{:?}", guides(&w));
    assert_eq!(w.state().session().revision(), before + 1, "one command");
    assert_eq!((next_undo(&w).as_deref(), shown_in(&w, "pane.size.y")), (Some("Size & Position"), "6 in".to_owned()));
    undo(&mut w);
    assert!(near(guides(&w)[0].at, 5.0), "one Undo");
}

#[test]
fn an_upright_guide_takes_a_typed_x() {
    let mut w = edit_window([1280.0, 900.0]);
    add_guide(&mut w, "vertical", 4.0);
    click_at(&mut w, 4.0, 6.5);
    open(&mut w, "size_position");
    assert_eq!((shown_in(&w, "pane.size.angle"), shown_in(&w, "pane.size.orientation")), ("90 deg".to_owned(), "Vertical".to_owned()));
    type_in(&mut w, "pane.size.x", "3 in");
    assert!(near(guides(&w)[0].at, 3.0), "{:?}", guides(&w));
    assert_eq!(next_undo(&w).as_deref(), Some("Size & Position"));
}

#[test]
fn the_orientation_list_and_a_typed_angle_turn_a_guide() {
    let (mut w, _) = window_with_a_guide("horizontal", 5.0);
    choose(&mut w, 1);
    assert_eq!(guides(&w)[0].axis, Axis::X, "upright");
    assert_eq!((shown_in(&w, "pane.size.orientation"), shown_in(&w, "pane.size.angle")), ("Vertical".to_owned(), "90 deg".to_owned()));
    assert_eq!(next_undo(&w).as_deref(), Some("Size & Position"));
    // The choice it shows does nothing.
    let revision = w.state().session().revision();
    choose(&mut w, 1);
    assert_eq!(w.state().session().revision(), revision);
    // Any angle turns it about its pin, in one step.
    let (before, at) = (steps(&w), xy(&w));
    type_in(&mut w, "pane.size.angle", "30");
    assert!(guides(&w).is_empty(), "it is neither level nor upright");
    assert_eq!((shown_in(&w, "pane.size.orientation"), shown_in(&w, "pane.size.angle")), ("Rotated".to_owned(), "30 deg".to_owned()));
    assert_eq!((steps(&w), next_undo(&w).as_deref(), xy(&w)), (before + 1, Some("Size & Position"), at));
    // Its X and Y move the pin, and Rotated, which the list shows, does nothing.
    type_in(&mut w, "pane.size.x", "2");
    assert_eq!((shown_in(&w, "pane.size.x"), shown_in(&w, "pane.size.angle")), ("2 in".to_owned(), "30 deg".to_owned()));
    let revision = w.state().session().revision();
    choose(&mut w, 2);
    assert_eq!(w.state().session().revision(), revision);
    type_in(&mut w, "pane.size.angle", "0");
    assert_eq!((guides(&w)[0].axis, shown_in(&w, "pane.size.orientation")), (Axis::Y, "Horizontal".to_owned()));
    // Rotated while the list shows Horizontal changes nothing and is a step all the same.
    let (before, was) = (steps(&w), guides(&w));
    choose(&mut w, 2);
    assert_eq!((steps(&w), guides(&w), shown_in(&w, "pane.size.orientation")), (before + 1, was, "Horizontal".to_owned()));
}

#[test]
fn a_guide_point_moves_by_its_x_and_y_and_has_no_size() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    execute(&mut w, "guide.add", json!({"page": page, "x": 2.0, "y": 3.0}));
    select_guides(&mut w);
    open(&mut w, "size_position");
    assert_eq!(xy(&w), ("2 in".to_owned(), "3 in".to_owned()));
    assert!(is_enabled(&w, "pane.size.x") && is_enabled(&w, "pane.size.y"));
    for name in ["pane.size.width", "pane.size.height", "pane.size.angle"] {
        assert!(!is_enabled(&w, name), "{name} is quiet");
    }
    type_in(&mut w, "pane.size.x", "4");
    type_in(&mut w, "pane.size.y", "6");
    assert_eq!(points(&mut w), vec![(4.0, 6.0)]);
}

#[test]
fn several_guides_are_quiet() {
    let mut w = edit_window([1280.0, 900.0]);
    add_guide(&mut w, "horizontal", 5.0);
    add_guide(&mut w, "vertical", 3.0);
    select_guides(&mut w);
    open(&mut w, "size_position");
    assert!(!is_enabled(&w, "pane.size.x") && shown_in(&w, "pane.size.x").is_empty());
    assert!(w.state().element("pane.size.orientation").is_none());
}

#[test]
fn a_locked_guide_says_why_it_did_not_move() {
    let mut w = edit_window([1280.0, 900.0]);
    let g = add_guide(&mut w, "horizontal", 5.0);
    execute(&mut w, "sheet.set_cell", json!({"id": g, "cell": "LockMoveY", "formula": "1"}));
    select_guides(&mut w);
    open(&mut w, "size_position");
    type_in(&mut w, "pane.size.y", "6");
    let why = w.state().pane_field_refusal("pane.size.y").unwrap_or_default().to_owned();
    assert!(why.contains("locked against moving up and down"), "{why}");
    assert!(near(guides(&w)[0].at, 5.0));
}

#[test]
fn a_typed_value_is_read_from_the_rulers_zero_at_the_drawing_scale() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
    execute(&mut w, "page.ruler_grid", json!({"ruler_zero_x": 1.0}));
    add_guide(&mut w, "vertical", 4.0);
    select_guides(&mut w);
    open(&mut w, "size_position");
    // 3 paper inches from the ruler's zero are 12 feet of the drawing at 1/4 inch to a foot.
    assert_eq!(shown_in(&w, "pane.size.x"), "12 ft");
    type_in(&mut w, "pane.size.x", "20 ft");
    assert!(near(guides(&w)[0].at, 6.0), "20 ft are 5 paper inches from the zero: {:?}", guides(&w));
    assert_eq!(shown_in(&w, "pane.size.x"), "20 ft");
}

#[test]
fn a_guide_points_x_and_y_are_read_from_the_rulers_zero_at_the_drawing_scale() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
    execute(&mut w, "page.ruler_grid", json!({"ruler_zero_x": 1.0, "ruler_zero_y": 2.0}));
    let page = page_id(&w);
    execute(&mut w, "guide.add", json!({"page": page, "x": 4.0, "y": 5.0}));
    select_guides(&mut w);
    open(&mut w, "size_position");
    // 3 paper inches from each zero are 12 feet of the drawing.
    assert_eq!(xy(&w), ("12 ft".to_owned(), "12 ft".to_owned()));
    type_in(&mut w, "pane.size.y", "20 ft");
    let now = points(&mut w);
    assert!(now.len() == 1 && near(now[0].0, 4.0) && near(now[0].1, 7.0), "20 ft are 5 paper inches from the zero: {now:?}");
}

/// An assistive press on Undo writes the width typed in the open box and takes it back alone, leaving both shapes.
#[test]
fn a_screen_reader_press_on_undo_takes_back_the_typed_width() {
    let (mut w, ids) = two_shapes_and_the_pane();
    type_only(&mut w, "pane.size.width", "3");
    press_accesskit_author(&mut w, "qat.Undo");
    assert_eq!(shape_ids(&w), ids, "both shapes are still there: the Undo took back the width and nothing else");
    assert!(near(frame_of(&w, ids[0]).2, 1.5), "{:?}", frame_of(&w, ids[0]));
}

/// An assistive press on Save writes the width typed in the open box into the saved file.
#[test]
fn a_screen_reader_press_on_save_keeps_the_typed_width() {
    let dir = TempDir::new("width-accesskit-save");
    let path = dir.file("saved.vsdx");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = crate::files::saving::window_with_save(&path, &asked);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    open(&mut w, "size_position");
    w.rest();
    type_only(&mut w, "pane.size.width", "3");
    press_accesskit_author(&mut w, "qat.Save");
    w.rest();
    assert!(path.exists(), "the drawing was saved");
    let mut saved = Session::new();
    saved.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let width = saved.execute("shape.placement", &json!({"ids": [id]})).unwrap()["shapes"][0]["width"].as_f64().unwrap();
    assert!((width - 3.0).abs() < 1e-6, "the saved file holds the width that was waiting: {width}");
    assert!(!w.state().is_dirty(), "and the drawing is saved, not saved and then changed");
}

/// The window with a diagram of two free connectors open: shape 1, 400 px long, of `style`, and shape 2, a plain line.
fn window_with_connectors(style: &str) -> Window {
    let edge = |id: &str, style: &str, y: u32| {
        format!(
            "<mxCell id=\"{id}\" value=\"\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"200\" y=\"{y}\" as=\"sourcePoint\"/><mxPoint x=\"600\" y=\"{y}\" as=\"targetPoint\"/></mxGeometry></mxCell>"
        )
    };
    let cells = format!("{}{}", edge("a", style, 300), edge("b", "", 500));
    let dir = TempDir::new("arrow-width");
    let path = dir.path().join("arrows.drawio");
    std::fs::write(&path, mxfile(&[plain_page("Page-1", &cells)])).unwrap();
    let mut w = edit_window([1280.0, 900.0]);
    execute(&mut w, "file.open", json!({"path": path}));
    w
}

#[test]
fn a_wide_arrow_shows_its_width_and_a_typed_one_changes_it_in_one_step() {
    let mut w = window_with_connectors("shape=flexArrow;endArrow=classic;width=20;");
    open(&mut w, "size_position");
    w.state_mut().select(&[1]);
    w.rest();
    assert_eq!(shown_in(&w, "pane.size.length"), "4 in");
    assert!(is_enabled(&w, "pane.size.height"));
    assert_eq!(shown_in(&w, "pane.size.height"), "0.2 in");
    let before = steps(&w);
    type_in(&mut w, "pane.size.height", "0.45");
    assert_eq!(shown_in(&w, "pane.size.height"), "0.45 in");
    assert_eq!(steps(&w), before + 1, "one step");
    assert_eq!(shown_in(&w, "pane.size.length"), "4 in", "its ends stay");
    undo(&mut w);
    assert_eq!(shown_in(&w, "pane.size.height"), "0.2 in");
    // A line has no height of its own.
    w.state_mut().select(&[2]);
    w.rest();
    assert_eq!(shown_in(&w, "pane.size.length"), "4 in");
    assert!(shown_in(&w, "pane.size.height") == "0 in" && !is_enabled(&w, "pane.size.height"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A guard holds its own cell and nothing is said. A width typed for a shape whose `Width` is guarded goes back to the held one, makes no step and puts no words under the
/// field or in the status bar.
#[test]
fn a_width_typed_for_a_guarded_width_goes_back_and_nothing_is_said() {
    let dir = TempDir::new("guarded");
    let mut w = window_of(&dir, &fixture::guarded_width_vsdx());
    w.state_mut().select(&[1]);
    open(&mut w, "size_position");
    w.rest();
    let revision = w.state().session().revision();
    let held = shown_in(&w, "pane.size.width");
    let notice = w.state().notice().map(str::to_owned);
    type_in(&mut w, "pane.size.width", "3");
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "no step");
    assert_eq!(shown_in(&w, "pane.size.width"), held, "the held width is shown again");
    assert_eq!(w.state().pane_field_refusal("pane.size.width"), None, "nothing under the field");
    assert_eq!(w.state().notice(), notice.as_deref(), "nothing in the status bar");
}
