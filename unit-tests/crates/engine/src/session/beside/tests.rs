//! What a rest lets go of, seen from inside the session: the caches of each of its documents, and nothing while an undo group is open.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::Session;
use crate::cmd::{self, CommandSpec};
use crate::error::Result;
use crate::test_support::add_side_master;

/// A session with a drawing, and a master window beside it.
fn session() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    assert_eq!(add_side_master(&mut s, "drawing", 7, "Master 7", Document::new_blank()).unwrap(), "master:1");
    s
}

/// Two shapes in the active document with a connector between them, and a third whose width reads the first's: an edit that fills every cache. → the first
fn filled(s: &mut Session) -> u32 {
    let mut ids = Vec::new();
    for (x, y) in [(2.0, 6.0), (7.0, 6.0), (4.5, 2.5)] {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
        ids.push(u32::try_from(made["id"].as_u64().unwrap()).unwrap());
    }
    s.execute("connector.add", &json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}})).unwrap();
    s.execute("sheet.set_cell", &json!({"id": ids[2], "cell": "Width", "formula": format!("=Sheet.{}!Width*0.75", ids[0])})).unwrap();
    s.execute("shape.move", &json!({"ids": [ids[0]], "dx": 0.25, "dy": 0.0})).unwrap();
    ids[0]
}

/// What the caches of the active document hold, and those of the parked ones: the readers of the cells and the routing scenes.
fn cached(s: &Session) -> (u64, u64) {
    let parked = s.side.parked_hold().checked_sub(s.side.parked_models()).unwrap();
    (s.calc_index.held_bytes() + s.route_scenes.held_bytes(), parked)
}

#[test]
fn a_rest_lets_go_of_the_caches_of_every_document() {
    let mut s = session();
    for id in ["master:1", "drawing"] {
        s.execute("document.activate", &json!({"document": id})).unwrap();
        filled(&mut s);
    }
    let (active, parked) = cached(&s);
    assert!(active > 0 && parked > 0 && s.kept_scenes() == 1, "the control: both documents keep something ({active}, {parked})");
    s.rest();
    assert_eq!(cached(&s), (0, 0));
    assert_eq!((s.kept_scenes(), s.page_index.held_bytes()), (0, 0));
    s.execute("document.activate", &json!({"document": "master:1"})).unwrap();
    assert_eq!(
        (cached(&s), s.kept_scenes(), s.page_index.held_bytes()),
        ((0, 0), 0, 0),
        "the parked document had empty caches put in place of its own"
    );
}

/// Rests between two edits of one undo group. → what the caches hold before and after
fn rest_in_a_group(s: &mut Session, _: &Value) -> Result<Value> {
    s.grouped("Two moves", |s| {
        let first = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}))?;
        let state = |s: &Session| json!([cached(s).0, s.kept_scenes(), s.page_index.held_bytes(), s.revision(), s.budget().held()]);
        let before = state(s);
        s.rest();
        let after = state(s);
        s.execute("shape.move", &json!({"ids": [first["id"]], "dx": 1.0, "dy": 0.0}))?;
        Ok(json!([before, after]))
    })
}

#[test]
fn a_rest_inside_an_undo_group_does_nothing() {
    let mut s = session();
    filled(&mut s);
    let steps = s.history().unwrap().undo_len();
    let spec = CommandSpec {
        id: "test.rest",
        label: "Test",
        menu: &[],
        shortcut: None,
        params: "none",
        enabled: cmd::always,
        run: rest_in_a_group,
        journal: true,
    };
    let said = s.run_spec(&spec, &json!({})).unwrap();
    assert!(said[0][0].as_u64().unwrap() > 0, "the control: something is kept inside the group: {said}");
    assert_eq!(said[0], said[1], "a rest inside a group");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "the group is one step");
}
