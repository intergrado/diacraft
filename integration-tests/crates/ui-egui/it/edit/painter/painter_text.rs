//! The Format Painter inside an open text (`docs/commands/format.md`): the text stays open, and the look of the characters selected goes to the words dragged over, clicked or
//! selected with the keyboard. The pointer and the keys are given to the window as a person's would be, and what is checked is the drawing, the box and the window state.

use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{RangeLook, Rgb, TextSettings, look_of_range, text_settings};
use egui::{Event, Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::{click_at, edit_window, hold, key, type_text};
use crate::support::{Rest, Window, button, click, move_to, run_command};
use crate::window::mini_toolbar::mini_toolbar::{closed, two_rectangles, undo_len};

pub(crate) const WIDE: [f32; 2] = [1280.0, 900.0];

/// Frames of 1/60 s well past the time a second click could follow a first (0.5 s).
pub(crate) const SETTLE: usize = 40;

/// The words of the text of the shape, `two` bold, italic and red.
pub(crate) const WORDS: &str = "One two three";

pub(crate) const RED: Rgb = Rgb(255, 0, 0);

const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: true };

pub(crate) fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// The look of the characters `from..to` of the shape's text as the drawing has it.
pub(crate) fn range(w: &Window, id: u32, from: usize, to: usize) -> RangeLook {
    look_of_range(w.state().session().document().unwrap(), page_id(w), &[id], from, to).unwrap()
}

/// The transparency, scale and spacing at character `at`.
pub(crate) fn settings(w: &Window, id: u32, at: usize) -> TextSettings {
    text_settings(w.state().session().document().unwrap(), page_id(w), &[id], Some(at)).unwrap().remove(0)
}

/// The bold, italic and color of the characters `from..to`.
pub(crate) fn style(w: &Window, id: u32, from: usize, to: usize) -> (bool, bool, Rgb) {
    let range = range(w, id, from, to);
    (range.look.bold, range.look.italic, range.look.color)
}

pub(crate) fn painter(w: &Window) -> Value {
    w.state().window_state()["formatPainter"].clone()
}

pub(crate) fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

pub(crate) fn frames(w: &mut Window, count: usize) {
    for _ in 0..count {
        w.step();
    }
}

/// The screen point in front of character `index` of the open text.
pub(crate) fn spot(w: &Window, index: usize) -> Pos2 {
    w.state().edited_text_caret_rect(index).expect("the box is drawn").center()
}

/// The screen point in the middle of the character `index` of the open text.
pub(crate) fn inside(w: &Window, index: usize) -> Pos2 {
    spot(w, index).lerp(spot(w, index + 1), 0.5)
}

/// Presses in front of character `from`, drags to character `to` and releases there, a time after any click before, then lets the window act.
pub(crate) fn drag_words(w: &mut Window, from: usize, to: usize) {
    frames(w, SETTLE);
    let (a, b) = (spot(w, from), spot(w, to));
    for _ in 0..3 {
        move_to(w, a);
    }
    button(w, a, true);
    move_to(w, a.lerp(b, 0.5));
    move_to(w, b);
    button(w, b, false);
    frames(w, SETTLE);
    w.rest();
}

/// A click (or `count` clicks in a row) at `pos`, a time after any click before, then the time a further click could follow passes.
pub(crate) fn clicks(w: &mut Window, pos: Pos2, count: usize) {
    frames(w, SETTLE);
    for _ in 0..count {
        click(w, pos);
    }
    frames(w, SETTLE);
    w.rest();
}

/// Clicks the control called `name` of the last frame.
pub(crate) fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// A window with two rectangles; the first holds [`WORDS`] with `two` bold, italic and red.
pub(crate) fn words_window() -> (Window, u32, u32) {
    let mut w = edit_window(WIDE);
    let (a, b) = two_rectangles(&mut w);
    run_command(&mut w, "shape.set_text", json!({"id": a, "text": WORDS}));
    run_command(&mut w, "text.format", json!({"ids": [a], "start": 4, "end": 7, "bold": true, "italic": true, "color": "#ff0000"}));
    (w, a, b)
}

/// Opens the text of `shape` with F2 and lets the window rest.
pub(crate) fn open(w: &mut Window, shape: u32) {
    w.state_mut().select(&[shape]);
    w.rest();
    key(w, Key::F2, Modifiers::NONE);
    assert!(w.state().edited_text().is_some(), "the text is open");
}

/// [`words_window`] with the text of the first shape open and `two` selected by a drag.
pub(crate) fn two_selected() -> (Window, u32, u32) {
    let (mut w, a, b) = words_window();
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "\"two\" is selected");
    (w, a, b)
}

// ---- the rule ----------------------------------------------------------------------------------------------------------------------------------

#[test]
fn choosing_the_painter_over_an_open_text_leaves_the_text_open_with_its_words_selected() {
    let (mut w, a, _) = two_selected();
    let revision = w.state().session().revision();
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert_eq!(w.state().edited_text(), Some(WORDS), "the text stays open");
    assert_eq!(w.state().edited_text_selection(), Some((4, 7)), "and \"two\" selected");
    assert_eq!(w.state().edited_text_shape(), Some(a));
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    assert_eq!(painter(&w)["keep"], false);
    assert_eq!(painter(&w)["from"], a);
    assert_eq!(w.state().session().revision(), revision, "copying changes nothing");
}

#[test]
fn a_drag_over_a_word_paints_it_in_one_step_called_paste_format() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    drag_words(&mut w, 8, 13);
    assert_eq!(undo_len(&w), steps + 1, "one step");
    assert_eq!(last_step(&w).as_deref(), Some("Paste Format"));
    assert_eq!(style(&w, a, 8, 13), (true, true, RED), "\"three\" took the look of \"two\"");
    assert_eq!(style(&w, a, 4, 7), (true, true, RED), "the source keeps its look");
    let one = style(&w, a, 0, 4);
    assert!(!one.0 && !one.1 && one.2 != RED, "\"One\" is as it was: {one:?}");
    assert!(painter(&w).is_null(), "after one drag the painter is down");
    assert_eq!(w.state().edited_text_shape(), Some(a), "the text stays open");
    assert_eq!(w.state().edited_text_selection(), Some((8, 13)));
}

#[test]
fn escape_after_the_paint_closes_the_text_and_the_small_toolbar_and_a_second_escape_clears_the_selection() {
    let (mut w, a, _) = two_selected();
    frames(&mut w, SETTLE * 2);
    assert!(!closed(&w), "the small toolbar came by the selected words");
    hit(&mut w, "ribbon.mini.FormatPainter");
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    assert!(!closed(&w), "the small toolbar stays");
    drag_words(&mut w, 8, 13);
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
    assert!(!closed(&w), "and stays after the drag");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None, "the text is closed");
    assert!(closed(&w), "and the small toolbar");
    assert_eq!(w.state().selection(), [a], "the shape stays selected");
    assert!(painter(&w).is_null());
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().selection(), [] as [u32; 0], "a second Escape clears the selection");
}

#[test]
fn undo_and_redo_with_the_box_open_take_the_paint_back_and_give_it_again() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert!(!style(&w, a, 8, 13).0, "Ctrl+Z takes the paint back");
    assert_eq!(w.state().edited_text(), Some(WORDS), "with the text open");
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(style(&w, a, 8, 13), (true, true, RED), "Redo gives it again");
}

#[test]
fn undo_and_redo_after_the_box_is_left_take_the_paint_back_and_give_it_again() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None);
    assert_eq!(last_step(&w).as_deref(), Some("Paste Format"));
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!style(&w, a, 8, 13).0 && style(&w, a, 4, 7).0, "only the paint is taken back");
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
}

#[test]
fn words_typed_and_not_sent_yet_are_painted_and_left_as_two_steps() {
    let (mut w, a, _) = words_window();
    open(&mut w, a);
    key(&mut w, Key::End, Modifiers::COMMAND);
    type_text(&mut w, " four");
    let steps = undo_len(&w);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 14, 18);
    assert_eq!(w.state().edited_text(), Some("One two three four"), "nothing typed is lost");
    assert_eq!(undo_len(&w), steps + 2, "the words typed, then the paint");
    assert_eq!(last_step(&w).as_deref(), Some("Paste Format"));
    assert_eq!(style(&w, a, 14, 18), (true, true, RED));
}

// ---- clicks and keys ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_click_on_a_word_paints_it_and_a_click_on_white_space_paints_nothing() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    let space = inside(&w, 7);
    clicks(&mut w, space, 1);
    assert_eq!(undo_len(&w), steps, "nothing on white space");
    assert_eq!(painter(&w)["paints"], "words", "and the painter stays");
    let three = inside(&w, 10);
    clicks(&mut w, three, 1);
    assert_eq!(undo_len(&w), steps + 1);
    assert_eq!(style(&w, a, 8, 13), (true, true, RED), "the whole word under the pointer");
    assert!(!style(&w, a, 7, 8).0, "and not the space before it");
    assert!(painter(&w).is_null());
}

#[test]
fn a_click_past_the_end_of_the_text_paints_nothing() {
    let (mut w, _, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    let after = spot(&w, 13) + egui::vec2(12.0, 0.0);
    clicks(&mut w, after, 1);
    assert_eq!(undo_len(&w), steps);
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
}

#[test]
fn a_double_click_paints_the_word_it_selects_and_a_triple_click_the_line() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    let three = inside(&w, 10);
    clicks(&mut w, three, 2);
    assert_eq!(undo_len(&w), steps + 1, "one step, not one for each click");
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
    assert!(!style(&w, a, 0, 3).0, "the line was not painted");
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    let one = inside(&w, 1);
    clicks(&mut w, one, 3);
    assert_eq!(style(&w, a, 0, 13), (true, true, RED), "a triple click paints the whole line");
}

#[test]
fn shift_and_the_arrows_paint_what_is_selected_when_shift_is_let_go() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let steps = undo_len(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(w.state().edited_text_selection(), Some((8, 8)), "a caret before \"three\"");
    hold(&mut w, Modifiers::SHIFT);
    for _ in 0..5 {
        key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((8, 13)));
    assert_eq!(undo_len(&w), steps, "nothing while Shift is held");
    hold(&mut w, Modifiers::NONE);
    frames(&mut w, SETTLE);
    w.rest();
    assert_eq!(undo_len(&w), steps + 1);
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
    assert!(painter(&w).is_null());
}

#[test]
fn a_shift_click_that_extends_the_selection_paints_it() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    frames(&mut w, SETTLE);
    let end = spot(&w, 13);
    hold(&mut w, Modifiers::SHIFT);
    for _ in 0..3 {
        move_to(&mut w, end);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: end, button: egui::PointerButton::Primary, pressed, modifiers: Modifiers::SHIFT });
        w.step();
    }
    hold(&mut w, Modifiers::NONE);
    frames(&mut w, SETTLE);
    w.rest();
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
}

// ---- which painter is on ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_double_click_keeps_the_painter_on_for_word_after_word_until_escape_which_leaves_the_text_open() {
    let (mut w, a, _) = two_selected();
    let at = w.state().element("ribbon.Home.FormatPainter").unwrap().rect.center();
    click(&mut w, at);
    click(&mut w, at);
    w.rest();
    assert_eq!(painter(&w)["keep"], true, "{}", painter(&w));
    let one = inside(&w, 1);
    clicks(&mut w, one, 1);
    drag_words(&mut w, 8, 13);
    assert_eq!(style(&w, a, 0, 3), (true, true, RED));
    assert_eq!(style(&w, a, 8, 13), (true, true, RED));
    assert_eq!(painter(&w)["keep"], true, "the painter stays on");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(painter(&w).is_null(), "Escape puts it down first");
    assert_eq!(w.state().edited_text_shape(), Some(a), "and leaves the text open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().edited_text(), None, "the next closes it");
}

#[test]
fn escape_before_a_paint_puts_the_painter_down_and_leaves_the_text_open() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    let revision = w.state().session().revision();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(painter(&w).is_null());
    assert_eq!(w.state().edited_text_shape(), Some(a));
    drag_words(&mut w, 8, 13);
    assert_eq!(w.state().session().revision(), revision, "and a drag paints nothing");
}

#[test]
fn the_button_and_ctrl_shift_p_toggle_the_painter_with_the_text_open() {
    let (mut w, a, _) = words_window();
    open(&mut w, a);
    key(&mut w, Key::End, Modifiers::COMMAND);
    type_text(&mut w, " four");
    drag_words(&mut w, 4, 7);
    key(&mut w, Key::P, CTRL_SHIFT);
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    assert_eq!(w.state().edited_text(), Some("One two three four"), "the text is open with what was typed");
    key(&mut w, Key::P, CTRL_SHIFT);
    assert!(painter(&w).is_null(), "and Ctrl+Shift+P puts it down");
    assert_eq!(w.state().edited_text_shape(), Some(a));
}

#[test]
fn a_program_that_chooses_the_painter_over_an_open_text_gets_the_same_mode() {
    let (mut w, a, _) = two_selected();
    run_command(&mut w, "format.painter", json!({"on": true}));
    assert_eq!(painter(&w)["paints"], "words", "{}", painter(&w));
    assert_eq!(w.state().edited_text_shape(), Some(a));
    run_command(&mut w, "format.painter", json!({"on": false}));
    assert!(painter(&w).is_null());
    assert_eq!(w.state().edited_text_shape(), Some(a));
}

#[test]
fn the_state_says_a_painter_with_no_text_open_paints_shapes() {
    let (mut w, a, _) = words_window();
    w.state_mut().select(&[a]);
    w.rest();
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert_eq!(painter(&w)["paints"], "shape", "{}", painter(&w));
    assert_eq!(painter(&w)["from"], a);
}

// ---- what it copies -----------------------------------------------------------------------------------------------------------------------------

#[test]
fn with_mixed_characters_selected_the_look_of_the_first_counts() {
    let (mut w, a, _) = words_window();
    run_command(&mut w, "text.format", json!({"ids": [a], "start": 0, "end": 3, "underline": true}));
    open(&mut w, a);
    drag_words(&mut w, 1, 6);
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    let three = range(&w, a, 8, 13);
    assert!(three.look.underline && !three.look.bold, "the underline of \"One\", not the bold of \"two\": {three:?}");
}

#[test]
fn with_a_caret_the_run_before_it_gives_the_look() {
    let (mut w, a, _) = words_window();
    open(&mut w, a);
    frames(&mut w, SETTLE);
    let after_two = spot(&w, 7);
    clicks(&mut w, after_two, 1);
    assert_eq!(w.state().edited_text_selection(), Some((7, 7)), "a caret after \"two\"");
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 0, 3);
    assert_eq!(style(&w, a, 0, 3), (true, true, RED));
}

#[test]
fn every_letter_property_goes_with_the_words() {
    let (mut w, a, _) = words_window();
    let format = json!({"ids": [a], "start": 4, "end": 7, "font": "DejaVu Sans", "size": 14.0, "underline": false, "double_underline": true,
        "double_strike": true, "case": "all_caps", "position": "superscript", "transparency": 30.0, "scale": 150.0, "spacing": 2.0});
    run_command(&mut w, "text.format", format);
    run_command(&mut w, "text.format", json!({"ids": [a], "start": 8, "end": 13, "underline": true, "strike": true}));
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    let (source, painted) = (range(&w, a, 4, 7).look, range(&w, a, 8, 13).look);
    assert_eq!((painted.font.clone(), painted.size), (source.font.clone(), source.size));
    assert_eq!((painted.double_underline, painted.double_strike, painted.case, painted.position), (true, true, source.case, source.position));
    assert!(!painted.underline && !painted.strike, "a double line takes the place of the single one");
    let (source, painted) = (settings(&w, a, 5), settings(&w, a, 10));
    assert_eq!((painted.transparency, painted.scale, painted.spacing), (source.transparency, source.scale, source.spacing));
}

#[test]
fn a_source_with_no_line_takes_the_lines_of_the_target_away() {
    let (mut w, a, _) = words_window();
    run_command(&mut w, "text.format", json!({"ids": [a], "start": 8, "end": 13, "underline": true, "strike": true, "bold": true}));
    open(&mut w, a);
    drag_words(&mut w, 0, 3);
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    let three = range(&w, a, 8, 13).look;
    assert!(!three.bold && !three.underline && !three.strike, "{three:?}");
}

#[test]
fn the_paragraphs_and_the_block_stay_as_they_were() {
    let (mut w, a, _) = words_window();
    run_command(&mut w, "shape.set_text", json!({"id": a, "text": "One two\nthree four"}));
    run_command(&mut w, "text.format", json!({"ids": [a], "start": 4, "end": 7, "bold": true}));
    let second = json!({"ids": [a], "start": 8, "end": 18, "align": "right", "bullet": 1, "ind_left": 0.2});
    run_command(&mut w, "text.format", second);
    run_command(&mut w, "text.format", json!({"ids": [a], "margin_left": 0.1, "valign": "bottom"}));
    let block = |w: &Window| (settings(w, a, 8).ind_left, settings(w, a, 8).margins);
    let before = block(&w);
    assert!(before.0 > 0.0 && before.1[0] > 0.0, "an indent and a margin to keep: {before:?}");
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    let painted = range(&w, a, 8, 13).look;
    assert!(painted.bold, "the word is painted");
    assert_eq!((format!("{:?}", painted.align), painted.bullet), ("Right".to_owned(), 1), "its paragraph keeps its alignment and bullet");
    let first = range(&w, a, 0, 3).look;
    assert_eq!((format!("{:?}", first.align), first.bullet), ("Center".to_owned(), 0), "the source's paragraph is as it was");
    assert_eq!(format!("{:?}", painted.valign), "Bottom", "and the block");
    assert_eq!(block(&w), before, "and its indent and the block's margins");
}

// ---- refusals ------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn words_of_a_shape_with_its_format_locked_are_refused_in_the_words_of_the_text_format() {
    let (mut w, a, _) = two_selected();
    let page = page_id(&w);
    run_command(&mut w, "sheet.set_cell", json!({"id": a, "page": page, "cell": "LockFormat", "formula": "1"}));
    let expected = w.state_mut().execute("text.format", &json!({"ids": [a], "start": 8, "end": 13, "bold": true})).unwrap_err().to_string();
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    let revision = w.state().session().revision();
    drag_words(&mut w, 8, 13);
    assert_eq!(w.state().session().revision(), revision, "nothing is painted");
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(!said.is_empty(), "the status bar says why");
    assert!(expected.contains(said.trim_end_matches('.')), "{said:?} is not {expected:?}");
    assert_eq!(w.state().edited_text_shape(), Some(a), "the text stays open");
}

// ---- the pointer ---------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_pointer_over_the_open_text_shows_what_it_shows_on_the_page_in_the_painter_mode() {
    let (mut w, _, _) = two_selected();
    let over = inside(&w, 10);
    for _ in 0..3 {
        move_to(&mut w, over);
    }
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Text, "a text's pointer without the painter");
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert!(w.state().edited_text().is_some(), "the text stays open");
    for _ in 0..3 {
        move_to(&mut w, over);
    }
    assert_eq!(w.output().platform_output.cursor_icon, egui::CursorIcon::Copy);
}

// ---- a press outside the text --------------------------------------------------------------------------------------------------------------------

#[test]
fn a_press_on_another_shape_ends_the_text_and_paints_it_with_the_look_of_the_shape_that_held_it() {
    let (mut w, a, b) = words_window();
    run_command(&mut w, "shape.format", json!({"ids": [a], "fill": "#00ff00"}));
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    click_at(&mut w, 7.0, 5.0);
    assert_eq!(w.state().edited_text(), None, "the text ended");
    let look = |id| diacraft_engine::formatting::look_of(w.state().session().document().unwrap(), page_id(&w), &[id]).unwrap().remove(0);
    assert_eq!(look(b).fill, look(a).fill, "the other shape took the fill");
    assert_eq!(look(b).fill, Some(Rgb(0, 255, 0)));
    assert!(painter(&w).is_null());
}

#[test]
fn a_shape_on_another_page_with_the_same_id_takes_the_look_in_one_paste_format_step() {
    let (mut w, a, _) = words_window();
    run_command(&mut w, "shape.format", json!({"ids": [a], "fill": "#00ff00"}));
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    assert_eq!(painter(&w)["paints"], "words");
    let made = w.state_mut().execute("page.add", &json!({"name": "Second"})).unwrap();
    let second = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "page.select", json!({"id": second}));
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": second, "x": 5.0, "y": 5.0})).unwrap();
    let target = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    assert_eq!(target, a, "the second page counts its shapes from 1 as the first does");
    w.rest();
    let steps = undo_len(&w);
    click_at(&mut w, 5.0, 5.0);
    assert_eq!(undo_len(&w), steps + 1, "one step, Paste Format");
    assert_eq!(last_step(&w).as_deref(), Some("Paste Format"));
    let look = diacraft_engine::formatting::look_of(w.state().session().document().unwrap(), second, &[target]).unwrap().remove(0);
    assert_eq!(look.fill, Some(Rgb(0, 255, 0)), "the shape on the other page took the fill");
    assert!(painter(&w).is_null(), "after one paint the painter is down");
}

#[test]
fn a_press_on_bare_page_ends_the_text_and_leaves_the_painter_on_for_shapes() {
    let (mut w, a, b) = words_window();
    run_command(&mut w, "shape.format", json!({"ids": [a], "fill": "#00ff00"}));
    open(&mut w, a);
    drag_words(&mut w, 4, 7);
    hit(&mut w, "ribbon.Home.FormatPainter");
    click_at(&mut w, 9.5, 2.0);
    assert_eq!(w.state().edited_text(), None);
    assert!(!painter(&w).is_null(), "still on: a press on a shape would paint it");
    click_at(&mut w, 7.0, 5.0);
    let look = diacraft_engine::formatting::look_of(w.state().session().document().unwrap(), page_id(&w), &[b]).unwrap().remove(0);
    assert_eq!(look.fill, Some(Rgb(0, 255, 0)));
}

// ---- files ---------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn painted_words_stay_painted_when_saved_as_vsdx_and_odg_and_opened_again() {
    let (mut w, a, _) = two_selected();
    hit(&mut w, "ribbon.Home.FormatPainter");
    drag_words(&mut w, 8, 13);
    key(&mut w, Key::Escape, Modifiers::NONE);
    let expected = range(&w, a, 8, 13).look;
    let dir = crate::support::TempDir::new("painter-words");
    for name in ["words.vsdx", "words.odg"] {
        let path = dir.file(name);
        w.state_mut().execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
        let mut again = Session::new();
        again.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
        let doc = again.document().unwrap();
        let page = doc.pages.get(0).unwrap();
        let shape = page.shapes.iter().find(|shape| shown_text_view(doc, page.id, shape.id).is_some_and(|view| view.chars == WORDS));
        let shape = shape.expect("the shape with the words");
        let painted = look_of_range(doc, page.id, &[shape.id], 8, 13).unwrap();
        assert!(!painted.mixed.bold && !painted.mixed.italic && !painted.mixed.color, "{name}: {painted:?}");
        assert_eq!((painted.look.bold, painted.look.italic, painted.look.color), (expected.bold, expected.italic, expected.color), "{name}");
        let plain = look_of_range(doc, page.id, &[shape.id], 0, 3).unwrap().look;
        assert!(!plain.bold && !plain.italic, "{name}: the rest is as it was");
    }
}
