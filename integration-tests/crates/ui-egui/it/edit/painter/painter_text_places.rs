//! The Format Painter inside the text of a table cell, of a connector's label and of a new box (`docs/commands/format.md`), and the pictures of the text with the painter on.

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::look_of_range;
use diacraft_ui_egui::DiacraftApp;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::painter::painter_text::{RED, SETTLE, WIDE, clicks, drag_words, frames, hit, inside, open, painter, style};
use crate::edit::text::editing::{click_at, drag_with, edit_window, key, shape_ids, type_text};
use crate::edit::text::table_cells::{double_click, open as open_table, place};
use crate::files::saving::ctrl;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, run_command};
use crate::window::mini_toolbar::mini_toolbar::{two_rectangles, undo_len};

#[test]
fn the_words_of_a_table_cell_are_painted() {
    let (mut w, table, cells, _dir) = open_table();
    let cell = cells[3];
    run_command(&mut w, "shape.set_text", json!({"id": cell, "text": "ab cd ef"}));
    run_command(&mut w, "text.format", json!({"ids": [cell], "start": 3, "end": 5, "bold": true, "color": "#ff0000"}));
    double_click(&mut w, place(1, 1));
    assert_eq!(w.state().edited_text_shape(), Some(cell), "the cell's text is open");
    drag_words(&mut w, 3, 5);
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    drag_words(&mut w, 6, 8);
    let painted = style(&w, cell, 6, 8);
    assert!(painted.0 && painted.2 == RED, "{painted:?}");
    assert_eq!(w.state().edited_text_shape(), Some(cell), "and the cell stays open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().selection(), [table]);
}

#[test]
fn the_words_of_a_connectors_label_are_painted() {
    let mut w = edit_window(WIDE);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let added = w.state_mut().execute("connector.add", &json!({"page": page, "from": {"x": 2.0, "y": 4.0}, "to": {"x": 7.0, "y": 4.0}})).unwrap();
    let id = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "One two three"}));
    run_command(&mut w, "text.format", json!({"ids": [id], "start": 4, "end": 7, "bold": true, "color": "#ff0000"}));
    open(&mut w, id);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    drag_words(&mut w, 8, 13);
    assert_eq!(undo_len(&w), steps + 1);
    let painted = style(&w, id, 8, 13);
    assert!(painted.0 && painted.2 == RED, "{painted:?}");
    assert_eq!(w.state().edited_text_shape(), Some(id));
}

/// A window with a new box (`tool.text`, dragged out) that holds "One two three", `two` bold by Ctrl+B, nothing sent.
fn new_box() -> Window {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.text", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 2.0), Modifiers::NONE);
    type_text(&mut w, "One two three");
    drag_words(&mut w, 4, 7);
    key(&mut w, Key::B, ctrl());
    assert!(shape_ids(&w).is_empty(), "no shape has been made");
    w
}

fn text_of(w: &Window, id: u32) -> String {
    let doc = w.state().session().document().unwrap();
    shown_text_view(doc, doc.pages.get(0).unwrap().id, id).unwrap().chars
}

#[test]
fn the_words_of_a_new_box_are_painted_and_the_box_is_made_with_them() {
    let mut w = new_box();
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    assert!(shape_ids(&w).is_empty(), "choosing it sends nothing");
    drag_words(&mut w, 8, 13);
    assert!(shape_ids(&w).is_empty(), "and painting the words of a new box sends nothing");
    assert!(painter(&w).is_null());
    key(&mut w, Key::Escape, Modifiers::NONE);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1, "the box is made: {ids:?}");
    assert_eq!(text_of(&w, ids[0]), "One two three");
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let run = |from, to| look_of_range(doc, page, &[ids[0]], from, to).unwrap();
    assert!(run(4, 7).look.bold && run(8, 13).look.bold, "\"two\" and \"three\" are bold");
    assert!(!run(0, 3).look.bold);
}

#[test]
fn a_new_box_and_another_shape_pressed_with_the_painter_on_paints_it_with_the_boxs_look() {
    let mut w = edit_window(WIDE);
    let (_, b) = two_rectangles(&mut w);
    run_command(&mut w, "shape.format", json!({"ids": [b], "fill": "#00ff00"}));
    run_command(&mut w, "tool.text", json!({}));
    drag_with(&mut w, (2.0, 3.0), (5.0, 2.0), Modifiers::NONE);
    type_text(&mut w, "One two");
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    click_at(&mut w, 7.0, 5.0);
    assert_eq!(shape_ids(&w).len(), 3, "the box is made");
    assert_eq!(w.state().edited_text(), None);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let look = diacraft_engine::formatting::look_of(doc, page, &[b]).unwrap().remove(0);
    assert_eq!(look.fill, None, "a text box has no fill, and the other shape took that");
    assert!(painter(&w).is_null());
}

#[test]
fn a_click_on_a_word_of_a_new_box_paints_it() {
    let mut w = new_box();
    hit(&mut w, "ribbon.Home.FormatPainter");
    frames(&mut w, SETTLE);
    let three = inside(&w, 10);
    clicks(&mut w, three, 1);
    assert!(painter(&w).is_null());
    key(&mut w, Key::Escape, Modifiers::NONE);
    let id = shape_ids(&w)[0];
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    assert!(look_of_range(doc, page, &[id], 8, 13).unwrap().look.bold);
}

/// The text open with the painter on, in the light and the dark theme, written to the folder `PAINTER_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the open text with the Format Painter on to PAINTER_SHOTS, for a person to look at"]
fn a_look_at_the_painter_in_an_open_text() {
    let dir = std::path::PathBuf::from(std::env::var_os("PAINTER_SHOTS").expect("PAINTER_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = fast_window_with(app, WIDE, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 150}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let (a, _) = two_rectangles(&mut w);
        run_command(&mut w, "shape.set_text", json!({"id": a, "text": "One two three"}));
        run_command(&mut w, "text.format", json!({"ids": [a], "start": 4, "end": 7, "bold": true, "italic": true, "color": "#ff0000"}));
        open(&mut w, a);
        drag_words(&mut w, 4, 7);
        frames(&mut w, SETTLE * 2);
        save_png(&dir.join(format!("{theme}-1-words-selected.png")), paint(&w, &textures));
        hit(&mut w, "ribbon.Home.FormatPainter");
        let over = inside(&w, 10);
        crate::support::move_to(&mut w, over);
        frames(&mut w, SETTLE);
        save_png(&dir.join(format!("{theme}-2-painter-on.png")), paint(&w, &textures));
        drag_words(&mut w, 8, 13);
        frames(&mut w, SETTLE);
        save_png(&dir.join(format!("{theme}-3-painted.png")), paint(&w, &textures));
        drag_words(&mut w, 4, 7);
        frames(&mut w, SETTLE * 2);
        hit(&mut w, "ribbon.mini.FormatPainter");
        frames(&mut w, SETTLE);
        save_png(&dir.join(format!("{theme}-4-painter-on-from-the-toolbar.png")), paint(&w, &textures));
        drag_words(&mut w, 0, 3);
        frames(&mut w, SETTLE);
        save_png(&dir.join(format!("{theme}-5-painted-with-the-toolbar.png")), paint(&w, &textures));
    }
}
