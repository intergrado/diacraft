//! The two entries of the event list that a save gives a drawing with a flowchart with lanes (vectors): what a file holds stays,
//! and nothing of the list is run.

use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, RawElement, RawNode};
use serde_json::json;

use super::{drawing_parts, flowchart, reopened, save_as};
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// The attributes of an entry, in the order the format lists them.
const NAMES: [&str; 6] = ["ID", "Action", "EventCode", "Enabled", "Target", "TargetArgs"];

/// The entries of the drawing's event list: `None` when it has no list.
fn events(d: &Document) -> Option<Vec<[String; 6]>> {
    let list = d.passthrough.iter().find_map(|entry| match &entry.node {
        RawNode::Element(list) if list.name.as_ref() == "EventList" => Some(list),
        _ => None,
    })?;
    let of = |node: &RawNode| match node {
        RawNode::Element(item) => Some(NAMES.map(|name| item.attrs.get(name).unwrap_or("(none)").to_owned())),
        _ => None,
    };
    Some(list.children.iter().filter_map(of).collect())
}

fn entry(values: [&str; 6]) -> [String; 6] {
    values.map(str::to_owned)
}

/// The two entries, the first under the `ID` `first`.
fn ours(first: u32) -> [[String; 6]; 2] {
    let (one, two) = (first.to_string(), (first + 1).to_string());
    [entry([&one, "1", "1", "1", "CFF14", "/cmd=1"]), entry([&two, "1", "2", "1", "CFF14", "/cmd=2"])]
}

#[test]
fn a_saved_flowchart_with_lanes_has_the_two_entries_in_each_of_the_four_formats() {
    let dir = Dir::new();
    for ext in ["vsdx", "vsdm", "vstx", "vstm"] {
        let (mut s, _parts) = flowchart("us", "horizontal");
        assert_eq!(events(doc(&s)), None, "none before a save");
        let path = dir.path(&format!("lanes.{ext}"));
        save_as(&mut s, &path);
        assert_eq!(events(doc(&reopened(&path))).unwrap(), ours(1), "{ext}");
        // The list stands after the document's sheet, where the format has it.
        let bytes = std::fs::read(&path).unwrap();
        let (_, part) = drawing_parts(&bytes).into_iter().find(|(name, _)| name.ends_with("/document.xml")).unwrap();
        let xml = String::from_utf8(part).unwrap();
        assert!(xml.find("<EventList").unwrap() > xml.find("<DocumentSheet").unwrap(), "{ext}");
        assert_eq!(xml.matches("<EventItem").count(), 2, "{ext}");
    }
}

#[test]
fn a_drawing_with_no_flowchart_and_a_save_in_another_format_have_no_event_list() {
    let dir = Dir::new();
    let mut plain = blank_session();
    run(&mut plain, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    save_as(&mut plain, &dir.path("plain.vsdx"));
    assert_eq!(events(doc(&reopened(&dir.path("plain.vsdx")))), None);
    for ext in ["diacraft", "odg"] {
        let (mut s, _parts) = flowchart("us", "horizontal");
        let path = dir.path(&format!("lanes.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        assert_eq!((events(doc(&s)), events(doc(&reopened(&path)))), (None, None), "{ext}");
    }
}

/// The entry a file holds stays as it is, the two are added under the next free numbers, and a second save adds nothing.
#[test]
fn the_entries_of_a_file_stay_and_the_two_are_added_once_after_them() {
    let mut d = diacraft_testkit::fixtures::blank_document();
    let other = [("ID", "7"), ("Action", "1"), ("EventCode", "2"), ("Enabled", "1"), ("Target", "Other"), ("TargetArgs", "/x")];
    let item = RawElement { name: Arc::from("EventItem"), attrs: RawAttrs::from_pairs(other), children: Vec::new() };
    let list = RawElement { name: Arc::from("EventList"), attrs: RawAttrs::new(), children: vec![RawNode::Element(item)] };
    d.passthrough.push(4, RawNode::Element(list));
    let (mut s, _dir, path) = opened(&d);
    let held = entry(["7", "1", "2", "1", "Other", "/x"]);
    assert_eq!(events(doc(&s)).unwrap(), std::slice::from_ref(&held));
    run(&mut s, "shape.drop", json!({"master": "xfunc.swimlane", "page": 1, "x": 5.0, "y": 5.0}));
    let want: Vec<[String; 6]> = std::iter::once(held).chain(ours(8)).collect();
    for save in ["first", "second"] {
        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"]["classes"], json!([]), "the {save} save: {saved}");
        assert_eq!(events(doc(&reopened(&path))).unwrap(), want, "the {save} save");
    }
}

#[test]
fn an_older_flowchart_gets_the_two_entries_by_its_next_save_and_no_more_by_the_one_after() {
    let (s, _parts) = flowchart("metric", "horizontal");
    let (mut s, _dir, path) = opened(doc(&s));
    assert_eq!(events(doc(&s)), None, "opening adds nothing");
    for _ in 0..2 {
        run(&mut s, "file.save", json!({}));
        assert_eq!(events(doc(&reopened(&path))).unwrap(), ours(1));
    }
}
