//! A flowchart with lanes in an `.odg` that an earlier version wrote. Its parts hold none of the marks by which other programs know them (`docs/commands/containers.md`), and an
//! edit of the flowchart gives them theirs, a `UniqueID` on each among them. The drawing is saved with them, and the file gives them back.

use diacraft_engine::Session;
use diacraft_odg::{WriteOptions, write_with};
use serde_json::{Value as Json, json};

use crate::draw::container::document_marks::older::before_the_marks;
use crate::draw::container::document_marks::parts::{Parts, flowchart, unique};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::Dir;
use crate::theme::style::theme_structures::earlier::with_the_colours_of_an_earlier_version;

/// An `.odg` of two lanes and two phases as an earlier version wrote it, and its parts: no marks, DiaCraft's own colours alone, and phases with no bar behind their names.
fn older(dir: &Dir) -> (String, Parts) {
    let (mut s, parts) = flowchart("us", "horizontal");
    run(&mut s, "container.style", json!({"ids": parts.phases, "style": "phase"}));
    let mut old = before_the_marks(doc(&s));
    with_the_colours_of_an_earlier_version(&mut old);
    let written = write_with(&old, None, &WriteOptions::default()).unwrap();
    (dir.write("older.odg", &written.bytes), parts)
}

/// The edit is saved into the older file, and the file opened again has the `UniqueID`s that the session has, one at least.
#[track_caller]
fn assert_saved(what: &str, command: &str, params: impl FnOnce(&Parts) -> Json) {
    let dir = Dir::new();
    let (path, parts) = older(&dir);
    let mut s = opened(&path);
    assert!(parts.all().iter().all(|id| unique(doc(&s), *id).is_empty()), "{what}: the file is an older one's");
    run(&mut s, command, params(&parts));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{what}: {saved}");
    let marked = |s: &Session| -> Vec<(u32, String)> {
        let held = |id: &u32| doc(s).page(1).unwrap().shapes.iter().any(|shape| shape.id == *id);
        parts.all().into_iter().filter(held).map(|id| (id, unique(doc(s), id))).collect()
    };
    let now = marked(&s);
    assert!(now.iter().any(|(_, unique)| !unique.is_empty()), "{what}: the edit gives the parts their marks: {now:?}");
    assert_eq!(marked(&opened(&path)), now, "{what}: the file opened again");
}

#[test]
fn a_theme_put_on_an_older_flowchart_is_saved() {
    assert_saved("a theme", "theme.apply", |_| json!({"theme": "inkstone", "variant": 1, "page": 1}));
}

#[test]
fn a_shape_dropped_in_a_lane_of_an_older_flowchart_is_saved() {
    assert_saved("a drop", "shape.drop", |_| json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.5}));
}

#[test]
fn a_lane_more_and_a_lane_or_a_phase_less_in_an_older_flowchart_are_saved() {
    assert_saved("a lane more", "swimlane.insert", |_| json!({}));
    assert_saved("a lane less", "shape.delete", |parts| json!({"ids": [parts.lanes[1]]}));
    assert_saved("a phase less", "shape.delete", |parts| json!({"ids": [parts.phases[1]]}));
}

#[test]
fn the_lanes_of_an_older_flowchart_made_a_group_are_saved() {
    assert_saved("a group", "shape.group", |parts| json!({"ids": parts.lanes}));
}
