//! The rows of the box that edits a text in place are the lines that are drawn, so Home and End go to the ends of a drawn line.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{click_at, frame_of, key, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, fast_window, run_command};

/// A window on a new drawing with a rectangle 0.8 inch of room wide that holds a date and a time in Arial of 12 points, its text open for typing.
fn typing() -> Window {
    diacraft_engine::measure::use_bundled_fonts();
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let id = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap()["id"].as_u64().unwrap();
    session.execute("text.format", &json!({"ids": [id], "font": "Arial", "size": 12})).unwrap();
    session.execute("sheet.set_cell", &json!({"id": id, "cell": "Width", "formula": "0.911111 in"})).unwrap();
    session.execute("shape.set_text", &json!({"id": id, "text": "2026-12-27 08:30-09:45"})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w.rest();
    let shape = shape_ids(&w)[0];
    let (x, y, width, height) = frame_of(&w, shape);
    click_at(&mut w, x + width / 2.0, y + height / 2.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text is open");
    w
}

/// Where the caret is, when no character is selected.
fn caret(w: &Window) -> usize {
    let (from, to) = w.state().edited_text_selection().expect("a selection");
    assert_eq!(from, to, "a caret");
    from
}

#[test]
fn the_rows_of_the_box_are_the_drawn_lines_and_home_and_end_go_to_their_ends() {
    let mut w = typing();
    let rows = w.state().edited_text_rows();
    let words: Vec<&str> = rows.iter().map(|(_, text)| text.trim_end()).collect();
    assert_eq!(words, ["2026-12-", "27 08:30-", "09:45"]);
    key(&mut w, Key::Home, ctrl());
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(caret(&w), "2026-12-".len(), "the end of the first drawn line");
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Home, Modifiers::NONE);
    assert_eq!(caret(&w), "2026-12-".len(), "the start of the second drawn line");
    key(&mut w, Key::End, Modifiers::NONE);
    assert_eq!(caret(&w), "2026-12-27 08:30-".len(), "the end of the second drawn line");
}
