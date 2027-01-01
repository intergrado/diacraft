//! A label tied to a connector goes with it (`docs/commands/file.md`): the labels of a draw.io connector that are shapes of their own are deleted, cut, copied,
//! duplicated and moved to another page with it, and what stays names nothing that is gone. Every drawing is built in code and opened through `file.open`, as the window does.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Owner, Shape, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value as Json, json};

use crate::io::formats::drawiofile::drawio_container_members::red_picture;
use crate::io::formats::drawiofile::drawio_save_labels::{connector, doc_of, edge, file_on, formula, label, open, said, vtx, write};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the files

/// A label cell of the connector `e` with a box round its words.
fn box_label(id: &str) -> String {
    label(id, "box", "labelBorderColor=#00FF00;", 0.0, 22.0, (0.0, 0.0))
}

/// A figure on the connector `e` with no words.
fn figure(id: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"\" style=\"shape=ellipse;fillColor=#ff0000;\" vertex=\"1\" parent=\"e\"><mxGeometry x=\"0.2\" width=\"30\" height=\"30\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-15\" y=\"-15\" as=\"offset\"/></mxGeometry></mxCell>"
    )
}

/// The cells of the two boxes `p` and `q` and the connector `e` that says "main", all in `parent`, with the labels "one" and "two", a box label and a figure.
fn rich_cells(parent: &str) -> String {
    [
        vtx("p", parent, 100.0, 100.0),
        vtx("q", parent, 500.0, 300.0),
        edge(parent, "main"),
        label("a", "one", "", -0.5, 10.0, (0.0, 0.0)),
        label("b", "two", "", 0.5, -8.0, (6.0, 4.0)),
        box_label("c"),
        figure("f"),
    ]
    .concat()
}

fn rich() -> Vec<u8> {
    file_on(&rich_cells("1"))
}

/// A connector from the right side of `p` to the left side of `q` named `id`, with the label "extra" under it.
fn second_edge(id: &str) -> String {
    [
        format!(
            "<mxCell id=\"{id}\" value=\"other\" style=\"exitX=0.5;exitY=1;entryX=0.5;entryY=0;\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>"
        ),
        label("x", "extra", "", 0.25, 12.0, (0.0, 0.0)).replace("parent=\"e\"", &format!("parent=\"{id}\"")),
    ]
    .concat()
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ reading a drawing

/// The shapes of the page at `index`, groups with their members.
fn shapes_at(doc: &Document, index: usize) -> Vec<Arc<Shape>> {
    let mut out = Vec::new();
    let mut stack: Vec<Arc<Shape>> = doc.pages.get(index).map(|p| p.shapes.iter().rev().cloned().collect()).unwrap_or_default();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev().cloned());
        out.push(shape);
    }
    out
}

fn shapes(doc: &Document) -> Vec<Arc<Shape>> {
    shapes_at(doc, 0)
}

fn ids(doc: &Document) -> BTreeSet<u32> {
    shapes(doc).iter().map(|s| s.id).collect()
}

fn is_connector(shape: &Shape) -> bool {
    shape.sheet.cells.contains_key("BeginX")
}

/// Whether the pin of the shape is tied to a route.
fn tied(shape: &Shape) -> bool {
    formula(shape, "PinX").contains("POINTALONGPATH(Sheet.") && formula(shape, "PinY").contains("POINTALONGPATH(Sheet.")
}

/// The boxes that a connector joins: the shapes with no route of their own that say nothing and are not tied, and hold nothing.
fn boxes(doc: &Document) -> BTreeSet<u32> {
    shapes(doc).iter().filter(|s| !is_connector(s) && !tied(s) && said(s).is_empty() && s.children.is_empty()).map(|s| s.id).collect()
}

/// The shapes of the page at `index` that are tied to the connector `e`.
fn tied_to(doc: &Document, index: usize, e: u32) -> Vec<Arc<Shape>> {
    let named = format!("Sheet.{e}!");
    shapes_at(doc, index).into_iter().filter(|s| tied(s) && formula(s, "PinX").contains(&named)).collect()
}

/// What the labels tied to `e` say, in order of the words.
fn words_of(doc: &Document, index: usize, e: u32) -> Vec<String> {
    let mut words: Vec<String> = tied_to(doc, index, e).iter().map(|s| said(s).trim().to_owned()).collect();
    words.sort();
    words
}

fn shape(doc: &Document, id: u32) -> Arc<Shape> {
    shapes(doc).into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// The `ID` of the shape that says `text`.
fn id_saying(doc: &Document, text: &str) -> u32 {
    shapes(doc).into_iter().find(|s| said(s).trim() == text).unwrap_or_else(|| panic!("no shape says {text}")).id
}

/// The `ID` of the shape that says `text`, 0 when none does.
fn id_saying_or_zero(doc: &Document, text: &str) -> u32 {
    shapes(doc).into_iter().find(|s| said(s).trim() == text).map_or(0, |s| s.id)
}

/// Where the pin of the shape `id` is, by its cached values.
fn pin(doc: &Document, index: usize, id: u32) -> (f64, f64) {
    let held = shapes_at(doc, index).into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no shape {id}"));
    let n = |name: &str| held.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or_else(|| panic!("no {name}"));
    (n("PinX"), n("PinY"))
}

/// No cell of the page says `#REF!`, and no formula names a shape that is not there.
#[track_caller]
fn nothing_gone_is_named(doc: &Document) {
    let there = ids(doc);
    for held in shapes(doc) {
        for (name, cell) in held.sheet.cells.iter() {
            let formula = cell.formula.text().unwrap_or_default();
            assert!(!formula.contains("#REF!") && cell.error.as_deref() != Some("#REF!"), "shape {} {name}: {formula} {:?}", held.id, cell.error);
            for part in formula.split("Sheet.").skip(1) {
                let named: u32 = part.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
                assert!(named == 0 || there.contains(&named), "shape {} {name} names shape {named}: {formula}", held.id);
            }
        }
    }
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// Deletes `ids` of the first page and gives the answer.
fn delete(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.delete", json!({ "ids": ids }))
}

fn locked(out: &Json) -> BTreeSet<u32> {
    out["locked"].as_array().map(|l| l.iter().filter_map(Json::as_u64).map(|n| u32::try_from(n).unwrap()).collect()).unwrap_or_default()
}

/// Writes a formula into the cell `name` of shape `id`, with the value `value` it has.
fn write_formula(s: &mut Session, id: u32, name: &str, formula: &str, value: f64) {
    s.edit("test: formula", |doc| {
        let at = doc.find_shape(Owner::Page(1), id).expect("the shape");
        let cell = Cell::with_formula(formula, Some(Value::from_text(&value.to_string())));
        doc.write_batch(vec![(
            SheetRef::Shape(at),
            CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce },
        )])
        .unwrap();
        Ok(())
    })
    .unwrap();
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the delete

#[test]
fn deleting_the_connector_takes_its_labels_in_one_step() {
    let (mut s, _dir) = open(&rich());
    let before = doc_of(&s).clone();
    let (e, held, was) = (connector(&before).id, boxes(&before), steps(&s));
    assert_eq!(words_of(&before, 0, e), ["", "box", "one", "two"], "the drawing has its labels");
    let out = delete(&mut s, &[e]);
    assert_eq!(out["deleted"], 1, "{out}");
    assert_eq!(out["connectors_deleted"], json!([]), "{out}");
    assert_eq!(ids(doc_of(&s)), held);
    assert_eq!(steps(&s), was + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc_of(&s), &before, "undo gives the same drawing");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(ids(doc_of(&s)), held);
}

/// The connector says "main": with one of its shapes gone it stays with words of its own, and its labels with it. With both gone it goes, and they go.
#[test]
fn deleting_a_joined_shape_takes_the_connector_and_its_labels() {
    let (mut s, _dir) = open(&rich());
    let e = connector(doc_of(&s)).id;
    let both: Vec<u32> = boxes(doc_of(&s)).into_iter().collect();
    let p = both[0];
    let rest: BTreeSet<u32> = ids(doc_of(&s)).into_iter().filter(|id| *id != p).collect();
    let out = delete(&mut s, &[p]);
    assert_eq!(out["connectors_deleted"], json!([]), "{out}");
    assert_eq!(ids(doc_of(&s)), rest, "all but the box stay");
    assert_eq!(words_of(doc_of(&s), 0, e), ["", "box", "one", "two"], "and hold on");
    nothing_gone_is_named(doc_of(&s));
    run(&mut s, "edit.undo", json!({}));
    let out = delete(&mut s, &both);
    assert_eq!(out["connectors_deleted"], json!([e]), "{out}");
    assert_eq!(out["deleted"], 3, "the labels are not counted: {out}");
    assert!(ids(doc_of(&s)).is_empty(), "{:?}", ids(doc_of(&s)));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.delete", json!({"ids": [p], "connectors": false}));
    assert_eq!(ids(doc_of(&s)), rest, "all stay");
    assert_eq!(words_of(doc_of(&s), 0, e), ["", "box", "one", "two"], "and hold on");
    nothing_gone_is_named(doc_of(&s));
}

#[test]
fn a_label_that_is_changed_is_still_the_connectors_label() {
    type Change = fn(&mut Session, u32);
    let changes: [(&str, Change); 7] = [
        ("words", |s, id| drop(run(s, "shape.set_text", json!({"id": id, "text": ""})))),
        ("look", |s, id| write(s, id, &[(CellAddr::direct("FillForegnd"), "#FF0000"), (CellAddr::direct("FillPattern"), "1")])),
        ("size", |s, id| write(s, id, &[(CellAddr::direct("Width"), "1.5"), (CellAddr::direct("Height"), "0.6")])),
        ("turn", |s, id| write(s, id, &[(CellAddr::direct("Angle"), "0.5")])),
        ("data", |s, id| drop(run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "value": "Ada"}]})))),
        ("link", |s, id| drop(run(s, "hyperlink.set", json!({"id": id, "links": [{"address": "https://example.com/"}]})))),
        ("layer", |s, id| {
            run(s, "layer.add", json!({"name": "Notes"}));
            run(s, "layer.assign", json!({"ids": [id], "layers": ["Notes"]}));
        }),
    ];
    for (what, change) in changes {
        let (mut s, _dir) = open(&rich());
        let (e, one, held) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"), boxes(doc_of(&s)));
        change(&mut s, one);
        delete(&mut s, &[e]);
        assert_eq!(ids(doc_of(&s)), held, "{what}: {:?}", tied_to(doc_of(&s), 0, e));
    }
}

#[test]
fn a_label_that_a_person_moved_stays_and_names_nothing_gone() {
    let cells = rich_cells("1") + &label("t", "along", "rotation=34;", 0.3, 0.0, (0.0, 0.0));
    let (mut s, _dir) = open(&file_on(&cells));
    let (e, one, along) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"), id_saying(doc_of(&s), "along"));
    assert!(formula(&shape(doc_of(&s), along), "Angle").contains("ANGLEALONGPATH(Sheet."), "laid along the line");
    run(&mut s, "shape.move", json!({"ids": [one, along], "dx": 1.0, "dy": 0.5}));
    let angle = shape(doc_of(&s), along).sheet.cells.get("Angle").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    assert!(ids(doc).contains(&one) && ids(doc).contains(&along), "a moved label stays");
    assert_eq!(formula(&shape(doc, along), "Angle"), "", "its turn is the number it showed");
    let now = shape(doc, along).sheet.cells.get("Angle").and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap();
    assert!((now - angle).abs() < 1e-9, "{now} {angle}");
    nothing_gone_is_named(doc);
}

#[test]
fn a_label_with_one_pin_of_its_own_stays_and_both_pins_hold_what_they_show() {
    let (mut s, _dir) = open(&rich());
    let (e, one) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"));
    let was = pin(doc_of(&s), 0, one);
    write(&mut s, one, &[(CellAddr::direct("PinY"), &was.1.to_string())]);
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    let held = shape(doc, one);
    assert_eq!(formula(&held, "PinX"), "", "{}", formula(&held, "PinX"));
    let now = pin(doc, 0, one);
    assert!((now.0 - was.0).abs() < 1e-9 && (now.1 - was.1).abs() < 1e-9, "{now:?} {was:?}");
    nothing_gone_is_named(doc);
}

#[test]
fn a_label_that_a_connector_is_glued_to_stays() {
    let (mut s, _dir) = open(&rich());
    let (e, one) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"));
    let q = *boxes(doc_of(&s)).iter().next_back().unwrap();
    let added = run(&mut s, "connector.add", json!({"from": {"id": one}, "to": {"id": q}}))["id"].as_u64().unwrap();
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    assert!(ids(doc).contains(&one), "a shape with a connector glued to it is a shape of its own");
    assert!(ids(doc).contains(&u32::try_from(added).unwrap()));
    assert!(!ids(doc).contains(&id_saying_or_zero(doc, "two")));
    nothing_gone_is_named(doc);
}

#[test]
fn a_label_locked_against_delete_stays_and_is_named() {
    for by_the_joined_shapes in [false, true] {
        let (mut s, _dir) = open(&rich());
        let (e, one) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"));
        let both: Vec<u32> = boxes(doc_of(&s)).into_iter().collect();
        write(&mut s, one, &[(CellAddr::direct("LockDelete"), "1")]);
        if by_the_joined_shapes {
            // With one shape gone the connector stays for its words: no label of it goes, and no lock is spoken of.
            let out = delete(&mut s, &both[..1]);
            assert!(locked(&out).is_empty(), "{out}");
            run(&mut s, "edit.undo", json!({}));
        }
        let out = delete(&mut s, &if by_the_joined_shapes { both } else { vec![e] });
        assert_eq!(locked(&out), BTreeSet::from([one]), "{by_the_joined_shapes}: {out}");
        assert!(out["says"].as_str().unwrap_or_default().contains("locked"), "{out}");
        let doc = doc_of(&s);
        assert!(ids(doc).contains(&one), "{by_the_joined_shapes}: it stays");
        assert!(!ids(doc).contains(&e) && !ids(doc).contains(&id_saying_or_zero(doc, "two")));
        nothing_gone_is_named(doc);
    }
}

#[test]
fn a_label_on_a_locked_layer_refuses_the_whole_delete() {
    let (mut s, _dir) = open(&rich());
    let (e, one) = (connector(doc_of(&s)).id, id_saying(doc_of(&s), "one"));
    let both: Vec<u32> = boxes(doc_of(&s)).into_iter().collect();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [one], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = doc_of(&s).clone();
    let was = steps(&s);
    for named in [vec![e], both.clone()] {
        let refused = s.execute("shape.delete", &json!({"ids": named})).expect_err("refused").to_string();
        assert!(refused.contains("which is locked") && refused.contains(&format!("shape {one} ")), "{refused}");
        assert_eq!(doc_of(&s), &before);
        assert_eq!(steps(&s), was);
    }
    // With one shape gone the connector stays for its words, and no label of it is in the way.
    delete(&mut s, &both[..1]);
    assert!(ids(doc_of(&s)).contains(&e) && ids(doc_of(&s)).contains(&one));
}

#[test]
fn only_the_labels_of_the_deleted_connector_go() {
    let cells = rich_cells("1") + &second_edge("g");
    let (mut s, _dir) = open(&file_on(&cells));
    let doc = doc_of(&s);
    let extra = id_saying(doc, "extra");
    let e = shapes(doc).iter().find(|s| is_connector(s) && said(s).trim() == "main").unwrap().id;
    let other = shapes(doc).iter().find(|s| is_connector(s) && said(s).trim() == "other").unwrap().id;
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    assert_eq!(words_of(doc, 0, other), ["extra"]);
    assert!(ids(doc).contains(&extra) && ids(doc).contains(&other));
    assert!(words_of(doc, 0, e).is_empty() && !ids(doc).contains(&id_saying_or_zero(doc, "one")));
    nothing_gone_is_named(doc);
}

#[test]
fn a_connector_in_a_group_takes_its_labels_and_so_does_the_group() {
    let group = "<mxCell id=\"g\" value=\"\" style=\"group\" vertex=\"1\" connectable=\"0\" parent=\"1\"><mxGeometry x=\"50\" y=\"50\" width=\"600\" height=\"400\" as=\"geometry\"/></mxCell>";
    let cells = group.to_owned() + &rich_cells("g");
    let (mut s, _dir) = open(&file_on(&cells));
    let doc = doc_of(&s);
    let g = doc.pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    let (e, held) = (connector(doc).id, boxes(doc));
    delete(&mut s, &[e]);
    assert_eq!(ids(doc_of(&s)), held.iter().copied().chain([g]).collect::<BTreeSet<u32>>(), "the group stays with its two boxes");
    nothing_gone_is_named(doc_of(&s));
    run(&mut s, "edit.undo", json!({}));
    delete(&mut s, &[g]);
    assert!(ids(doc_of(&s)).is_empty(), "{:?}", ids(doc_of(&s)));
}

/// The boxes, the connector and a figure with a picture on it, which the reader makes a group of itself and the picture; and the `ID`s of that group and of its members.
fn open_with_a_picture_figure() -> (Session, Dir, u32, Vec<u32>) {
    let picture = format!(
        "<mxCell id=\"g\" value=\"pic\" style=\"shape=label;image={};\" vertex=\"1\" parent=\"e\"><mxGeometry x=\"0.2\" width=\"60\" height=\"40\" relative=\"1\" as=\"geometry\"><mxPoint x=\"-30\" y=\"-20\" as=\"offset\"/></mxGeometry></mxCell>",
        red_picture()
    );
    let cells = [vtx("p", "1", 100.0, 100.0), vtx("q", "1", 500.0, 300.0), edge("1", "main"), picture].concat();
    let (s, dir) = open(&file_on(&cells));
    let held = shapes(doc_of(&s)).into_iter().find(|shape| tied(shape) && !shape.children.is_empty()).expect("a tied group");
    let members: Vec<u32> = held.children.iter().map(|member| member.id).collect();
    (s, dir, held.id, members)
}

#[test]
fn a_figure_with_a_picture_goes_with_all_it_holds_and_what_names_a_member_goes_too() {
    let (mut s, _dir, group, members) = open_with_a_picture_figure();
    let e = connector(doc_of(&s)).id;
    let held: BTreeSet<u32> = boxes(doc_of(&s)).into_iter().filter(|id| !members.contains(id)).collect();
    run(&mut s, "comment.add", json!({"text": "On the picture", "id": members[0]}));
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    assert_eq!(ids(doc), held, "the group {group} and its members {members:?} went");
    assert_eq!(doc.comments.iter().count(), 0, "and the comment on a member with them");
    nothing_gone_is_named(doc);
}

#[test]
fn a_figure_with_a_connector_glued_to_a_member_stays() {
    let (mut s, _dir, group, members) = open_with_a_picture_figure();
    let e = connector(doc_of(&s)).id;
    let q = boxes(doc_of(&s)).into_iter().rfind(|id| !members.contains(id)).expect("a box beside the figure");
    run(&mut s, "connector.add", json!({"from": {"id": members[0]}, "to": {"id": q}}));
    delete(&mut s, &[e]);
    let doc = doc_of(&s);
    assert!(ids(doc).contains(&group) && ids(doc).contains(&members[0]), "{:?}", ids(doc));
    nothing_gone_is_named(doc);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the text of an arrow of an Excalidraw file

/// An arrow with a text past its end, opened from an Excalidraw file: the text is shape 1 and the arrow shape 2.
fn open_arrow_with_text() -> (Session, Dir) {
    let dir = Dir::new();
    let mut text = rect("text", 132.0, -12.0, 24.0, 24.0);
    text["type"] = json!("text");
    text["text"] = json!("on it");
    text["containerId"] = json!("owner");
    let mut arrow = rect("owner", 0.0, 0.0, 96.0, 0.0);
    arrow["type"] = json!("arrow");
    arrow["points"] = json!([[0, 0], [96, 0]]);
    let path = dir.write("arrow.json", &encoded(&[text, arrow]));
    let mut s = Session::new();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

#[test]
fn the_text_of_an_arrow_goes_with_the_arrow() {
    let (mut s, _dir) = open_arrow_with_text();
    let both = BTreeSet::from([1, 2]);
    assert_eq!(ids(doc_of(&s)), both);
    delete(&mut s, &[2]);
    assert!(ids(doc_of(&s)).is_empty(), "{:?}", ids(doc_of(&s)));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(ids(doc_of(&s)), both);
    run(&mut s, "shape.group", json!({"ids": [1, 2]}));
    delete(&mut s, &[2]);
    assert!(!ids(doc_of(&s)).contains(&1), "a member of the arrow's group goes too: {:?}", ids(doc_of(&s)));
    nothing_gone_is_named(doc_of(&s));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ cut, copy, duplicate and move to page

/// Moves the connector `e` of the page at `index` and says that its labels moved by the same distance.
#[track_caller]
fn follow(s: &mut Session, index: usize, e: u32) {
    let doc = doc_of(s);
    let page = doc.pages.get(index).unwrap().id;
    let was: BTreeMap<u32, (f64, f64)> = tied_to(doc, index, e).iter().map(|l| (l.id, pin(doc, index, l.id))).collect();
    assert_eq!(was.len(), 4, "the labels are tied to their connector");
    run(s, "shape.move", json!({"page": page, "ids": [e], "dx": 1.0, "dy": -0.5}));
    let doc = doc_of(s);
    for (id, before) in was {
        let after = pin(doc, index, id);
        assert!((after.0 - before.0 - 1.0).abs() < 0.02 && (after.1 - before.1 + 0.5).abs() < 0.02, "label {id}: {before:?} {after:?}");
    }
}

/// The connector of the page at `index` that is not one of `old`.
fn new_connector(doc: &Document, index: usize, old: u32) -> u32 {
    shapes_at(doc, index).into_iter().find(|s| is_connector(s) && s.id != old).expect("a new connector").id
}

#[test]
fn cut_and_paste_take_the_labels_along() {
    let (mut s, _dir) = open(&rich());
    let (e, held) = (connector(doc_of(&s)).id, boxes(doc_of(&s)));
    run(&mut s, "edit.cut", json!({"ids": [e]}));
    assert_eq!(ids(doc_of(&s)), held, "the labels are cut with their connector");
    run(&mut s, "edit.paste", json!({}));
    let n = new_connector(doc_of(&s), 0, e);
    assert_eq!(words_of(doc_of(&s), 0, n), ["", "box", "one", "two"]);
    nothing_gone_is_named(doc_of(&s));
    follow(&mut s, 0, n);
}

#[test]
fn copy_and_paste_and_duplicate_take_the_labels_along() {
    for duplicate in [false, true] {
        let (mut s, _dir) = open(&rich());
        let e = connector(doc_of(&s)).id;
        if duplicate {
            run(&mut s, "shape.duplicate", json!({"ids": [e]}));
        } else {
            run(&mut s, "edit.copy", json!({"ids": [e]}));
            run(&mut s, "edit.paste", json!({}));
        }
        let n = new_connector(doc_of(&s), 0, e);
        assert_eq!(words_of(doc_of(&s), 0, n), ["", "box", "one", "two"], "{duplicate}");
        assert_eq!(words_of(doc_of(&s), 0, e), ["", "box", "one", "two"], "the originals keep theirs");
        nothing_gone_is_named(doc_of(&s));
        follow(&mut s, 0, n);
    }
}

#[test]
fn a_move_to_another_page_and_a_copy_to_one_take_the_labels_along() {
    for copy in [false, true] {
        let (mut s, _dir) = open(&rich());
        let (e, held) = (connector(doc_of(&s)).id, boxes(doc_of(&s)));
        run(&mut s, "page.add", json!({"name": "Two"}));
        let pages: Vec<u32> = doc_of(&s).pages.iter().map(|p| p.id).collect();
        run(&mut s, "shape.transfer_page", json!({"page": pages[0], "to": pages[1], "ids": [e], "copy": copy}));
        let doc = doc_of(&s);
        if copy {
            assert_eq!(words_of(doc, 0, e), ["", "box", "one", "two"], "the originals keep theirs");
        } else {
            assert_eq!(ids(doc), held, "the originals went");
        }
        let n = shapes_at(doc, 1).into_iter().find(|s| is_connector(s)).expect("the connector").id;
        assert_eq!(words_of(doc, 1, n), ["", "box", "one", "two"], "{copy}");
        follow(&mut s, 1, n);
    }
}

#[test]
fn select_all_and_a_drag_keep_the_labels_tied() {
    let (mut s, _dir) = open(&rich());
    let doc = doc_of(&s);
    let (e, all) = (connector(doc).id, ids(doc).into_iter().collect::<Vec<u32>>());
    let was: BTreeMap<u32, (f64, f64)> = tied_to(doc, 0, e).iter().map(|l| (l.id, pin(doc, 0, l.id))).collect();
    run(&mut s, "shape.move", json!({"ids": all, "dx": 1.0, "dy": 0.5}));
    let doc = doc_of(&s);
    assert_eq!(words_of(doc, 0, e), ["", "box", "one", "two"], "the figure too keeps its formula");
    for (id, before) in was {
        let after = pin(doc, 0, id);
        assert!((after.0 - before.0 - 1.0).abs() < 0.02 && (after.1 - before.1 - 0.5).abs() < 0.02, "label {id}: {before:?} {after:?}");
    }
}

#[test]
fn a_layer_deleted_with_its_shapes_takes_the_labels_of_its_connectors() {
    let (mut s, _dir) = open(&rich());
    let (e, held) = (connector(doc_of(&s)).id, boxes(doc_of(&s)));
    run(&mut s, "layer.add", json!({"name": "Wire"}));
    run(&mut s, "layer.assign", json!({"ids": [e], "layers": ["Wire"]}));
    run(&mut s, "layer.delete", json!({"layer": "Wire", "shapes": "delete"}));
    assert_eq!(ids(doc_of(&s)), held);
}

#[test]
fn a_shape_operation_on_a_connector_leaves_its_labels_holding_what_they_show() {
    // The line has words of its own, so "one" is a label past the first: a shape of its own.
    let ring = "<mxCell id=\"e\" value=\"main\" style=\"\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"100\" y=\"100\" as=\"targetPoint\"/><Array as=\"points\"><mxPoint x=\"300\" y=\"100\"/><mxPoint x=\"300\" y=\"300\"/></Array></mxGeometry></mxCell>";
    let cells = [ring.to_owned(), label("a", "one", "", 0.25, 10.0, (0.0, 0.0)), vtx("p", "1", 250.0, 150.0)].concat();
    let (mut s, _dir) = open(&file_on(&cells));
    let doc = doc_of(&s);
    let (e, one) = (connector(doc).id, id_saying(doc, "one"));
    let p = *boxes(doc).iter().next().unwrap();
    let was = pin(doc, 0, one);
    // A union refuses a connector whose route DiaCraft keeps, and a path that draws no fill: the closed line is made a plain line of one dimension that fills.
    run(&mut s, "sheet.delete_row", json!({"id": e, "section": "User", "row": "DiaCraftRoute"}));
    write(&mut s, e, &[(CellAddr::in_section("Geometry", Some(0), "NoFill"), "0")]);
    run(&mut s, "shape.union", json!({"ids": [e, p]}));
    let doc = doc_of(&s);
    assert!(ids(doc).contains(&one) && !ids(doc).contains(&e), "{:?}", ids(doc));
    assert!(!tied(&shape(doc, one)), "{}", formula(&shape(doc, one), "PinX"));
    let now = pin(doc, 0, one);
    assert!((now.0 - was.0).abs() < 1e-9 && (now.1 - was.1).abs() < 1e-9, "{now:?} {was:?}");
    nothing_gone_is_named(doc);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ saved and opened again

/// Opens `path` and says that the drawing has the two boxes and nothing else, and that the open said nothing.
#[track_caller]
fn assert_two_boxes(path: &str, what: &str) {
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({ "path": path }));
    assert!(opened["file"]["warnings"].as_array().is_none_or(Vec::is_empty), "{what}: {opened}");
    let held = shapes(doc_of(&s));
    assert_eq!(held.len(), 2, "{what}: {held:?}");
    assert!(held.iter().all(|s| !is_connector(s) && !tied(s) && said(s).is_empty()), "{what}: {held:?}");
    nothing_gone_is_named(doc_of(&s));
}

/// Deletes the connector of the drawing that `s` has, saves and opens what was saved.
fn delete_save_and_open(s: &mut Session, path: &str, how: &str, what: &str) {
    let e = connector(doc_of(s)).id;
    delete(s, &[e]);
    let params = if how == "file.save" { json!({}) } else { json!({ "path": path }) };
    run(s, how, params);
    assert_two_boxes(path, what);
}

#[test]
fn what_is_saved_after_the_delete_has_neither_the_connector_nor_a_label() {
    for extension in ["drawio", "vsdx", "odg", "diacraft"] {
        // Saved after the delete, as the format.
        let (mut s, dir) = open(&rich());
        let path = dir.path(&format!("saved.{extension}"));
        delete_save_and_open(&mut s, &path, "file.save_as", &format!("{extension}, saved as"));
        // In place over an opened one of the format.
        let (mut made, dir) = open(&rich());
        let path = dir.path(&format!("opened.{extension}"));
        run(&mut made, "file.save_as", json!({ "path": path }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        let e = connector(doc_of(&s)).id;
        assert_eq!(words_of(doc_of(&s), 0, e), ["", "box", "one", "two"], "{extension}: the file has its labels");
        let how = if extension == "drawio" { "file.save_as" } else { "file.save" };
        delete_save_and_open(&mut s, &path, how, &format!("{extension}, in place"));
    }
}

/// A drawing made with no mark of an import, with a label tied to a connector as an older DiaCraft kept it.
fn drawing_of_an_earlier_version() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 8.0}))["id"].as_u64().unwrap();
    let b = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0}))["id"].as_u64().unwrap();
    let e = u32::try_from(run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}))["id"].as_u64().unwrap()).unwrap();
    let l = u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 6.0}))["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.set_text", json!({"id": l, "text": "old"}));
    let call = format!("PAR(POINTALONGPATH(Sheet.{e}!Geometry1.Path,0.5,0.25))");
    write_formula(&mut s, l, "PinX", &format!("PNTX({call})"), 4.0);
    write_formula(&mut s, l, "PinY", &format!("PNTY({call})"), 6.0);
    (s, e, l)
}

#[test]
fn a_drawing_of_an_earlier_version_is_mended_by_the_delete() {
    for extension in ["diacraft", "vsdx"] {
        let (mut made, e, l) = drawing_of_an_earlier_version();
        let dir = Dir::new();
        let path = dir.path(&format!("earlier.{extension}"));
        run(&mut made, "file.save_as", json!({ "path": path }));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        assert!(tied(&shape(doc_of(&s), l)), "{extension}: the label is tied");
        delete(&mut s, &[e]);
        assert!(!ids(doc_of(&s)).contains(&l), "{extension}");
        nothing_gone_is_named(doc_of(&s));
    }
}
