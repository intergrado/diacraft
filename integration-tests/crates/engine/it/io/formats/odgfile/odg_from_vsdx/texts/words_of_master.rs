//! **A group that shows the words of its master**: the markup of the drawing holds the words in a member of the group's own, and DiaCraft's data of that member says whose they are. The
//! file read again gives the group no text of its own, so it follows a later edit of its master.

use diacraft_doc::{Document, Shape};
use serde_json::json;

use super::super::{Trip, lines, text};
use super::words_away::{SQUARE, drawn};
use crate::run;
use crate::support::native_common::{Dir, pinned};
use crate::support::odg_build::part_of;

/// A drawing of two groups of a master with words. Neither says anything of them.
fn two_groups() -> Trip {
    Trip::of(&drawn(&lines(&SQUARE), "", ""))
}

fn shape(doc: &Document, id: u32) -> &Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap()
}

#[test]
fn a_group_with_its_masters_words_has_none_of_its_own_when_it_is_read_again() {
    let trip = two_groups();
    assert_eq!(trip.classes(), Vec::<String>::new(), "{}", trip.said["checked"]);
    let moved = trip.holds_after("shape.move", json!({ "page": 1, "ids": [1], "dx": 0.5, "dy": 0.25 }));
    for (what, doc) in [("the session", &trip.before), ("the file", &trip.after()), ("the file after a move", &moved)] {
        assert!(shape(doc, 1).text.is_none() && shape(doc, 3).text.is_none(), "{what}");
    }
    trip.saves_again();
}

/// The words of the master are edited after the drawing was closed and opened: both groups show the new ones, in the session and in the file of the next save.
#[test]
fn a_later_edit_of_the_master_reaches_the_groups_of_the_file() {
    let trip = two_groups();
    let mut s = trip.open();
    run(&mut s, "master.edit", json!({ "master": "With words" }));
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    run(&mut s, "shape.set_text", json!({ "id": group, "text": "other words" }));
    run(&mut s, "master.close", json!({ "update": true }));
    run(&mut s, "file.save", json!({}));
    let content = part_of(&trip.bytes(), "content.xml");
    assert_eq!((content.matches(">other words<").count(), content.matches(">made words<").count()), (2, 0), "{content}");
    let after = trip.after();
    assert!(shape(&after, 1).text.is_none() && shape(&after, 3).text.is_none(), "the groups still follow their master");
}

/// Words that another program put in the place of the master's are the group's own, the same words with a link in them too. So are the words of a
/// file that lost DiaCraft's document part, which has the link to the master.
#[test]
fn the_words_of_another_program_stand() {
    let trip = two_groups();
    let content = part_of(&trip.bytes(), "content.xml");
    let link = r#"><text:a xmlns:xlink="http://www.w3.org/1999/xlink" xlink:type="simple" xlink:href="https://example.org/">made words</text:a><"#;
    for (other, own) in [(">typed elsewhere<", "typed elsewhere"), (link, "made words")] {
        let edited = trip.with_part("content.xml", content.replacen(">made words<", other, 1));
        let mut words = [text(&edited, 1), text(&edited, 3)];
        words.sort();
        assert_eq!(words, ["", own], "one group has the words of the other program, and the other its master's");
    }
    let alone = trip.with_part("DiaCraft/document.xml", String::new());
    assert_eq!([text(&alone, 1), text(&alone, 3)], ["made words", "made words"], "no master gives the words");
}

/// A text annotation of BPMN is such a group. Its BPMN file is the same from the session and from the drawing read again.
#[test]
fn a_dropped_text_annotation_has_no_words_of_its_own_and_the_same_bpmn_file() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "shape.drop", json!({ "master": "bpmn.text-annotation", "page": 1, "x": 4, "y": 4 }));
    assert!(shape(s.document().unwrap(), 1).text.is_none(), "the session");
    run(&mut s, "file.save_as", json!({ "path": dir.path("note.odg") }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("session.bpmn") }));
    let mut again = pinned();
    run(&mut again, "file.open", json!({ "path": dir.path("note.odg") }));
    assert!(shape(again.document().unwrap(), 1).text.is_none(), "the file opened again");
    run(&mut again, "file.save_as", json!({ "path": dir.path("file.bpmn") }));
    let bpmn = |name: &str| String::from_utf8(dir.read(name)).unwrap();
    assert!(bpmn("file.bpmn").contains(">Text<"), "the note's words");
    assert_eq!(bpmn("file.bpmn"), bpmn("session.bpmn"));
}
