//! Words typed at several places in one edit: every run and every field between them stays where it is, in the picture while typing and in the drawing after it, and the whole
//! edit is one step. The keys, the pastes and an input method's events are given to egui as a person's would be.

use std::fmt::Write as _;

use diacraft_engine::Session;
use diacraft_engine::doc::Document;
use diacraft_engine::draw::shown_text_view;
use diacraft_engine::formatting::{Direction, editor_paragraphs, look_of_range};
use diacraft_proof::{Load, Sources};
use diacraft_ui_egui::work;
use egui::{Event, ImeEvent, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{click_at, edit_window_on, key, type_text};
use crate::edit::words::bidi_text::text_rtl_edit::with_script_faces;
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

/// The page of every drawing here.
const PAGE: u32 = 1;

/// The `ID` a command's answer names.
fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A drawing with a box that says `text` in one row, the characters of each range of `bold` bold. → the box.
pub(crate) fn boxed(text: &str, bold: &[(usize, usize)]) -> (Session, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let id = id_of(&s.execute("text.box", &json!({"page": PAGE, "x": 5.0, "y": 5.0, "width": 8.0, "height": 1.0, "text": text})).unwrap());
    embolden(&mut s, id, bold);
    (s, id)
}

fn embolden(s: &mut Session, id: u32, ranges: &[(usize, usize)]) {
    for (start, end) in ranges {
        s.execute("text.format", &json!({"ids": [id], "page": PAGE, "start": start, "end": end, "bold": true})).unwrap();
    }
}

/// A drawing with a box that says `Page 1 of 5`, where 1 is a field.
pub(crate) fn page_one_of_five() -> (Session, u32) {
    let (mut s, id) = boxed("Page  of 5", &[]);
    s.execute("text.insert_field", &json!({"id": id, "page": PAGE, "category": "page", "field": "page_number", "at": 5})).unwrap();
    assert_eq!(label(s.document().unwrap(), id), "Page {1} of 5");
    (s, id)
}

/// The text of shape `id` as a person sees it: its characters, the bold ones between stars, and the result of each field between braces where it stands.
fn label(doc: &Document, id: u32) -> String {
    let view = shown_text_view(doc, PAGE, id).unwrap();
    let (mut out, mut bold) = (String::new(), false);
    let mut fields = view.fields.iter().peekable();
    for (at, letter) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|field| field.at <= at) {
            write!(out, "{{{}}}", field.text).unwrap();
        }
        let now = look_of_range(doc, PAGE, &[id], at, at + 1).unwrap().look.bold;
        if now != bold {
            out.push('*');
            bold = now;
        }
        out.push(letter);
    }
    if bold {
        out.push('*');
    }
    for field in fields {
        write!(out, "{{{}}}", field.text).unwrap();
    }
    out
}

/// What the picture of the open editor is drawn from, as [`label`] says it.
pub(crate) fn picture(w: &Window) -> String {
    let (doc, id) = w.state().edited_text_drawing().expect("the editor has been drawn");
    label(&doc, id)
}

/// The label of shape `id` in the drawing itself.
pub(crate) fn drawing(w: &Window, id: u32) -> String {
    label(w.state().session().document().unwrap(), id)
}

/// A window on `session` with the text of shape `id` open.
pub(crate) fn open((session, id): (Session, u32)) -> (Window, u32) {
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    edit(&mut w, id);
    (w, id)
}

pub(crate) fn edit(w: &mut Window, id: u32) {
    run_command(w, "window.editText", json!({"id": id}));
    assert_eq!(w.state().edited_text_shape(), Some(id), "the text is open");
}

/// Ends the edit with Escape.
pub(crate) fn close(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
    assert!(w.state().edited_text().is_none(), "the edit has ended");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Puts the cursor before character `at`.
pub(crate) fn put_caret(w: &mut Window, at: usize) {
    key(w, Key::Home, ctrl());
    for _ in 0..at {
        key(w, Key::ArrowRight, Modifiers::NONE);
    }
    assert_eq!(w.state().edited_text_selection(), Some((at, at)));
}

/// Selects the characters `from..to`.
pub(crate) fn select_chars(w: &mut Window, from: usize, to: usize) {
    put_caret(w, from);
    for _ in from..to {
        key(w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((from, to)));
}

/// Types `text` before the first letter.
fn type_first(w: &mut Window, text: &str) {
    key(w, Key::Home, ctrl());
    type_text(w, text);
}

/// Types `text` behind the last letter.
pub(crate) fn type_last(w: &mut Window, text: &str) {
    key(w, Key::End, ctrl());
    type_text(w, text);
}

/// One frame with `events`, and then the frames the window asks for.
pub(crate) fn send(w: &mut Window, events: impl IntoIterator<Item = Event>) {
    w.input_mut().events.extend(events);
    w.step();
    w.rest();
}

pub(crate) fn pressed(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

/// The letters an input method shows while it composes.
pub(crate) fn composing(w: &mut Window, text: &str) {
    send(w, [Event::Ime(ImeEvent::Preedit { text: text.to_owned(), active_range_chars: None })]);
}

/// The letters an input method gives in the end.
pub(crate) fn composed(w: &mut Window, text: &str) {
    send(w, [Event::Ime(ImeEvent::Commit(text.to_owned()))]);
}

/// Frames for more than the second in which the box joins changes into one step of its own Undo.
pub(crate) fn wait_a_moment(w: &mut Window) {
    for _ in 0..80 {
        w.step();
    }
}

pub(crate) fn undo_steps(w: &Window) -> usize {
    w.state().session().history().expect("a drawing").undo_len()
}

/// The last command the window sent.
pub(crate) fn last_command(w: &Window) -> (String, Value) {
    w.state().session().journal().last().expect("a command").clone()
}

// ---- what stands between the places ------------------------------------------------------------------------------------------------------

#[test]
fn a_word_before_and_a_word_behind_leave_the_field_between_them() {
    let (mut w, id) = open(page_one_of_five());
    type_first(&mut w, "Top: ");
    type_last(&mut w, " now");
    assert_eq!(picture(&w), "Top: Page {1} of 5 now", "in the picture while typing");
    close(&mut w);
    assert_eq!(drawing(&w, id), "Top: Page {1} of 5 now", "after Escape");
}

#[test]
fn a_word_before_and_a_word_behind_leave_the_bold_run_bold() {
    let (mut w, id) = open(boxed("big bold words", &[(4, 8)]));
    type_first(&mut w, "So ");
    type_last(&mut w, "!");
    assert_eq!(picture(&w), "So big *bold* words!", "in the picture while typing");
    close(&mut w);
    assert_eq!(drawing(&w, id), "So big *bold* words!", "after Escape");
}

/// The place of a letter among letters like it is the cursor's, and not the end of them.
#[test]
fn a_letter_typed_or_taken_among_letters_like_it_is_the_one_at_the_cursor() {
    let (mut w, id) = open(boxed("aaaa", &[(2, 4)]));
    key(&mut w, Key::Home, ctrl());
    w.input_mut().events.push(Event::Text("a".to_owned()));
    w.step();
    assert_eq!(picture(&w), "aaa*aa*", "in the very frame of the key");
    close(&mut w);
    assert_eq!(drawing(&w, id), "aaa*aa*");
    edit(&mut w, id);
    key(&mut w, Key::Home, ctrl());
    key(&mut w, Key::Delete, Modifiers::NONE);
    close(&mut w);
    assert_eq!(drawing(&w, id), "aa*aa*", "the first letter went, and no bold one");
}

#[test]
fn a_word_taken_out_and_one_put_in_leave_the_run_between_them() {
    let (mut w, id) = open(boxed("one two four five", &[(8, 12)]));
    select_chars(&mut w, 4, 8);
    key(&mut w, Key::Delete, Modifiers::NONE);
    type_last(&mut w, "!");
    assert_eq!(picture(&w), "one *four* five!");
    close(&mut w);
    assert_eq!(drawing(&w, id), "one *four* five!");
}

/// A word of the spelling menu, a paste and typed letters, each at a place of its own.
#[test]
fn a_word_of_the_spelling_menu_a_paste_and_typed_letters_leave_the_run_between_them() {
    let tag = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", b"6\nthe\ncat\ndog\na\nthis\nis\n").unwrap();
    let (mut w, id) = open(boxed("teh cat is a dog", &[(4, 7)]));
    let marks = w.state().edited_text_marks();
    let at = marks.iter().find(|(word, _)| word == "teh").unwrap_or_else(|| panic!("`teh` is not marked: {marks:?}")).1.center();
    right_click(&mut w, at);
    let row = w.state().element("menu.spelling.suggestion.0").expect("a suggestion").rect.center();
    click(&mut w, row);
    w.rest();
    assert_eq!(w.state().edited_text(), Some("the cat is a dog"));
    put_caret(&mut w, 13);
    send(&mut w, [Event::Paste("this ".to_owned())]);
    type_last(&mut w, " a");
    assert_eq!(picture(&w), "the *cat* is a this dog a");
    close(&mut w);
    assert_eq!(drawing(&w, id), "the *cat* is a this dog a");
}

/// What a slow machine gives the window in one frame is followed key by key.
#[test]
fn letters_typed_at_two_places_within_one_frame_leave_the_field_between_them() {
    let (mut w, id) = open(page_one_of_five());
    let keys = [pressed(Key::Home, ctrl()), Event::Text("A ".to_owned()), pressed(Key::End, ctrl()), Event::Text("!".to_owned())];
    send(&mut w, keys);
    assert_eq!(picture(&w), "A Page {1} of 5!");
    close(&mut w);
    assert_eq!(drawing(&w, id), "A Page {1} of 5!");
}

// ---- the box's own Undo ------------------------------------------------------------------------------------------------------------------

#[test]
fn undo_and_redo_in_the_box_over_both_places_give_the_drawing_of_no_undo() {
    let (mut w, id) = open(boxed("big bold words", &[(4, 8)]));
    type_first(&mut w, "So ");
    type_last(&mut w, "!");
    for _ in 0..5 {
        if w.state().edited_text() != Some("big bold words") {
            key(&mut w, Key::Z, ctrl());
        }
    }
    assert_eq!(picture(&w), "big *bold* words", "back to the text as it was");
    for _ in 0..5 {
        if w.state().edited_text() != Some("So big bold words!") {
            key(&mut w, Key::Y, ctrl());
        }
    }
    assert_eq!(picture(&w), "So big *bold* words!", "and forth again");
    close(&mut w);
    assert_eq!(drawing(&w, id), "So big *bold* words!");
}

#[test]
fn a_letter_typed_after_an_undo_in_the_box_leaves_the_runs() {
    let (mut w, id) = open(boxed("big bold words", &[(4, 8)]));
    wait_a_moment(&mut w);
    type_first(&mut w, "So ");
    wait_a_moment(&mut w);
    type_last(&mut w, "!");
    key(&mut w, Key::Z, ctrl());
    assert_eq!(w.state().edited_text(), Some("So big bold words"), "one step back");
    type_last(&mut w, "?");
    assert_eq!(picture(&w), "So big *bold* words?");
    close(&mut w);
    assert_eq!(drawing(&w, id), "So big *bold* words?");
}

// ---- an input method ---------------------------------------------------------------------------------------------------------------------

#[test]
fn text_an_input_method_composes_at_two_places_leaves_the_run_between_them() {
    let (mut w, id) = open(boxed("big bold words", &[(4, 8)]));
    put_caret(&mut w, 4);
    for text in ["n", "ne", "new"] {
        composing(&mut w, text);
        assert_eq!(picture(&w), format!("big {text}*bold* words"), "while it is composed");
    }
    composed(&mut w, "new ");
    assert_eq!(picture(&w), "big new *bold* words");
    // A composition that is given up leaves nothing.
    key(&mut w, Key::End, ctrl());
    composing(&mut w, "x");
    composing(&mut w, "xy");
    assert_eq!(picture(&w), "big new *bold* wordsxy");
    composing(&mut w, "");
    assert_eq!(picture(&w), "big new *bold* words");
    composing(&mut w, "s");
    composed(&mut w, "!");
    assert_eq!(picture(&w), "big new *bold* words!");
    close(&mut w);
    assert_eq!(drawing(&w, id), "big new *bold* words!");
}

// ---- what is sent ------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_places_go_in_one_step_and_one_undo_gives_the_old_drawing() {
    let (mut w, id) = open(page_one_of_five());
    let steps = undo_steps(&w);
    type_first(&mut w, "Top: ");
    type_last(&mut w, " now");
    assert_eq!(undo_steps(&w), steps, "nothing is sent while the box is open");
    close(&mut w);
    let edits = json!([{"start": 0, "end": 0, "text": "Top: "}, {"start": 10, "end": 10, "text": " now"}]);
    assert_eq!(last_command(&w), ("shape.set_text".to_owned(), json!({"id": id, "page": PAGE, "edits": edits})));
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(w.state().session().history().and_then(|h| h.next_undo_label()), Some("Set Text"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(drawing(&w, id), "Page {1} of 5");
}

#[test]
fn one_changed_place_goes_as_one_range_and_none_sends_nothing() {
    let (mut w, id) = open(boxed("big bold words", &[(4, 8)]));
    type_last(&mut w, "!");
    close(&mut w);
    let sent = last_command(&w);
    assert_eq!(sent, ("shape.set_text".to_owned(), json!({"id": id, "page": PAGE, "start": 14, "end": 14, "text": "!"})));
    // Letters taken out and typed again are the letters that were there.
    let steps = undo_steps(&w);
    edit(&mut w, id);
    select_chars(&mut w, 6, 11);
    let kept = "ld wo";
    key(&mut w, Key::Backspace, Modifiers::NONE);
    type_text(&mut w, kept);
    close(&mut w);
    assert_eq!((undo_steps(&w), drawing(&w, id).as_str()), (steps, "big *bold* words!"));
}

/// The command takes 256 places at most. Past that all from the first to the last goes as one: the letters are right.
#[test]
fn letters_typed_at_three_hundred_places_are_all_there_in_one_step() {
    let text = "a.".repeat(300);
    let (mut w, id) = open(boxed(&text, &[(400, 402)]));
    let steps = undo_steps(&w);
    key(&mut w, Key::Home, ctrl());
    for place in 0..300 {
        w.input_mut().events.extend([
            pressed(Key::ArrowRight, Modifiers::NONE),
            Event::Text("x".to_owned()),
            pressed(Key::ArrowRight, Modifiers::NONE),
        ]);
        w.step();
        if place == 249 {
            let bold = picture(&w).split('*').nth(1).map(str::to_owned);
            assert_eq!(bold.as_deref(), Some("ax."), "250 places leave the run");
        }
    }
    w.rest();
    close(&mut w);
    let stored = shown_text_view(w.state().session().document().unwrap(), PAGE, id).unwrap().chars;
    assert_eq!(stored, "ax.".repeat(300));
    assert_eq!(undo_steps(&w), steps + 1);
}

/// What a key costs does not grow with the places changed, and a frame that types nothing looks at no letter.
#[test]
fn a_key_in_a_long_text_looks_at_each_letter_a_few_times() {
    let text = "the cat sat on the mat\n".repeat(900);
    let letters = text.chars().count();
    let (mut w, _) = open(boxed(&text, &[(4, 7)]));
    type_first(&mut w, "A");
    key(&mut w, Key::End, ctrl());
    work::reset();
    w.input_mut().events.push(Event::Text("B".to_owned()));
    w.step();
    let seen = work::work().typed_letters_seen;
    assert!(seen > 0, "the letters are counted");
    assert!(seen <= 6 * (letters + 2), "{seen} looks at a text of {letters} letters");
    work::reset();
    w.step();
    assert_eq!(work::work().typed_letters_seen, 0, "a frame that types nothing");
}

// ---- every kind of text ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_right_to_left_paragraph_keeps_its_run_and_every_paragraph_its_direction() {
    let (mut session, id) = boxed("one\n\u{5D0}\u{5D1} \u{5D2}\u{5D3}", &[(7, 9)]);
    session.execute("text.format", &json!({"ids": [id], "page": PAGE, "start": 4, "end": 9, "direction": "rtl"})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    with_script_faces(&mut w);
    edit(&mut w, id);
    type_first(&mut w, "x");
    type_last(&mut w, "\u{5D4}");
    let expected = "xone\n\u{5D0}\u{5D1} *\u{5D2}\u{5D3}\u{5D4}*";
    let directions =
        |doc: &Document, id: u32| -> Vec<Direction> { editor_paragraphs(doc, PAGE, id, None).unwrap().iter().map(|p| p.direction).collect() };
    let (doc, shape) = w.state().edited_text_drawing().unwrap();
    assert_eq!((label(&doc, shape).as_str(), directions(&doc, shape)), (expected, vec![Direction::LeftToRight, Direction::RightToLeft]));
    close(&mut w);
    let doc = w.state().session().document().unwrap();
    assert_eq!((label(doc, id).as_str(), directions(doc, id)), (expected, vec![Direction::LeftToRight, Direction::RightToLeft]));
}

#[test]
fn a_new_text_box_is_made_with_the_words_of_every_place_in_one_step() {
    let mut w = edit_window_on(diacraft_testkit::fixtures::landscape_session(), [1280.0, 900.0]);
    let steps = undo_steps(&w);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 4.0);
    type_text(&mut w, "words");
    type_first(&mut w, "My ");
    type_last(&mut w, "!");
    assert_eq!(picture(&w), "My words!");
    close(&mut w);
    let (command, params) = last_command(&w);
    assert_eq!((command.as_str(), &params["text"], params.get("formats")), ("text.box", &json!("My words!"), None));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn a_members_text_and_a_connectors_label_keep_the_run_between_two_places() {
    let (mut session, member) = boxed("big bold words", &[(4, 8)]);
    let other = id_of(&session.execute("shape.drop", &json!({"master": "rectangle", "page": PAGE, "x": 5.0, "y": 2.0})).unwrap());
    session.execute("shape.group", &json!({"ids": [member, other], "page": PAGE})).unwrap();
    let line = json!({"from": {"x": 2.0, "y": 7.0}, "to": {"x": 9.0, "y": 7.0}, "page": PAGE});
    let connector = id_of(&session.execute("connector.add", &line).unwrap());
    session.execute("shape.set_text", &json!({"id": connector, "page": PAGE, "text": "big bold words"})).unwrap();
    embolden(&mut session, connector, &[(4, 8)]);
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    for id in [member, connector] {
        edit(&mut w, id);
        type_first(&mut w, "So ");
        type_last(&mut w, "!");
        assert_eq!(picture(&w), "So big *bold* words!", "shape {id}");
        close(&mut w);
        assert_eq!(drawing(&w, id), "So big *bold* words!", "shape {id}");
    }
}
