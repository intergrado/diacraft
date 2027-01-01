//! A word that stands out of its text block while the text is edited in place: a click on its letters is a click on the text, wherever the block ends, and one beside them ends the typing.
//!
//! The drawings are of draw.io, whose labels keep their words whole.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2};
use serde_json::json;

use crate::edit::text::editing::{click_at, frame_of, key, shape_ids};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, click, fast_window, move_to, run_command};

const WORD: &str = "Internationalization";

/// A window at 200% on a draw.io drawing of one box of 60 by 60 px, with a label of three words whose last is wider than the box, and the box's text open for typing. The box is in the middle of
/// its page: the window shows no more than that at 200%.
fn typing(dir: &TempDir, align: &str) -> Window {
    let xml = format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/>\
         <mxCell id=\"a\" value=\"Data entry {WORD}\" style=\"whiteSpace=wrap;html=1;align={align};\" vertex=\"1\" parent=\"1\">\
         <mxGeometry x=\"395\" y=\"520\" width=\"60\" height=\"60\" as=\"geometry\"/></mxCell></root></mxGraphModel></diagram></mxfile>"
    );
    let path = fixture::write(dir.path(), "words.drawio", xml.as_bytes());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 200}));
    w.rest();
    let id = shape_ids(&w)[0];
    let (x, y, width, height) = frame_of(&w, id);
    click_at(&mut w, x + width / 2.0, y + height / 2.0);
    assert_eq!(w.state().selection(), [id], "the click is on the box");
    key(&mut w, Key::F2, Modifiers::NONE);
    w.rest();
    assert!(editing(&w), "the text is open");
    w
}

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap()
}

/// The row of the long word on the screen, and the text block it stands out of.
fn word_and_block(w: &Window) -> (Rect, Rect) {
    let rows = w.state().edited_text_rows();
    let words: Vec<&str> = rows.iter().map(|(_, text)| text.trim_end()).collect();
    assert_eq!(words, ["Data entry", WORD]);
    (rows[1].0, w.state().edited_text_area().expect("the block is drawn"))
}

/// Where the caret is, when no character is selected.
fn caret(w: &Window) -> usize {
    let (from, to) = w.state().edited_text_selection().expect("a selection");
    assert_eq!(from, to, "a caret");
    from
}

#[test]
fn a_click_on_the_letters_outside_the_block_puts_the_caret_there() {
    // How far the long word stands out at the left and at the right of the block, as shares of all that stands out.
    for (align, at_left, at_right) in [("left", 0.0, 1.0), ("center", 0.5, 0.5), ("right", 1.0, 0.0)] {
        let dir = TempDir::new("long-words");
        let mut w = typing(&dir, align);
        let (word, block) = word_and_block(&w);
        let out = word.width() - block.width();
        assert!(out > 40.0, "{align}: the word is much wider than the block: {word:?} {block:?}");
        for (share, end) in [(at_left, false), (at_right, true)] {
            if share == 0.0 {
                continue;
            }
            let over = if end { word.right() - block.right() } else { block.left() - word.left() };
            assert!((over - share * out).abs() < 14.0, "{align}: {over} of {out} at the {}", if end { "right" } else { "left" });
            // On the last letter, or the first, by its outer side.
            let x = if end { word.right() - 2.0 } else { word.left() + 2.0 };
            click(&mut w, pos2(x, word.center().y));
            w.rest();
            assert!(editing(&w), "{align}: a click on a letter goes on typing");
            assert_eq!(caret(&w), if end { "Data entry ".len() + WORD.len() } else { "Data entry ".len() }, "{align}");
            assert_eq!(word_and_block(&w), (word, block), "{align}: and moves nothing");
        }
    }
}

#[test]
fn a_drag_that_starts_on_a_letter_outside_the_block_selects_the_letters_it_passes() {
    let dir = TempDir::new("long-words-drag");
    let mut w = typing(&dir, "left");
    let (word, _) = word_and_block(&w);
    let at = |x: f32| pos2(x, word.center().y);
    let press = |w: &mut Window, pos: Pos2, pressed: bool| {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        w.step();
    };
    move_to(&mut w, at(word.right() - 1.0));
    press(&mut w, at(word.right() - 1.0), true);
    for x in [word.right() - 20.0, word.center().x, word.left() + 1.0] {
        move_to(&mut w, at(x));
    }
    press(&mut w, at(word.left() + 1.0), false);
    assert!(editing(&w));
    let first = "Data entry ".len();
    assert_eq!(w.state().edited_text_selection(), Some((first, first + WORD.len())));
}

#[test]
fn a_click_beside_the_letters_ends_the_typing() {
    for (align, sideways) in [("left", 1.0), ("right", -1.0)] {
        let dir = TempDir::new("long-words-beside");
        let mut w = typing(&dir, align);
        let (word, _) = word_and_block(&w);
        let end = if sideways > 0.0 { word.right() } else { word.left() };
        click(&mut w, pos2(end + sideways * 12.0, word.center().y));
        w.rest();
        assert!(!editing(&w), "{align}: a click past the word is a click on the page");
    }
}
