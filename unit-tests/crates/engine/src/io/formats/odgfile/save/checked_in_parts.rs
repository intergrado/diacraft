//! **A save checks its file in the memory that it has left**: the whole file where that holds a second drawing, the file in parts where it does not, and not at all where it does not hold the largest
//! shape of the file. The save is made each time, and says when its file was not checked.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, Text, TextPart};
use serde_json::{Value, json};

use super::second_save::{Dir, OUTLINES, outline};
use crate::Session;
use crate::check::seams::with_tamper;
use crate::odgfile::member_places::{PLANTS, with_master};
use crate::tally::io::set_memory_override;

/// The room of a save that is not short of it.
const AMPLE: u64 = 1 << 30;

/// How a save checked its file.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Check {
    Whole,
    InParts,
    /// Not at all, for the reason said.
    No(String),
}

/// A session with a new drawing of `shapes`.
fn session(shapes: impl IntoIterator<Item = Shape>) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        shapes.into_iter().for_each(|shape| page.shapes.push(Arc::new(shape)));
        Ok(())
    })
    .unwrap();
    s
}

/// Runs the save `command` in `room` bytes of memory, all that a save may have for `None`: how it checked its file, and the classes it says differ. `None` for a save that is refused.
fn save(s: &mut Session, room: Option<u64>, command: &str, params: &Value) -> Option<(Check, Value)> {
    // (A check of the whole file asks for the change that a test makes to the drawing read back, and one in parts does not: it has no drawing.)
    let whole = Rc::new(Cell::new(false));
    let seen = Rc::clone(&whole);
    set_memory_override(room);
    let said = with_tamper(move |_| seen.set(true), || s.execute(command, params));
    set_memory_override(None);
    let checked = said.ok()?["checked"].clone();
    let how = match checked["done"].as_bool() {
        Some(true) if whole.get() => Check::Whole,
        Some(true) => Check::InParts,
        _ => Check::No(checked["reason"].as_str().unwrap_or_else(|| panic!("a save that says why it was not checked: {checked}")).to_owned()),
    };
    Some((how, checked["classes"].clone()))
}

/// How the saves that `save_in` makes check their files, in less and less room until one is refused, each way once. A check says the same whichever way it was made.
fn ways(mut save_in: impl FnMut(Option<u64>) -> Option<(Check, Value)>) -> Vec<Check> {
    let (first, classes) = save_in(Some(AMPLE)).expect("a save that has room for all is made");
    let mut ways = vec![first];
    let mut room = AMPLE / 8;
    while let Some((way, found)) = save_in(Some(room)) {
        if !matches!(way, Check::No(_)) {
            assert_eq!(found, classes, "in {room} bytes");
        }
        if ways.last() != Some(&way) {
            ways.push(way);
        }
        room = room / 4 * 3;
    }
    ways
}

/// Only a save that has no room for the largest shape is left unchecked, and each with less room after it.
#[track_caller]
fn assert_whole_then_in_parts(ways: &[Check]) {
    let [Check::Whole, Check::InParts, unchecked @ ..] = ways else { panic!("{ways:?}") };
    assert!(unchecked.iter().all(|way| matches!(way, Check::No(_))), "{ways:?}");
}

#[test]
fn the_first_save_of_a_drawing_that_fits_once_and_not_twice_is_checked_in_parts() {
    let dir = Dir::new();
    let params = json!({ "path": dir.path() });
    assert_whole_then_in_parts(&ways(|room| save(&mut session((1..=OUTLINES).map(outline)), room, "file.save_as", &params)));
}

#[test]
fn a_save_into_the_file_of_a_drawing_that_fits_once_and_not_twice_is_checked_in_parts() {
    let dir = Dir::new();
    session((1..=OUTLINES).map(outline)).execute("file.save_as", &json!({ "path": dir.path() })).unwrap();
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": dir.path() })).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let mut turn = 0;
    assert_whole_then_in_parts(&ways(|room| {
        turn += 1;
        s.execute("shape.move", &json!({ "page": page, "ids": [turn * 9], "dx": 0.25, "dy": 0.5, "snap": false })).unwrap();
        save(&mut s, room, "file.save", &json!({}))
    }));
}

/// A drawing of one shape whose text has very many paragraphs, which take far more room to read than to write: in less and less room its file is checked, until the save is made and says that it is not.
#[test]
fn a_shape_that_has_no_room_leaves_the_file_unchecked_and_the_save_says_why() {
    let dir = Dir::new();
    let params = json!({ "path": dir.path() });
    let mut shape = outline(1);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("a\n".repeat(10_000)))], ..Text::default() }));
    // (By halves, and not to the byte: a file says when it was saved, so its length, and with it the room that is left for the check, is not the same in two saves.)
    let mut room = AMPLE;
    let why = loop {
        let _ = std::fs::remove_file(dir.path());
        match save(&mut session([shape.clone()]), Some(room), "file.save_as", &params) {
            Some((Check::No(why), _)) => break why,
            Some(_) => room /= 2,
            None => panic!("a save in {room} bytes is refused, and every one in more room was checked"),
        }
    };
    assert!(room < AMPLE, "with room for all the file is checked: {why}");
    assert!(why.starts_with("there was not enough room or memory to read the file back ("), "{why}");
    let mut again = Session::isolated();
    again.execute("file.open", &json!({ "path": dir.path() })).expect("the file was written");
    assert_eq!(again.document().unwrap().pages.get(0).unwrap().shapes.len(), 1);
}

/// **Four hundred plants of the crop with the most outline points**, a drawing of which the memory of a save holds one and not two, are saved and checked, and saved again and checked once a plant was
/// moved.
#[test]
#[ignore = "minutes, and gigabytes of memory: for a release build, alone, in a shell under `ulimit -v 3000000`"]
fn four_hundred_dense_plants_are_saved_and_checked_and_again_after_a_move() {
    let dir = Dir::new();
    let (mut s, master) = with_master("Curly Endive");
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let mut last = Value::Null;
    for k in 0..400 {
        let place = json!({ "stencil": PLANTS, "master": master, "page": page, "x": 1 + k % 20, "y": 1 + k / 20 });
        last = s.execute("shape.drop", &place).unwrap()["id"].clone();
    }
    for (command, params) in [("file.save_as", json!({ "path": dir.path() })), ("file.save", json!({}))] {
        let started = std::time::Instant::now();
        let (way, classes) = save(&mut s, None, command, &params).unwrap_or_else(|| panic!("{command} is refused"));
        println!("{command}: {way:?} in {:.1} s, {classes}", started.elapsed().as_secs_f64());
        assert!(!matches!(way, Check::No(_)), "{command}: {way:?}");
        s.execute("shape.move", &json!({ "page": page, "ids": [last], "dx": 0.5, "dy": 0.0 })).unwrap();
    }
}
