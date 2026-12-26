//! A BPMN event, task and gateway keep the kind draw.io's style says when the drawing is saved as `.drawio`: the words stay
//! while Shape Data says what they say, a kind chosen in DiaCraft writes its own, and a shape that stayed a box has the values that drew it.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_mxfile::Limits;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, is_instance_of, lab, named, opened, saved, shapes};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::run;

/// The keys of a BPMN shape's style that a save says again.
const KEYS: [&str; 5] = ["outline", "symbol", "bpmnShapeType", "taskMarker", "gwType"];

const KINDS: [Kind; 3] = [
    ("bpmn.event;outline=catching;symbol=timer;", "bpmn.intermediate-event", &[("outline", "catching"), ("symbol", "timer")]),
    ("bpmn.task2;taskMarker=user;", "bpmn.task", &[("taskMarker", "user")]),
    ("bpmn.gateway2;outline=none;symbol=none;gwType=parallel;", "bpmn.gateway", &[("outline", "none"), ("symbol", "none"), ("gwType", "parallel")]),
];

/// A style after `shape=mxgraph.`, the master it opens as, and what a save writes of [`KEYS`].
type Kind = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// A file with a cell for each of `styles`, the texts after `shape=mxgraph.`, side by side.
fn file_with(styles: &[&str]) -> Vec<u8> {
    let cells: String = styles
        .iter()
        .enumerate()
        .map(|(i, style)| {
            let x = f64::from(u32::try_from(i).unwrap()) * 150.0;
            lab(&format!("c{i}"), &format!("shape=mxgraph.{style}"), "", x, 100.0, 100.0, 80.0)
        })
        .collect();
    file_of(&cells)
}

/// The values the cell of the shape `id` has for [`KEYS`], in their order.
fn words(xml: &str, id: u32) -> Vec<(&'static str, String)> {
    KEYS.into_iter().filter_map(|key| key_of(xml, &format!("s{id}"), key).map(|value| (key, value))).collect()
}

fn owned(list: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    list.iter().map(|(key, value)| (*key, (*value).to_owned())).collect()
}

/// Holds the shapes of `doc` to be [`KINDS`] in order, and their cells in a save to say each word.
fn assert_kinds(doc: &Document, what: &str) -> String {
    let all = named(doc);
    assert_eq!(all.len(), KINDS.len(), "{what}");
    let xml = saved(doc);
    for (shape, (style, master, written)) in all.iter().zip(KINDS) {
        assert!(is_instance_of(doc, shape, master), "{what}, {style}: an instance of {master}");
        assert_eq!(words(&xml, shape.id), owned(written), "{what}, {style}: {}", style_of(&xml, &format!("s{}", shape.id)));
    }
    xml
}

#[test]
fn a_bpmn_event_task_and_gateway_keep_their_kind_words_through_a_save() {
    let styles: Vec<&str> = KINDS.iter().map(|(style, ..)| *style).collect();
    let (mut s, dir, _) = opened("kinds.drawio", &file_with(&styles));
    let xml = assert_kinds(s.document().unwrap(), "opened");
    assert_kinds(&reopen(&xml), "saved and opened again");
    let native = dir.path("kinds.diacraft");
    run(&mut s, "file.save_as", json!({"path": native, "force": true}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": native}));
    assert_kinds(again.document().unwrap(), "saved as .diacraft and opened");
}

#[test]
fn a_kind_changed_in_shape_data_is_said_in_the_new_words() {
    let styles: Vec<&str> = KINDS.iter().map(|(style, ..)| *style).collect();
    let (mut s, _dir, _) = opened("changed.drawio", &file_with(&styles));
    let ids: Vec<u32> = named(s.document().unwrap()).iter().map(|shape| shape.id).collect();
    for (id, row, value) in [(ids[0], "BpmnTriggerOrResult", "Message"), (ids[1], "BpmnTaskType", "Script"), (ids[2], "BpmnGatewayType", "Inclusive")]
    {
        run(&mut s, "shapedata.set", json!({"id": id, "row": row, "value": value}));
    }
    let xml = saved(s.document().unwrap());
    let want: [&[(&str, &str)]; 3] =
        [&[("outline", "catching"), ("symbol", "message")], &[("taskMarker", "script")], &[("outline", "end"), ("symbol", "general")]];
    for (id, want) in ids.into_iter().zip(want) {
        assert_eq!(words(&xml, id), owned(want), "{}", style_of(&xml, &format!("s{id}")));
    }
}

/// Replace Shape keeps the shape's `User` rows, so the words of the old shape must not come back over the new one.
#[test]
fn a_shape_changed_to_another_master_writes_no_word_of_the_old_one() {
    let start = "bpmn.event;outline=standard;symbol=timer;";
    for master in ["bpmn.end-event", "ellipse"] {
        let (mut s, _dir, _) = opened("replaced.drawio", &file_with(&[start]));
        let id = named(s.document().unwrap())[0].id;
        let made = run(&mut s, "shape.change", json!({"ids": [id], "master": master}));
        let now = u32::try_from(made["changed"][0].as_u64().unwrap()).unwrap();
        let xml = saved(s.document().unwrap());
        let old: Vec<_> =
            words(&xml, now).into_iter().filter(|(key, value)| matches!((*key, value.as_str()), ("symbol", _) | ("outline", "standard"))).collect();
        assert!(old.is_empty(), "{master}: {old:?} in {}", style_of(&xml, &format!("s{now}")));
    }
}

/// A master the open has no room for leaves the shape the box, which says the values that drew it.
#[test]
fn a_master_the_open_has_no_room_for_leaves_the_box_its_values() {
    let cases: [(&str, &[(&str, &str)]); 3] = [
        ("bpmn.event;outline=end;symbol=terminate2;", &[("outline", "end"), ("symbol", "terminate2")]),
        ("arrows2.arrow;dy=0.4;notch=0;direction=south;", &[("direction", "south"), ("dy", "0.4"), ("notch", "0")]),
        ("arrows2.arrow;dy=0.5;notch=20;", &[("dy", "0.5"), ("notch", "20")]),
    ];
    let styles: Vec<&str> = cases.iter().map(|(style, _)| *style).collect();
    let mut read = diacraft_mxfile::read(&file_with(&styles), &Limits::default()).expect("the file reads");
    diacraft_engine::drawiofile::swap_library_shapes(&mut read.doc, &mut read.report, 0);
    diacraft_engine::drawiofile::finish(&mut read.doc, &read.report);
    let all = shapes(&read.doc);
    assert_eq!(all.len(), cases.len());
    let xml = saved(&read.doc);
    for (shape, (style, want)) in all.iter().zip(cases) {
        assert_eq!(shape.master, None, "{style}: a box");
        for (key, value) in want {
            let id = format!("s{}", shape.id);
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(*value), "{style} {key}: {}", style_of(&xml, &id));
        }
    }
}
