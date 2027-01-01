//! A stand-in whose fill is dark is saved with the same `fillColor` as it came with; a fill a person sets later is written instead.

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, named, number, opened};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, save, style_of};
use crate::run;
use crate::support::native_common::Dir;

const NAME: &str = "mxgraph.signs.step";

/// The model id of the only named shape of `session`.
fn only_id(session: &Session) -> u32 {
    let doc = session.document().expect("a document");
    named(doc).first().expect("the stand-in").id
}

/// Whether the opened stand-in is drawn with a fill.
fn filled(session: &Session) -> bool {
    let doc = session.document().expect("a document");
    number(named(doc).first().expect("the stand-in"), "FillPattern") != 0.0
}

fn opening(style: &str) -> (Session, Dir) {
    let cells = lab("a", style, "", 40.0, 40.0, 100.0, 60.0);
    let (session, dir, _) = opened("dark.drawio", &file_of(&cells));
    (session, dir)
}

#[test]
fn a_dark_stand_in_is_saved_with_its_original_fill_colour() {
    for (style, colour) in [
        (format!("shape={NAME};fillColor=#000000;strokeColor=#000000;"), "#000000"),
        (format!("shape={NAME};fillColor=#404040;"), "#404040"),
        (format!("shape={NAME};fillColor=strokeColor;"), "#000000"),
    ] {
        let (session, _dir) = opening(&style);
        assert!(!filled(&session), "{style}: opened without its fill");
        let doc: &Document = session.document().expect("a document");
        let (xml, _) = save(doc);
        let id = format!("s{}", only_id(&session));
        assert_eq!(key_of(&xml, &id, "fillColor").as_deref(), Some(colour), "{style}: {}", style_of(&xml, &id));
    }
}

/// The reader gave this one a line that the style does not have: the save takes it away again.
#[test]
fn a_dark_stand_in_with_no_line_is_saved_with_no_line() {
    let (session, _dir) = opening(&format!("shape={NAME};fillColor=#000000;strokeColor=none;"));
    assert!(!filled(&session), "opened without its fill");
    let doc = session.document().expect("a document");
    let (xml, _) = save(doc);
    let name = format!("s{}", only_id(&session));
    let written = (key_of(&xml, &name, "fillColor"), key_of(&xml, &name, "strokeColor"));
    assert_eq!(written, (Some("#000000".to_owned()), Some("none".to_owned())), "{}", style_of(&xml, &name));
}

#[test]
fn a_fill_a_person_sets_on_a_dark_stand_in_is_written() {
    let (mut session, _dir) = opening(&format!("shape={NAME};fillColor=#000000;strokeColor=#000000;"));
    assert!(!filled(&session), "opened without its fill");
    let id = only_id(&session);
    run(&mut session, "shape.format", json!({"ids": [id], "fill": "#ff0000"}));
    let doc = session.document().expect("a document");
    let (xml, _) = save(doc);
    let name = format!("s{id}");
    assert_eq!(key_of(&xml, &name, "fillColor").as_deref(), Some("#FF0000"), "{}", style_of(&xml, &name));
}
