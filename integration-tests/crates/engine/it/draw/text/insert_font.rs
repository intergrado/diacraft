//! `text.insert {to, font}` through `Session::execute`: the characters from `at` up to `to` are replaced, and the face goes to the cell each new
//! character reads and to no other text, in one undo step.

use diacraft_doc::{Document, Owner, ShapeRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_text_view;
use diacraft_fonts::script::{FontSlot, slot_of};
use serde_json::{Value as Json, json};

use crate::draw::protect::move_lock::lock;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, check_session, run, snapshot};

/// One character of a shape's text: the row of the `Character` section it is in, and the face it is drawn in, from the cell its script reads.
#[derive(Debug, PartialEq)]
struct Drawn {
    c: char,
    run: u32,
    face: Option<String>,
    /// The face of its `Font` cell, which a letter of an East Asian or a complex script does not read.
    latin: Option<String>,
}

/// A rectangle that reads `text`, all of it in the face One.
fn in_face_one(s: &mut Session, text: &str) -> u32 {
    let id = drop_shape(s, "rectangle", 3.0, 3.0);
    run(s, "shape.set_text", json!({"id": id, "text": text}));
    run(s, "text.format", json!({"ids": [id], "font": "One"}));
    id
}

fn refused(s: &mut Session, params: &Json) -> String {
    s.execute("text.insert", params).expect_err("refused").to_string()
}

fn shape_at(d: &Document, id: u32) -> ShapeRef {
    let page = d.pages.get(0).expect("a page").id;
    d.find_shape(Owner::Page(page), id).expect("the shape")
}

fn drawn(d: &Document, id: u32) -> Vec<Drawn> {
    let at = shape_at(d, id);
    let parts = d.shape(&at).expect("the shape").text.as_ref().expect("a text").parts.clone();
    diacraft_render::with_face_reader(d, |reader| {
        let mut run = 0;
        let mut out = Vec::new();
        for part in &parts {
            match part {
                TextPart::Cp(ix) => run = *ix,
                TextPart::Chars(chars) => out.extend(chars.chars().map(|c| Drawn {
                    c,
                    run,
                    face: reader.slot_font(&at, run, slot_of(c)),
                    latin: reader.slot_font(&at, run, FontSlot::Latin),
                })),
                _ => {}
            }
        }
        out
    })
}

fn words(d: &Document, id: u32) -> String {
    drawn(d, id).iter().map(|one| one.c).collect()
}

fn faces(d: &Document, id: u32) -> Vec<Option<String>> {
    drawn(d, id).into_iter().map(|one| one.face).collect()
}

fn named(faces: &[&str]) -> Vec<Option<String>> {
    faces.iter().map(|face| Some((*face).to_owned())).collect()
}

fn rows(d: &Document, id: u32) -> usize {
    let mut runs: Vec<u32> = drawn(d, id).iter().map(|one| one.run).collect();
    runs.dedup();
    runs.len()
}

fn steps(s: &Session) -> usize {
    s.history().expect("a history").undo_len()
}

fn in_table(d: &Document, name: &str) -> bool {
    d.fonts.iter().any(|f| &*f.name_u == name)
}

#[test]
fn a_character_put_in_with_a_face_takes_it_alone_in_one_step() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    let (before, was) = (steps(&s), drawn(doc(&s), id));
    let answer = run(&mut s, "text.insert", json!({"id": id, "text": "\u{e9}", "font": "Two", "at": 1}));
    assert_eq!(answer, json!({"page": 1, "id": id}));
    assert_eq!(words(doc(&s), id), "a\u{e9}b");
    assert_eq!(faces(doc(&s), id), named(&["One", "Two", "One"]));
    assert!(in_table(doc(&s), "Two"));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Insert text"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawn(doc(&s), id), was);
    assert!(!in_table(doc(&s), "Two"), "the undo takes the face out of the table too");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_east_asian_and_an_arabic_letter_take_the_face_in_their_own_cells() {
    for letter in ["\u{4e2d}", "\u{634}"] {
        let mut s = blank_session();
        let id = in_face_one(&mut s, "ab");
        run(&mut s, "text.insert", json!({"id": id, "text": letter, "font": "Two", "at": 1}));
        let got = drawn(doc(&s), id);
        assert_eq!(faces(doc(&s), id), named(&["One", "Two", "One"]), "{letter}");
        assert_eq!(got[1].latin.as_deref(), Some("One"), "{letter}: `Font` is not written");
    }
}

#[test]
fn a_face_the_text_has_already_writes_no_cell() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    run(&mut s, "text.insert", json!({"id": id, "text": "\u{e9}", "font": "One", "at": 1}));
    assert_eq!((words(doc(&s), id), rows(doc(&s), id)), ("a\u{e9}b".to_owned(), 1));
    run(&mut s, "text.insert", json!({"id": id, "text": "\u{4e2d}", "font": "Two", "at": 1}));
    let cells = rows(doc(&s), id);
    // The next letter joins the run of the one before it, which names Two for East Asian letters already.
    run(&mut s, "text.insert", json!({"id": id, "text": "\u{6587}", "font": "two", "at": 2}));
    assert_eq!(rows(doc(&s), id), cells);
    assert_eq!(faces(doc(&s), id), named(&["One", "Two", "Two", "One", "One"]));
}

#[test]
fn a_text_of_three_scripts_gets_three_cells_on_three_runs() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    let before = steps(&s);
    run(&mut s, "text.insert", json!({"id": id, "text": "\u{e9}\u{4e2d}\u{634}", "font": "Two", "at": 1}));
    assert_eq!(faces(doc(&s), id), named(&["One", "Two", "Two", "Two", "One"]));
    let got = drawn(doc(&s), id);
    assert!(got[1].run != got[2].run && got[2].run != got[3].run && got[1].run != got[3].run, "{got:?}");
    assert_eq!([got[2].latin.as_deref(), got[3].latin.as_deref()], [Some("One"), Some("One")]);
    assert_eq!(steps(&s), before + 1);
}

#[test]
fn to_replaces_the_characters_from_at_up_to_it() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "abcde");
    run(&mut s, "text.format", json!({"ids": [id], "start": 2, "end": 4, "font": "Three"}));
    let (before, was) = (steps(&s), drawn(doc(&s), id));
    // `b`, `c` and `d`: two formats.
    run(&mut s, "text.insert", json!({"id": id, "text": "X", "at": 1, "to": 4}));
    assert_eq!(words(doc(&s), id), "aXe");
    assert_eq!(faces(doc(&s), id), named(&["One", "One", "One"]), "the new character joins the run of the first one replaced");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawn(doc(&s), id), was);
    run(&mut s, "text.insert", json!({"id": id, "text": "X", "font": "Two", "at": 1, "to": 4}));
    assert_eq!(faces(doc(&s), id), named(&["One", "Two", "One"]));
}

#[test]
fn a_replacement_keeps_a_field_as_shape_set_text_does() {
    let mut s = blank_session();
    let [by_insert, by_set] = [0, 1].map(|_| {
        let id = in_face_one(&mut s, "ab");
        run(&mut s, "text.insert_field", json!({"id": id, "category": "page", "field": "page_number", "at": 1}));
        id
    });
    run(&mut s, "text.insert", json!({"id": by_insert, "text": "X", "at": 0, "to": 2}));
    run(&mut s, "shape.set_text", json!({"id": by_set, "text": "X", "start": 0, "end": 2}));
    let view = |s: &Session, id| shown_text_view(doc(s), 1, id).expect("the shape");
    assert_eq!(view(&s, by_insert).chars, "X");
    assert_eq!(view(&s, by_insert), view(&s, by_set));
    assert_eq!(view(&s, by_insert).fields.len(), 1);
}

#[test]
fn a_locked_text_keeps_its_characters_from_a_replacement() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"text_edit": true}}));
    let was = snapshot(&s);
    // Characters put in and none taken away are the lock's to bar too.
    for params in [json!({"id": id, "text": "X", "at": 0, "to": 1}), json!({"id": id, "text": "X", "at": 1})] {
        let words = refused(&mut s, &params);
        assert!(words.contains("locked"), "{params}: {words}");
        assert_eq!(snapshot(&s), was, "{params}");
    }
    run(&mut s, "shape.protect", json!({"ids": [id], "locks": {"text_edit": false}}));
    run(&mut s, "text.insert", json!({"id": id, "text": "X", "at": 1}));
}

#[test]
fn a_shape_whose_format_is_locked_takes_no_face() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    lock(&mut s, id, "LockFormat", "1");
    let was = snapshot(&s);
    let words = refused(&mut s, &json!({"id": id, "text": "X", "at": 1, "font": "Two"}));
    assert!(!words.is_empty());
    assert_eq!(snapshot(&s), was);
    run(&mut s, "text.insert", json!({"id": id, "text": "X", "at": 1}));
}

#[test]
fn what_is_refused_is_said_in_words_and_changes_nothing() {
    let mut s = blank_session();
    let id = in_face_one(&mut s, "ab");
    let was = snapshot(&s);
    for (params, words_have) in [
        (json!({"id": id, "text": "x", "to": 1}), "`to` is given with `at`"),
        (json!({"id": id, "text": "x", "at": 2, "to": 1}), "`to` must not be before `at`"),
        (json!({"id": id, "text": "x", "at": 1, "to": 3}), "not within the text"),
        (json!({"id": id, "text": "x", "at": 1, "to": "2"}), "to"),
        (json!({"id": id, "text": "x", "font": "Tw\u{1}o"}), "`font`"),
        (json!({"id": id, "text": "x", "font": " "}), "`font`"),
        (json!({"id": id, "text": "x", "font": "a".repeat(300)}), "`font`"),
        (json!({"id": id, "text": "x", "font": 3}), "font"),
        (json!({"id": id, "text": "a\u{4e2d}".repeat(200), "font": "Two"}), "stretches"),
    ] {
        let words = refused(&mut s, &params);
        assert!(words.contains(words_have), "{params}: {words}");
    }
    assert_eq!(snapshot(&s), was);
}

#[test]
fn the_faces_stay_through_a_save_and_an_open_in_each_format() {
    for file in ["a.diacraft", "a.vsdx", "a.odg"] {
        let mut s = blank_session();
        let id = in_face_one(&mut s, "ab");
        run(&mut s, "text.insert", json!({"id": id, "text": "\u{e9}\u{4e2d}\u{634}", "font": "Two", "at": 1}));
        let want = faces(doc(&s), id);
        let dir = crate::stencil::store::stencil_open::Dir::new();
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let page = doc(&t).pages.get(0).expect("a page");
        let again =
            page.shapes.iter().map(|shape| shape.id).find(|shape| shown_text_view(doc(&t), page.id, *shape).is_some_and(|v| !v.chars.is_empty()));
        let again = again.unwrap_or_else(|| panic!("{file}: the text is there after a reopen"));
        assert_eq!(faces(doc(&t), again), want, "{file}");
    }
}
