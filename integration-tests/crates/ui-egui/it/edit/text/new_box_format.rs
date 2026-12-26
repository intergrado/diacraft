//! A format pressed while a new text box is open formats the words of that box: the box stays open, nothing is sent until the box is made, and the
//! next shapes keep their format. An empty box and an empty shape keep the format for what is typed into them. The pointer and the keyboard are given
//! to the window as a person's would be, and what is checked is the drawing they changed.

use diacraft_engine::formatting::{Align, Position, RangeLook, Rgb, look_of_range, text_settings};
use diacraft_ui_egui::format::{Mix, Pressed};
use diacraft_ui_egui::ribbon::spec::Press;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::autocorrect::turn_off;
use crate::edit::text::editing::{click_at, drag_with, edit_window, key, legacy_drop, shape_ids, type_text};
use crate::files::saving::{ctrl, ctrl_shift};
use crate::support::{Rest, Window, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::{live, page_id, right_click, strip, undo_len};

const WIDE: [f32; 2] = [1280.0, 900.0];

fn editing(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap()
}

/// A window with a new box open, made by the tool `tool` at (4, 4).
fn box_of(tool: &str) -> Window {
    box_in(edit_window(WIDE), tool)
}

/// [`box_of`] in the window `w`, which has no shape.
fn box_in(mut w: Window, tool: &str) -> Window {
    run_command(&mut w, tool, json!({}));
    click_at(&mut w, 4.0, 4.0);
    assert!(editing(&w), "the box is open");
    assert!(shape_ids(&w).is_empty(), "and no shape has been made");
    w
}

fn box_open() -> Window {
    box_of("tool.text")
}

/// A window with the empty text of a rectangle open (F2). → the window and the rectangle.
fn empty_shape_open() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    w.state_mut().select(&[id]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(editing(&w), "the rectangle's text is open");
    (w, id)
}

fn run_of(w: &Window, id: u32, from: usize, to: usize) -> RangeLook {
    look_of_range(w.state().session().document().unwrap(), page_id(w), &[id], from, to).unwrap()
}

fn only_shape(w: &Window) -> u32 {
    let ids = shape_ids(w);
    assert_eq!(ids.len(), 1, "one shape: {ids:?}");
    ids[0]
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

/// What the next shape drawn takes (a query: it changes nothing).
fn next_shape(w: &mut Window) -> Value {
    w.state_mut().execute("document.next_formatting", &json!({})).unwrap()["formatting"].clone()
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn pressed(w: &Window, control: Press) -> Pressed {
    w.state().press_state(control)
}

/// Selects the `count` characters before the caret.
fn select_back(w: &mut Window, count: usize) {
    for _ in 0..count {
        key(w, Key::ArrowLeft, Modifiers::SHIFT);
    }
}

fn move_left(w: &mut Window, count: usize) {
    for _ in 0..count {
        key(w, Key::ArrowLeft, Modifiers::NONE);
    }
}

/// Draws a rectangle from (1, 1) to (2, 2) and types "A" into it. → it.
fn draw_a_rectangle(w: &mut Window) -> u32 {
    let before = shape_ids(w);
    run_command(w, "tool.rectangle", json!({}));
    drag_with(w, (1.0, 1.0), (2.0, 2.0), Modifiers::NONE);
    let made = shape_ids(w).into_iter().find(|id| !before.contains(id)).expect("a rectangle was drawn");
    run_command(w, "shape.set_text", json!({"id": made, "text": "A"}));
    made
}

// ---- a word in the box -----------------------------------------------------------------------------------------------------------------------

/// Ctrl+B with a word in a new box makes the word bold: the box stays open, nothing is sent, Bold is pressed in. The box is one step, and the next
/// rectangle drawn is plain.
#[test]
fn bold_by_the_keys_formats_the_word_of_a_new_box_and_the_next_rectangle_is_plain() {
    let mut w = box_open();
    type_text(&mut w, "word");
    let (revision, steps) = (w.state().session().revision(), undo_len(&w));
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w), "the box stays open");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent while the box is open");
    assert!(shape_ids(&w).is_empty());
    assert_eq!(pressed(&w, Press::Bold), Pressed::On, "the button is pressed in");
    assert_eq!(w.state().edited_text(), Some("word"));
    escape(&mut w);
    let id = only_shape(&w);
    assert!(run_of(&w, id, 0, 4).look.bold, "the word is bold");
    assert_eq!(undo_len(&w), steps + 1, "the box and its format are one step");
    assert_eq!(next_undo(&w).as_deref(), Some("Set Text"));
    assert_eq!(next_shape(&mut w)["bold"], false, "the next shapes keep their format");
    let drawn = draw_a_rectangle(&mut w);
    assert!(!run_of(&w, drawn, 0, 1).look.bold, "the next rectangle is plain");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The ribbon's Bold does the same, and so does the Bold of the toolbar over the text, whose order buttons wait for a shape.
#[test]
fn bold_from_the_ribbon_and_from_the_toolbar_over_the_text_formats_the_words_of_a_new_box() {
    let mut w = box_open();
    type_text(&mut w, "word");
    press(&mut w, "ribbon.Home.Bold");
    w.rest();
    assert!(editing(&w), "the box stays open after the ribbon's Bold");
    assert!(shape_ids(&w).is_empty());
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    let caret = w.state().edited_text_caret_rect(2).expect("the box is drawn");
    right_click(&mut w, caret.center());
    assert!(strip(&w).is_some(), "the toolbar over the text opens on a new box");
    assert!(!live(&w, "MiniBringForward") && !live(&w, "MiniSendBackward"), "there is no shape to move yet");
    press(&mut w, "ribbon.mini.Italic");
    w.rest();
    assert!(editing(&w), "the box stays open after the toolbar's Italic");
    assert!(shape_ids(&w).is_empty());
    escape(&mut w);
    if editing(&w) {
        escape(&mut w);
    }
    let id = only_shape(&w);
    let look = run_of(&w, id, 0, 4).look;
    assert!(look.bold && look.italic, "{look:?}");
    assert!(!next_shape(&mut w)["bold"].as_bool().unwrap() && !next_shape(&mut w)["italic"].as_bool().unwrap());
    assert_eq!(w.state().ui_panics(), 0);
}

/// An empty box keeps the format for what is typed and shows it pressed.
#[test]
fn an_empty_box_keeps_the_format_for_what_is_typed_and_shows_it_pressed() {
    let mut w = box_open();
    let revision = w.state().session().revision();
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w), "the empty box stays open");
    assert_eq!(w.state().session().revision(), revision, "nothing is sent");
    assert!(shape_ids(&w).is_empty());
    assert_eq!(pressed(&w, Press::Bold), Pressed::On, "the button is pressed in");
    type_text(&mut w, "abc");
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    escape(&mut w);
    let id = only_shape(&w);
    assert!(run_of(&w, id, 0, 3).look.bold, "what was typed is bold");
    assert_eq!(next_shape(&mut w)["bold"], false);
}

/// A second press takes the format off again.
#[test]
fn a_second_press_takes_the_format_off_again() {
    let mut w = box_open();
    type_text(&mut w, "word");
    key(&mut w, Key::B, ctrl());
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w));
    assert_eq!(pressed(&w, Press::Bold), Pressed::Off);
    escape(&mut w);
    let id = only_shape(&w);
    assert!(!run_of(&w, id, 0, 4).look.bold);
    assert_eq!(next_shape(&mut w)["bold"], false);
}

/// With letters selected in the box, those alone take the format; a second press takes it off them, and the letters typed after them go on from them.
#[test]
fn a_word_selected_in_the_middle_takes_the_format_alone() {
    let mut w = box_open();
    type_text(&mut w, "one two three");
    move_left(&mut w, 6);
    select_back(&mut w, 3);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w));
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "the letters stay selected");
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    key(&mut w, Key::I, ctrl());
    key(&mut w, Key::I, ctrl());
    escape(&mut w);
    let id = only_shape(&w);
    assert!(run_of(&w, id, 4, 7).look.bold, "\"two\" is bold");
    assert!(!run_of(&w, id, 0, 3).look.bold && !run_of(&w, id, 8, 13).look.bold, "the other words are not");
    assert!(!run_of(&w, id, 4, 7).look.italic, "a second press took italic off");
}

/// Size, the step keys, color, font, italic, underline, strikethrough, superscript and case all stay with the box, and the controls show them.
#[test]
fn size_color_font_and_the_other_letter_formats_stay_with_the_box_and_show_in_the_controls() {
    let mut w = box_open();
    type_text(&mut w, "abc");
    run_command(&mut w, "format.text", json!({"size": 18}));
    assert_eq!(w.state().size_mix(), Mix::One(18_000), "the Font Size box shows the box's size");
    key(&mut w, Key::Period, ctrl_shift());
    assert_eq!(w.state().size_mix(), Mix::One(20_000), "the step after 18");
    press(&mut w, "ribbon.Home.FontSizeDecrease");
    w.rest();
    assert_eq!(w.state().size_mix(), Mix::One(18_000), "the ribbon's step down");
    run_command(&mut w, "format.text", json!({"color": "#FF0000"}));
    assert_eq!(w.state().text_colour_mix(), Mix::One(Rgb(255, 0, 0)));
    run_command(&mut w, "format.text", json!({"font": "DejaVu Sans"}));
    assert_eq!(w.state().font_mix(), Mix::One(Some("DejaVu Sans".to_owned())));
    key(&mut w, Key::I, ctrl());
    key(&mut w, Key::U, ctrl());
    run_command(&mut w, "format.toggle", json!({"what": "strike"}));
    run_command(&mut w, "format.text", json!({"position": "superscript"}));
    run_command(&mut w, "format.toggle", json!({"what": "all_caps"}));
    assert!(editing(&w), "every press left the box open");
    assert!(shape_ids(&w).is_empty(), "and nothing was made");
    assert_eq!(pressed(&w, Press::Italic), Pressed::On);
    assert_eq!(pressed(&w, Press::Underline), Pressed::On);
    assert_eq!(pressed(&w, Press::Strike), Pressed::On);
    assert_eq!(pressed(&w, Press::AllCaps), Pressed::On);
    escape(&mut w);
    let id = only_shape(&w);
    let look = run_of(&w, id, 0, 3).look;
    assert_eq!((look.size, look.color), (18.0, Rgb(255, 0, 0)));
    assert_eq!(look.font.as_deref(), Some("DejaVu Sans"));
    assert!(look.italic && look.underline && look.strike, "{look:?}");
    let doc = w.state().session().document().unwrap();
    assert_eq!(text_settings(doc, page_id(&w), &[id], None).unwrap()[0].position, Position::Superscript);
    assert!((next_shape(&mut w)["size"].as_f64().unwrap() - 12.0).abs() < 1.0e-3, "the next shapes keep theirs");
}

/// Align Left with the caret in the second paragraph moves both paragraphs, and bullets go to both.
#[test]
fn align_left_with_the_caret_in_the_second_paragraph_moves_both_paragraphs() {
    let mut w = edit_window(WIDE);
    turn_off(&mut w);
    let mut w = box_in(w, "tool.text");
    type_text(&mut w, "one");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "two");
    key(&mut w, Key::L, ctrl_shift());
    assert!(editing(&w));
    assert_eq!(pressed(&w, Press::Left), Pressed::On);
    run_command(&mut w, "format.toggle", json!({"what": "bullets"}));
    escape(&mut w);
    let id = only_shape(&w);
    for (from, to) in [(0, 3), (4, 7)] {
        let look = run_of(&w, id, from, to).look;
        assert_eq!(look.align, Align::Left, "characters {from} to {to}");
        assert_eq!(look.bullet, 1, "characters {from} to {to}");
    }
    assert_eq!(next_shape(&mut w)["align"], "center");
}

/// Increase Indent counts each time it is pressed, and a later size over an earlier one of letters selected wins over all the text.
#[test]
fn each_press_of_the_indent_counts_and_a_later_format_of_all_the_text_goes_over_one_of_letters() {
    let mut w = box_open();
    type_text(&mut w, "word");
    select_back(&mut w, 2);
    run_command(&mut w, "format.text", json!({"size": 24}));
    assert!(editing(&w), "the box stays open");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    for _ in 0..2 {
        run_command(&mut w, "format.text", json!({"indent": "increase"}));
    }
    run_command(&mut w, "format.text", json!({"size": 18}));
    escape(&mut w);
    let id = only_shape(&w);
    let look = run_of(&w, id, 0, 4);
    assert!(!look.mixed.size, "the size given to all the text is every letter's");
    assert!((look.look.size - 18.0).abs() < 1.0e-9 && (look.look.ind_left - 0.5).abs() < 1.0e-9, "{:?}", look.look);
}

/// The Text dialog: OK formats the box and leaves it open; Cancel writes nothing.
#[test]
fn the_text_dialog_formats_the_new_box_on_ok_and_writes_nothing_on_cancel() {
    let mut w = box_open();
    type_text(&mut w, "word");
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    assert!(editing(&w), "the dialog leaves the box open");
    press(&mut w, "textdialog.bold");
    w.rest();
    press(&mut w, "textdialog.cancel");
    w.rest();
    assert!(editing(&w), "Cancel leaves the box open");
    assert_eq!(pressed(&w, Press::Bold), Pressed::Off, "and changes nothing");
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    press(&mut w, "textdialog.bold");
    w.rest();
    press(&mut w, "textdialog.ok");
    w.rest();
    assert!(w.state().window_state()["textDialog"].is_null(), "OK closes the dialog");
    assert!(editing(&w), "and leaves the box open");
    assert!(shape_ids(&w).is_empty(), "with nothing made");
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    press(&mut w, "textdialog.ok");
    w.rest();
    assert_eq!(pressed(&w, Press::Bold), Pressed::On, "an OK with nothing changed changes nothing");
    escape(&mut w);
    let id = only_shape(&w);
    assert!(run_of(&w, id, 0, 4).look.bold);
    assert_eq!(next_shape(&mut w)["bold"], false);
}

/// A vertical text box takes the formats as a horizontal one does.
#[test]
fn a_vertical_box_takes_the_formats_too() {
    let mut w = box_of("tool.vertical_text");
    type_text(&mut w, "ab");
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w));
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    escape(&mut w);
    let id = only_shape(&w);
    let look = run_of(&w, id, 0, 2).look;
    assert!(look.bold && look.vertical, "{look:?}");
}

/// One Undo takes the box away with its formats.
#[test]
fn one_undo_takes_the_box_away_with_its_formats() {
    let mut w = box_open();
    type_text(&mut w, "word");
    key(&mut w, Key::B, ctrl());
    run_command(&mut w, "format.text", json!({"align": "left", "size": 20}));
    escape(&mut w);
    only_shape(&w);
    run_command(&mut w, "edit.undo", json!({}));
    assert!(shape_ids(&w).is_empty(), "the box and its formats were one step");
}

/// Bold and Escape with nothing typed leave the page as it was: no shape, no step, and the next shapes keep their format.
#[test]
fn an_empty_box_with_bold_and_escape_leaves_nothing_and_no_step() {
    let mut w = box_open();
    let (revision, steps) = (w.state().session().revision(), undo_len(&w));
    key(&mut w, Key::B, ctrl());
    escape(&mut w);
    assert!(!editing(&w));
    assert!(shape_ids(&w).is_empty());
    assert_eq!((w.state().session().revision(), undo_len(&w)), (revision, steps));
    assert!(!w.state().is_dirty());
    assert_eq!(next_shape(&mut w)["bold"], false, "the format went with the box");
}

/// A program's `format.*` with a new box open formats the box and answers as for a shape's text; a value it cannot take is refused and keeps the box, and a
/// format of the shape is refused too: there is no shape yet, and the next shapes are not the box.
#[test]
fn a_program_formats_a_new_box_as_a_persons_press_does() {
    let mut w = box_open();
    type_text(&mut w, "word");
    let answer = w.state_mut().execute("format.toggle", &json!({"what": "bold"})).unwrap();
    assert_eq!(answer["editingText"], true, "{answer}");
    assert!(w.state_mut().execute("format.text", &json!({"size": 5000})).is_err(), "a size past the most is refused");
    let fill = next_shape(&mut w)["fill"].clone();
    let refused = w.state_mut().execute("format.shape", &json!({"fill": "#FF0000"})).expect_err("no shape yet");
    assert!(refused.to_string().contains("not made yet"), "{refused}");
    assert!(editing(&w), "the box is open still");
    assert_eq!(next_shape(&mut w)["fill"], fill, "the next shapes keep their fill");
    w.rest();
    escape(&mut w);
    let id = only_shape(&w);
    let look = run_of(&w, id, 0, 4).look;
    assert!(look.bold && (look.size - 12.0).abs() < 1.0e-3, "the refused size was not taken: {look:?}");
}

/// With no text open and nothing selected, a format is for the next shapes, as before.
#[test]
fn with_nothing_open_bold_is_for_the_next_shapes() {
    let mut w = edit_window(WIDE);
    key(&mut w, Key::B, ctrl());
    assert_eq!(next_shape(&mut w)["bold"], true);
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    let drawn = draw_a_rectangle(&mut w);
    assert!(run_of(&w, drawn, 0, 1).look.bold);
}

// ---- an empty shape ------------------------------------------------------------------------------------------------------------------------

/// An empty rectangle keeps Bold for what is typed, and the button is pressed in.
#[test]
fn an_empty_rectangle_keeps_bold_for_what_is_typed() {
    let (mut w, id) = empty_shape_open();
    key(&mut w, Key::B, ctrl());
    assert!(editing(&w));
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    type_text(&mut w, "abc");
    assert_eq!(pressed(&w, Press::Bold), Pressed::On);
    escape(&mut w);
    assert!(run_of(&w, id, 0, 3).look.bold);
}

/// Bold and Escape on an empty rectangle keep it bold, as one step named Bold; what is typed later is bold.
#[test]
fn bold_and_escape_on_an_empty_rectangle_are_one_step_named_bold() {
    let (mut w, id) = empty_shape_open();
    let steps = undo_len(&w);
    key(&mut w, Key::B, ctrl());
    escape(&mut w);
    assert_eq!(undo_len(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Bold"));
    w.state_mut().select(&[id]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "later");
    escape(&mut w);
    assert!(run_of(&w, id, 0, 5).look.bold);
}

/// Align Left from the ribbon on an open text with nothing selected moves every paragraph, as one step named Align Left.
#[test]
fn align_left_on_a_shapes_open_text_moves_both_paragraphs_as_a_step_named_align_left() {
    let (mut w, id) = empty_shape_open();
    turn_off(&mut w);
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(editing(&w), "the command ended the text, and F2 opened it again");
    type_text(&mut w, "one");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "two");
    key(&mut w, Key::L, ctrl_shift());
    assert_eq!(next_undo(&w).as_deref(), Some("Align Left"));
    escape(&mut w);
    for (from, to) in [(0, 3), (4, 7)] {
        assert_eq!(run_of(&w, id, from, to).look.align, Align::Left, "characters {from} to {to}");
    }
}

/// Size, Increase Font Size, color, font, italic and underline on an empty rectangle do as Bold does.
#[test]
fn size_color_font_italic_and_underline_on_an_empty_rectangle_wait_for_what_is_typed() {
    let (mut w, id) = empty_shape_open();
    key(&mut w, Key::Period, ctrl_shift());
    run_command(&mut w, "format.text", json!({"color": "#FF0000", "font": "DejaVu Sans"}));
    key(&mut w, Key::I, ctrl());
    key(&mut w, Key::U, ctrl());
    w.input_mut().events.push(Event::Text("xy".to_owned()));
    w.step();
    w.rest();
    escape(&mut w);
    let look = run_of(&w, id, 0, 2).look;
    assert_eq!((look.size, look.color), (14.0, Rgb(255, 0, 0)));
    assert_eq!(look.font.as_deref(), Some("DejaVu Sans"));
    assert!(look.italic && look.underline, "{look:?}");
}
