//! Formatted words pasted while shapes are selected keep their look: each line of the reading of pasted words once.

use diacraft_doc::{Document, Owner, TextPart};
use diacraft_engine::external::Kind;
use diacraft_engine::{ClipboardOffer, Received, Session};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, shown_words as words};
use crate::io::clipboard::external_command::read_of;
use crate::{blank_session, check_session, run, snapshot};

/// Rich text of the words `Red bold`, bold and red.
const RICH: &[u8] = br"{\rtf1\ansi{\colortbl;\red255\green0\blue0;}\pard\plain\b\cf1 Red bold}";
const WORDS: &str = "Red bold";

/// Gives `s` what another program copied as `kind` and pastes it with `selected` selected.
fn paste(s: &mut Session, kind: Kind, bytes: &[u8], selected: &[u32]) -> Json {
    let content = read_of(kind, bytes);
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).expect("the words are read"), Received::External);
    run(s, "edit.paste_external", json!({"page": 1, "selected": selected}))
}

fn count(s: &Session) -> usize {
    doc(s).page(1).unwrap().shapes.len()
}

/// The drawing and how many steps Undo has: what a paste that is no step leaves as it was. A whole snapshot holds the journal too, which takes every command.
fn held(s: &Session) -> (Option<Document>, usize) {
    let now = snapshot(s);
    (now.document, now.undo_steps)
}

/// Whether every character of shape `id` is bold, and whether every one is red.
#[track_caller]
fn assert_look(s: &mut Session, id: u32, bold: bool, red: bool) {
    let end = words(s, id).chars().count();
    let seen = run(s, "shape.formatting", json!({"ids": [id], "start": 0, "end": end}))["shapes"][0].clone();
    assert_eq!((&seen["bold"], seen["color"] == json!("#ff0000")), (&json!(bold), red), "{id}: {seen}");
}

#[test]
fn red_bold_words_go_into_a_rectangle_with_their_color_and_bold() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Alpha"}));
    let before = snapshot(&s);
    let answer = paste(&mut s, Kind::Rtf, RICH, &[a]);
    assert_eq!((answer["ids"].clone(), answer["created"].clone()), (json!([a]), json!(0)), "{answer}");
    assert_eq!(words(&s, a), WORDS);
    assert_look(&mut s, a, true, true);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo step takes the words and their formats back");
}

#[test]
fn two_rectangles_both_say_the_words_in_their_look_in_one_step() {
    let mut s = blank_session();
    let both = [drop_shape(&mut s, "rectangle", 3.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0)];
    let before = snapshot(&s);
    let answer = paste(&mut s, Kind::Rtf, RICH, &both);
    assert_eq!(answer["ids"], json!(both), "{answer}");
    for id in both {
        assert_eq!(words(&s, id), WORDS);
        assert_look(&mut s, id, true, true);
    }
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
}

#[test]
fn a_connector_says_the_words_in_their_look() {
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0));
    let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    paste(&mut s, Kind::Rtf, RICH, &[link]);
    assert_eq!(words(&s, link), WORDS);
    assert_look(&mut s, link, true, true);
}

#[test]
fn a_drawn_line_says_the_words_in_their_look() {
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 6.0], [6.0, 6.0]]})));
    paste(&mut s, Kind::Rtf, RICH, &[line]);
    assert_eq!(words(&s, line), WORDS);
    assert_look(&mut s, line, true, true);
}

#[test]
fn a_group_takes_the_words_itself_and_its_member_keeps_its_own() {
    let mut s = blank_session();
    let (back, front) = (drop_shape(&mut s, "rectangle", 2.0, 2.0), drop_shape(&mut s, "rectangle", 3.0, 2.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [back, front]})));
    run(&mut s, "shape.set_text", json!({"id": front, "text": "Part"}));
    paste(&mut s, Kind::Rtf, RICH, &[group]);
    assert_eq!((words(&s, group), words(&s, front)), (WORDS.to_owned(), "Part".to_owned()));
    assert_look(&mut s, group, true, true);
    assert_look(&mut s, front, false, false);
}

#[test]
fn a_shape_with_a_locked_text_keeps_its_words_and_no_new_shape_comes() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Alpha"}));
    run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "LockTextEdit", "formula": "1"}));
    let (before, shapes) = (snapshot(&s), count(&s));
    s.receive_clipboard(ClipboardOffer::External(&read_of(Kind::Rtf, RICH))).expect("the words are read");
    let refused = s.execute("edit.paste_external", &json!({"page": 1, "selected": [a]})).unwrap_err().to_string();
    assert!(refused.contains("locked"), "{refused}");
    assert_eq!((snapshot(&s).document, count(&s), words(&s, a)), (before.document, shapes, "Alpha".to_owned()));
}

#[test]
fn a_shape_with_locked_formatting_takes_the_words_alone() {
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 3.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0));
    run(&mut s, "sheet.set_cell", json!({"id": a, "page": 1, "cell": "LockFormat", "formula": "1"}));
    paste(&mut s, Kind::Rtf, RICH, &[a, b]);
    assert_eq!((words(&s, a), words(&s, b)), (WORDS.to_owned(), WORDS.to_owned()));
    assert_look(&mut s, a, false, false);
    assert_look(&mut s, b, true, true);
}

#[test]
fn unformatted_text_gives_the_words_alone() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    paste(&mut s, Kind::Text, WORDS.as_bytes(), &[a]);
    assert_eq!(words(&s, a), WORDS);
    assert_look(&mut s, a, false, false);
}

#[test]
fn words_shown_already_in_their_look_are_no_step_and_another_look_alone_is_one() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": WORDS}));
    let before = snapshot(&s);
    // The same words, plain until now: the formats alone differ.
    paste(&mut s, Kind::Rtf, RICH, &[a]);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "the formats alone are a step");
    assert_look(&mut s, a, true, true);
    let shown = held(&s);
    paste(&mut s, Kind::Rtf, RICH, &[a]);
    assert_eq!(held(&s), shown, "nothing differs: no step");
    // Plain words that every shape shows change nothing either, and take no format away.
    paste(&mut s, Kind::Text, WORDS.as_bytes(), &[a]);
    assert_eq!(held(&s), shown);
}

/// Makes shape `id` say [`WORDS`] partly through a field: `Red` is what a field shows, ` bold` is typed.
fn say_through_a_field(s: &mut Session, id: u32) {
    run(s, "shape.set_text", json!({"id": id, "text": " bold"}));
    run(s, "text.insert_field", json!({"id": id, "category": "custom", "formula": "\"Red\"", "at": 0}));
    assert_eq!(words(s, id), WORDS);
    assert!(holds_a_field(s, id));
}

fn holds_a_field(s: &Session, id: u32) -> bool {
    let at = doc(s).find_shape(Owner::Page(1), id).expect("the shape");
    doc(s).shape(&at).and_then(|shape| shape.text.as_ref()).is_some_and(|text| text.parts.iter().any(|part| matches!(part, TextPart::Fld { .. })))
}

#[test]
fn a_shape_that_shows_the_words_through_a_field_takes_formatted_words_as_characters() {
    let mut s = blank_session();
    let both = [drop_shape(&mut s, "rectangle", 3.0, 3.0), drop_shape(&mut s, "rectangle", 6.0, 3.0)];
    let [field, empty] = both;
    say_through_a_field(&mut s, field);
    let before = snapshot(&s);
    let answer = paste(&mut s, Kind::Rtf, RICH, &both);
    assert_eq!(answer["ids"], json!(both), "{answer}");
    for id in both {
        assert_eq!(words(&s, id), WORDS);
        assert_look(&mut s, id, true, true);
        assert!(!holds_a_field(&s, id), "{id}: the words are characters");
    }
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert!(holds_a_field(&s, field), "one Undo gives the field back");
    assert_eq!((snapshot(&s).document, words(&s, empty)), (before.document, String::new()));
}

#[test]
fn plain_words_that_a_field_shows_already_change_nothing() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    say_through_a_field(&mut s, a);
    let before = held(&s);
    paste(&mut s, Kind::Text, WORDS.as_bytes(), &[a]);
    assert_eq!(held(&s), before);
    assert!(holds_a_field(&s, a));
}
