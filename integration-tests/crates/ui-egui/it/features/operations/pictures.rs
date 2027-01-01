//! A shape operation that removes a picture asks first (`docs/commands/draw.md` "What is read of an operand"): the card, its buttons and keys, no question where nothing
//! is removed, and a program that says `drop_pictures` and is asked nothing.

use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{key, shape_ids};
use crate::features::operations::operations::{hit, run_from_menu, two_squares, undo_steps, wide};
use crate::support::{Rest, TempDir, Window, call, controlled, run_command};

fn png_file(dir: &TempDir) -> std::path::PathBuf {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 8, 4);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[30_u8, 140, 30, 255].iter().copied().cycle().take(8 * 4 * 4).collect::<Vec<u8>>()).unwrap();
    }
    let path = dir.path().join("photo.png");
    std::fs::write(&path, bytes).unwrap();
    path
}

/// Adds a picture 2 by 1 inches over the upper right of the two squares, and returns its id.
fn add_picture(w: &mut Window, dir: &TempDir) -> u32 {
    let before = shape_ids(w);
    let file = png_file(dir);
    run_command(w, "insert.picture", json!({"path": file.to_str().unwrap(), "x": 6.0, "y": 6.0, "width": 2.0, "height": 1.0}));
    *shape_ids(w).iter().find(|id| !before.contains(id)).expect("the picture")
}

/// The two squares and pictures, `count` of them, all selected, the squares first.
fn with_pictures(dir: &TempDir, count: usize) -> (Window, Vec<u32>) {
    let mut w = wide(dir, &two_squares());
    let pictures: Vec<u32> = (0..count).map(|_| add_picture(&mut w, dir)).collect();
    let mut ids = vec![1, 2];
    ids.extend(&pictures);
    w.state_mut().select(&ids);
    w.rest();
    (w, ids)
}

fn asked(w: &Window) -> bool {
    w.state().element("removepictures.ok").is_some()
}

fn says(w: &Window, words: &str) -> bool {
    w.query_by_label(words).is_some()
}

fn pictures_left(w: &Window) -> usize {
    let d = w.state().session().document().unwrap();
    d.pages.get(0).unwrap().shapes.iter().filter(|shape| shape.foreign.is_some()).count()
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

#[test]
fn union_of_a_picture_asks_and_cancel_and_escape_change_nothing_and_ok_removes_it() {
    let dir = TempDir::new("ops-picture");
    let (mut w, ids) = with_pictures(&dir, 1);
    let (before, steps) = (revision(&w), undo_steps(&w));
    run_from_menu(&mut w, "Union");
    assert!(asked(&w), "the question");
    assert!(says(&w, "Remove the picture?"), "the heading");
    assert!(says(&w, "Union uses only the outline of a picture. The picture itself is removed. You can undo this."), "the words");
    assert_eq!((revision(&w), pictures_left(&w)), (before, 1), "nothing is done yet");
    hit(&mut w, "removepictures.cancel");
    assert!(!asked(&w));
    assert_eq!((revision(&w), undo_steps(&w), w.state().selection().to_vec()), (before, steps, ids.clone()), "Cancel makes no step");
    run_from_menu(&mut w, "Union");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!asked(&w) && revision(&w) == before, "Escape is Cancel");
    run_from_menu(&mut w, "Union");
    hit(&mut w, "removepictures.ok");
    assert!(!asked(&w));
    assert_eq!(pictures_left(&w), 0);
    assert_eq!(undo_steps(&w), (steps.0 + 1, 0), "one step");
    let next = w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned);
    assert_eq!(next.as_deref(), Some("Union"));
    assert_eq!(w.state().selection(), &shape_ids(&w)[..], "the shape made is selected");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(pictures_left(&w), 1, "Undo brings the picture back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn enter_is_ok_and_the_enter_that_chose_the_command_is_no_answer() {
    let dir = TempDir::new("ops-picture-enter");
    let (mut w, _) = with_pictures(&dir, 1);
    let before = revision(&w);
    // The command and the Enter that would have chosen it come in the same frame as the card's first.
    w.state_mut().execute("operations.subtract", &json!({})).unwrap();
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::Key { key: Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
    assert!(asked(&w), "the card waits");
    assert_eq!(revision(&w), before);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!asked(&w));
    assert_eq!(pictures_left(&w), 0);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn several_pictures_are_said_in_the_plural() {
    let dir = TempDir::new("ops-pictures");
    let (mut w, _) = with_pictures(&dir, 2);
    run_from_menu(&mut w, "Combine");
    assert!(says(&w, "Remove the pictures?"));
    assert!(says(&w, "Combine uses only the outlines of the pictures. The pictures themselves are removed. You can undo this."));
    hit(&mut w, "removepictures.ok");
    assert_eq!(pictures_left(&w), 0);
}

#[test]
fn no_question_without_a_picture_and_none_for_offset() {
    let dir = TempDir::new("ops-no-question");
    let mut w = wide(&dir, &two_squares());
    w.state_mut().select(&[1, 2]);
    w.rest();
    run_from_menu(&mut w, "Union");
    assert!(!asked(&w));
    assert_eq!(shape_ids(&w).len(), 1, "done at once");
    let dir = TempDir::new("ops-offset-picture");
    let (mut w, ids) = with_pictures(&dir, 1);
    w.state_mut().select(&ids[2..]);
    w.rest();
    run_command(&mut w, "operations.offset", json!({"distance": 0.25}));
    assert!(!asked(&w), "Offset keeps the picture");
    assert_eq!(pictures_left(&w), 1);
}

#[test]
fn a_drawing_a_program_changed_while_the_question_was_open_is_left_as_it_is() {
    let dir = TempDir::new("ops-picture-changed");
    let (mut w, _) = with_pictures(&dir, 1);
    run_from_menu(&mut w, "Union");
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 1.0, "y": 1.0}));
    hit(&mut w, "removepictures.ok");
    assert_eq!(pictures_left(&w), 1, "the picture stays");
    assert_eq!(w.state().notice(), Some("The drawing changed while the question was open: choose Union again."));
}

#[test]
fn a_program_is_refused_without_the_parameter_and_is_never_asked() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params}));
    let dir = TempDir::new("ops-picture-program");
    run(&mut w, "file.new", json!({})).unwrap();
    run(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    let file = png_file(&dir);
    run_command(&mut w, "insert.picture", json!({"path": file.to_str().unwrap(), "x": 3.5, "y": 3.0, "width": 2.0, "height": 1.0}));
    let ids = shape_ids(&w);
    run(&mut w, "edit.select", json!({"ids": ids})).unwrap();
    let refused = run(&mut w, "operations.union", json!({})).unwrap_err();
    assert!(refused.contains("drop_pictures"), "{refused}");
    w.rest();
    assert!(!asked(&w) && pictures_left(&w) == 1, "no question, and nothing is done");
    run(&mut w, "operations.union", json!({"drop_pictures": true})).unwrap();
    w.rest();
    assert!(!asked(&w));
    assert_eq!(pictures_left(&w), 0);
    assert_eq!(w.state().ui_panics(), 0);
}
