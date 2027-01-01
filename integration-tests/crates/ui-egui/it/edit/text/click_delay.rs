//! A double click on a shape and a triple click in a text: each click may come up to half a second after the one before.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Pos2};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, edit_window, frame_of, key};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

fn blocks_window() -> (Window, TempDir) {
    let dir = TempDir::new("text-click-delay");
    let path = fixture::write(dir.path(), "blocks.vsdx", &fixture::text_blocks_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = fast_window(app, [1600.0, 1100.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    (w, dir)
}

fn press_f2(w: &mut Window, id: u32) {
    let (x, y, width, height) = frame_of(w, id);
    click_at(w, x + width / 2.0, y + height / 2.0);
    key(w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text_area().is_some(), "the editor is drawn in the frame F2 is pressed");
}

#[test]
fn a_double_click_on_a_shape_opens_its_text_within_half_a_second() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    let pos = at(&w, 3.0, 6.0);
    crate::support::click(&mut w, pos);
    for _ in 0..22 {
        w.step();
    }
    crate::support::click(&mut w, pos);
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "a double click 0.45 s apart opens the shape's text");
    assert!(w.state().element("shape.text").is_some(), "the text box is drawn over the shape");
}

#[test]
fn three_clicks_in_a_text_select_the_paragraph_within_half_a_second() {
    let (mut w, _dir) = blocks_window();
    press_f2(&mut w, 1);
    for _ in 0..40 {
        w.step();
    }
    let first = w.state().edited_text_caret_rect(3).expect("the first line is laid out");
    let next = w.state().edited_text_caret_rect(4).expect("the first line is laid out");
    let on = Pos2::new((first.center().x + next.center().x) * 0.5, first.center().y);
    for click_no in 0..3 {
        if click_no > 0 {
            for _ in 0..22 {
                w.step();
            }
        }
        crate::support::click(&mut w, on);
    }
    w.rest();
    assert_eq!(w.state().edited_text(), Some("Process\nsecond line"));
    assert_eq!(w.state().edited_text_selection(), Some((0, 7)), "three clicks 0.45 s apart select the first paragraph");
}
