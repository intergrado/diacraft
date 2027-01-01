//! While a notice is on the status bar it comes first: the size of the selection, and then the place of the cell, give way until it goes.

use std::time::Duration;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Rect, Shape};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

use crate::edit::text::editing::key;
use crate::edit::text::table_cells::{double_click, drawing, opened, place, table_of};
use crate::support::{Rest, TempDir, Window, fast_window_at, run_command};

const LANGUAGES: [&str; 10] = ["en", "da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"];

/// A window of `width` points at 115 % on the drawing of one table.
fn window(width: f32) -> (Window, Vec<u32>, TempDir) {
    let (session, dir) = opened(&drawing());
    let mut w = fast_window_at(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [width, 800.0], 1.15);
    w.rest();
    run_command(&mut w, "view.zoom", json!({ "percent": 100 }));
    let (_, cells) = table_of(&w);
    (w, cells, dir)
}

/// The whole words of each text the last frame painted that is cut.
fn cut_texts(w: &Window) -> Vec<String> {
    fn walk(shape: &Shape, found: &mut Vec<String>) {
        match shape {
            Shape::Text(text) if text.galley.elided => found.push(text.galley.job.text.clone()),
            Shape::Vec(inner) => inner.iter().for_each(|shape| walk(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

fn element(w: &Window, name: &str) -> Option<Rect> {
    w.state().element(name).map(|element| element.rect)
}

/// Opens the last cell of the table and presses Tab, which says that no row is added.
fn say_the_last_cell(w: &mut Window, cells: &[u32]) {
    double_click(w, place(1, 2));
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    key(w, Key::Tab, Modifiers::NONE);
    assert!(w.state().notice().is_some());
    w.rest();
}

fn leave_the_cell(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
    key(w, Key::Escape, Modifiers::NONE);
    for _ in 0..60 {
        w.step();
    }
}

#[test]
fn the_notice_of_the_last_cell_is_drawn_whole_in_every_language_and_the_parts_come_back() {
    let (mut w, cells, _dir) = window(1280.0);
    for language in LANGUAGES {
        run_command(&mut w, "window.displayLanguage", json!({ "code": language }));
        say_the_last_cell(&mut w, &cells);
        let notice = w.state().notice().unwrap().to_owned();
        let shown = element(&w, "status.notice").unwrap_or_else(|| panic!("{language}: no notice on the bar"));
        assert!(!cut_texts(&w).contains(&notice), "{language}: {notice:?} is cut");
        assert!(shown.right() <= w.ctx.content_rect().right(), "{language}: {shown:?}");
        // Its time runs out: the place of the cell and the size are back, the box still open.
        w.advance(Duration::from_secs(9));
        w.rest();
        assert!(element(&w, "status.notice").is_none(), "{language}: the notice stayed");
        assert!(element(&w, "status.cell").is_some(), "{language}: the place of the cell is not back");
        assert!(element(&w, "status.selection").is_some(), "{language}: the size is not back");
        leave_the_cell(&mut w);
    }
}

#[test]
fn where_there_is_room_the_size_and_the_cell_stay_beside_the_notice() {
    let (mut w, cells, _dir) = window(2000.0);
    say_the_last_cell(&mut w, &cells);
    for name in ["status.cell", "status.selection", "status.notice"] {
        assert!(element(&w, name).is_some(), "{name}");
    }
}

#[test]
fn a_notice_with_nothing_left_to_give_way_is_cut_and_keeps_its_words_in_a_tip() {
    let (mut w, cells, _dir) = window(700.0);
    run_command(&mut w, "window.displayLanguage", json!({ "code": "de" }));
    say_the_last_cell(&mut w, &cells);
    let notice = w.state().notice().unwrap().to_owned();
    assert!(element(&w, "status.cell").is_none() && element(&w, "status.selection").is_none());
    assert!(cut_texts(&w).contains(&notice));
    let node = w.get_by_label(&notice);
    assert_eq!(node.accesskit_node().description().as_deref(), Some(notice.as_str()));
}
