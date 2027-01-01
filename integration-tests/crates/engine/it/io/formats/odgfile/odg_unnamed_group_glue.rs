//! **A connector is glued to a group that another program wrote with no name, or with a name another group of the page has**. The glue marks the group as one that
//! a route goes round (`ObjType` 1). Only the group's entry in DiaCraft's document file holds the mark, so the save names the group.

use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_connector_glue::end_at;
use crate::io::formats::odgfile::odg_file::save;
use crate::io::formats::odgfile::odg_unnamed_group_layers::{entries, group_of, one_group, two_trays};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of, id_of, open_drawing};

/// The `ObjType` of the top-level shape `id` of the first page, 0 where it holds none.
fn obj_type(s: &Session, id: u64) -> f64 {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
    shape.sheet.cell("ObjType").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// Where the connector of the first page begins and ends.
fn ends(s: &Session) -> [(f64, f64); 2] {
    let doc = s.document().unwrap();
    let line = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_some()).unwrap().id;
    [end_at(doc, line, "Begin"), end_at(doc, line, "End")]
}

/// Glues a connector from the shape `from` to the shape `to`, both of the first page.
fn connect(s: &mut Session, from: u64, to: u64) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(s, "connector.add", json!({ "page": page, "from": { "id": from }, "to": { "id": to } }));
}

#[track_caller]
fn assert_same_ends(a: &Session, b: &Session) {
    for (was, now) in ends(a).into_iter().zip(ends(b)) {
        assert!((was.0 - now.0).hypot(was.1 - now.1) < 0.001, "{was:?} came back as {now:?}");
    }
}

#[test]
fn a_connector_glued_to_a_group_with_no_name_is_saved_with_no_difference_and_the_group_keeps_its_mark() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &one_group());
    let g = group_of(&mut s, "a");
    let c = u64::from(id_of(s.document().unwrap(), 0, "c"));
    connect(&mut s, c, g);
    assert_eq!(obj_type(&s, g), 1.0);
    save(&mut s);
    let name = format!("Group_{g}");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(&format!("<draw:g draw:name=\"{name}\"")), "{content}");
    assert_eq!(entries(&dir.read("a.odg")), [(name, None)]);
    let back = opened(&dir.path("a.odg"));
    assert_eq!(obj_type(&back, g), 1.0);
    assert_same_ends(&s, &back);
    let bytes = dir.read("a.odg");
    assert_eq!(save(&mut s)["edited"], false);
    assert_eq!(dir.read("a.odg"), bytes);
    // The group moves, and its connector follows it.
    run(&mut s, "shape.move", json!({ "ids": [g], "dx": 0.5, "dy": 0.5 }));
    save(&mut s);
    let back = opened(&dir.path("a.odg"));
    assert_eq!(obj_type(&back, g), 1.0);
    assert_same_ends(&s, &back);
}

#[test]
fn a_connector_between_two_groups_of_one_name_leaves_one_of_them_the_name() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &two_trays());
    let (a, c) = (group_of(&mut s, "a"), group_of(&mut s, "c"));
    connect(&mut s, a, c);
    save(&mut s);
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches("draw:name=\"Tray\"").count(), 1, "{content}");
    let back = opened(&dir.path("a.odg"));
    assert_eq!((obj_type(&back, a), obj_type(&back, c)), (1.0, 1.0));
    assert_same_ends(&s, &back);
}
