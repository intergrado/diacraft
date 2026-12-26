//! The double underline and the double strikethrough in the window: what the Underline button shows over a double line, and Ctrl+Shift+D on shapes,
//! on the characters of an open text and with nothing selected.

use diacraft_engine::formatting::{ShapeLook, look_of};
use diacraft_ui_egui::format::Pressed;
use diacraft_ui_egui::ribbon::spec::Press;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, shape_ids, three_shapes};
use crate::edit::text::text_edit::labelled_window;
use crate::panes::panes::{range_look, select_chars};
use crate::support::{Rest, TempDir, Window, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];
const CTRL: Modifiers = Modifiers::COMMAND;
const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: true };

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn look(w: &Window, id: u32) -> ShapeLook {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0)
}

/// The two lines under the text of shape `id`: single, then double.
fn underlines(w: &Window, id: u32) -> (bool, bool) {
    let l = look(w, id);
    (l.underline, l.double_underline)
}

/// V11, the second half: the Underline button stands for the single line, so a doubly underlined shape leaves it out; a press makes the line
/// single and the next takes it away.
#[test]
fn the_underline_button_is_not_pressed_over_a_double_line_and_a_press_makes_it_single() {
    let mut w = edit_window(WIDE);
    let ids = three_shapes(&mut w);
    let id = ids[2];
    let page = page_id(&w);
    run_command(&mut w, "text.format", json!({"ids": [id], "page": page, "double_underline": true}));
    assert_eq!(underlines(&w, id), (false, true));
    assert_eq!(w.state().press_state(Press::Underline), Pressed::Off, "the button is for the single line");

    press(&mut w, "ribbon.Home.Underline");
    w.rest();
    assert_eq!(underlines(&w, id), (true, false), "a press makes the line single");
    assert_eq!(w.state().press_state(Press::Underline), Pressed::On);

    press(&mut w, "ribbon.Home.Underline");
    w.rest();
    assert_eq!(underlines(&w, id), (false, false), "another press takes it away");
}

/// Ctrl+Shift+D doubles the underline of the shapes selected, and takes it away when all have it.
#[test]
fn ctrl_shift_d_turns_the_double_underline_on_and_off_for_the_shapes_selected() {
    let mut w = edit_window(WIDE);
    let ids = three_shapes(&mut w);
    w.state_mut().select(&ids);
    w.rest();
    key(&mut w, Key::D, CTRL_SHIFT);
    assert!(ids.iter().all(|&id| underlines(&w, id) == (false, true)), "every shape selected is doubly underlined");
    key(&mut w, Key::D, CTRL_SHIFT);
    assert!(ids.iter().all(|&id| underlines(&w, id) == (false, false)), "a second press takes the lines away");

    key(&mut w, Key::U, CTRL);
    key(&mut w, Key::D, CTRL_SHIFT);
    assert!(ids.iter().all(|&id| underlines(&w, id) == (false, true)), "a single line becomes a double one");
}

/// With a text open, Ctrl+Shift+D doubles the underline of the characters selected, and of no others.
#[test]
fn ctrl_shift_d_doubles_the_underline_of_the_characters_selected() {
    let dir = TempDir::new("double-underline-range");
    let (mut w, _) = labelled_window(&dir, |app| app);
    select_chars(&mut w, 0, 2);
    key(&mut w, Key::D, CTRL_SHIFT);
    assert_eq!(range_look(&mut w, 0, 2)["double_underline"], json!(true));
    assert_eq!(range_look(&mut w, 2, 4)["double_underline"], json!(false), "the others are not");
    key(&mut w, Key::D, CTRL_SHIFT);
    assert_eq!(range_look(&mut w, 0, 2)["double_underline"], json!(false), "a second press takes it away");
}

/// With nothing selected, Ctrl+Shift+D changes no shape and doubles the underline of the next shapes drawn.
#[test]
fn ctrl_shift_d_with_nothing_selected_is_for_the_next_shapes() {
    let mut w = edit_window(WIDE);
    let ids = three_shapes(&mut w);
    w.state_mut().select(&[]);
    w.rest();
    key(&mut w, Key::D, CTRL_SHIFT);
    assert!(shape_ids(&w) == ids && ids.iter().all(|&id| underlines(&w, id) == (false, false)), "no shape changes");
    assert_eq!(w.state().press_state(Press::DoubleUnderline), Pressed::On, "the next shapes are doubly underlined");
    key(&mut w, Key::D, CTRL_SHIFT);
    assert_eq!(w.state().press_state(Press::DoubleUnderline), Pressed::Off);
}
