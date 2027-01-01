//! The VSDX content of labels on connectors and narrow shapes after a trip through `.diacraft`.

use diacraft_container::canon::ContentDiff;
use diacraft_doc::{Cell, CellAddr, SheetRef, text_wrap};
use diacraft_engine::Session;
use serde_json::json;

use super::{LINE, STYLES, WAYS, at_of, in_the_file, joined, said, save_as};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

#[test]
fn a_flowchart_keeps_its_vsdx_content_through_the_native_format() {
    let mut s = pinned();
    run(&mut s, "shape.drop", json!({"master": "Process", "page": 1, "x": 2, "y": 3}));
    run(&mut s, "shape.drop", json!({"master": "Decision", "page": 1, "x": 5, "y": 3}));
    run(&mut s, "connector.add", json!({"from": {"id": 1}, "to": {"id": 2}, "page": 1}));
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "Start"}));
    assert_same_trips([("flowchart", s)]);
}

#[test]
fn a_free_connector_keeps_its_vsdx_content_through_the_native_format() {
    let drawings = ["straight", "bent", "turned"].map(|pose| {
        let mut s = pinned();
        let id =
            run(&mut s, "shape.drop", json!({"stencil": "connectors", "master": "connectors.dynamic-connector", "page": 1, "x": 4, "y": 4}))["id"]
                .clone();
        match pose {
            "straight" => drop(run(&mut s, "connector.style", json!({"ids": [id], "style": "straight"}))),
            "turned" => assert_eq!(run(&mut s, "shape.rotate", json!({"ids": [id], "by": 30}))["rotated"], 1),
            _ => assert!(run(&mut s, "connector.path", json!({"id": id}))["points"].as_array().unwrap().len() > 2),
        }
        (pose, s)
    });
    assert_same_trips(drawings);
}

#[test]
fn a_labeled_connector_keeps_its_vsdx_content_through_the_native_format() {
    let drawings = ["on the line", "turned", "off the line"].map(|label| {
        let mut s = joined(WAYS[4].1, "Continue");
        match label {
            "turned" => drop(run(&mut s, "text.block_rotate", json!({"id": LINE, "by": 90}))),
            "off the line" => drop(run(&mut s, "text.block_move", json!({"id": LINE, "dx": 0.4, "dy": 0.3}))),
            _ => {}
        }
        (label, s)
    });
    assert_same_trips(drawings);
}

#[test]
fn a_connector_of_each_style_keeps_its_vsdx_content_through_the_native_format() {
    let drawings = STYLES.map(|style| {
        let mut s = joined(WAYS[4].1, "Continue");
        run(&mut s, "connector.style", json!({"ids": [LINE], "style": style}));
        (style, s)
    });
    assert_same_trips(drawings);
}

#[test]
fn a_wide_word_in_a_narrow_box_keeps_its_vsdx_content_through_the_native_format() {
    let mut s = pinned();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    run(&mut s, "shape.resize", json!({"id": 1, "x": 3.75, "y": 3.75, "width": 0.5, "height": 0.5}));
    run(&mut s, "shape.set_text", json!({"id": 1, "text": "Internationalisation"}));
    s.edit("keep the word whole", |doc| {
        let sheet = SheetRef::Shape(at_of(doc, 1, 1));
        let mut sheet = doc.counted_mut(&sheet).unwrap();
        sheet.set_cell(text_wrap::cell(), Cell::number(1.0)).unwrap();
        // A cell after the text block makes the order of the block's cells visible.
        sheet.set_cell(&CellAddr::direct("ObjType"), Cell::number(0.0)).unwrap();
        Ok(())
    })
    .unwrap();

    let dir = Dir::new();
    save_as(&dir, &mut s, "first.vsdx");
    assert!(said(&in_the_file(&dir, "first.vsdx"), 1, "TxtWidth").contains("TEXTWIDTH"));
    let diff = through_native(&dir);
    assert!(diff.same(), "the content differs: {diff:#?}");
}

fn assert_same_trips(drawings: impl IntoIterator<Item = (&'static str, Session)>) {
    let differences: Vec<_> = drawings
        .into_iter()
        .filter_map(|(name, mut s)| {
            let dir = Dir::new();
            save_as(&dir, &mut s, "first.vsdx");
            let diff = through_native(&dir);
            (!diff.same()).then_some((name, diff))
        })
        .collect();
    assert!(differences.is_empty(), "the content differs: {differences:#?}");
}

fn through_native(dir: &Dir) -> ContentDiff {
    let mut first = opened(&dir.path("first.vsdx"));
    save_as(dir, &mut first, "drawing.diacraft");
    let mut native = opened(&dir.path("drawing.diacraft"));
    save_as(dir, &mut native, "back.vsdx");
    diacraft_vsdx::compare_content(&dir.read("first.vsdx"), &dir.read("back.vsdx"), &diacraft_vsdx::Limits::default()).unwrap()
}
