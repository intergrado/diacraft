//! A label that a person moved, turned or sized, or whose connector was changed after, saved in each format and opened again: the same place and turn, and Undo gives every cell back.

use serde_json::json;

use super::*;
use crate::support::native_common::opened;

/// What a person does with a label, or with its connector after.
fn edits() -> Vec<(&'static str, Vec<(&'static str, Json)>)> {
    let moved = ("text.block_move", json!({ "id": LINE, "dx": 0.4, "dy": 0.3 }));
    vec![
        ("moved", vec![moved.clone()]),
        ("turned by its handle", vec![("text.block_rotate", json!({ "id": LINE, "by": 30 }))]),
        ("turned by an angle", vec![("text.block_rotate", json!({ "id": LINE, "angle": 30 }))]),
        ("turned in its cell", vec![("sheet.set_cell", json!({ "id": LINE, "cell": "TxtAngle", "formula": "20 deg" }))]),
        ("laid along the line", vec![("text.block_rotate", json!({ "id": LINE, "angle": 0 })), moved.clone()]),
        ("sized", vec![("text.block_resize", json!({ "id": LINE, "x": 3, "y": 5, "width": 1, "height": 0.5 }))]),
        ("moved, and its connector routed again", vec![moved.clone(), ("shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.5 }))]),
        ("moved, and its connector turned round", vec![moved, ("connector.reverse_ends", json!({ "id": LINE }))]),
    ]
}

#[test]
fn a_label_keeps_its_place_and_its_turn_in_each_format() {
    let dir = Dir::new();
    for (what, steps) in edits() {
        for (way, at) in [WAYS[0], WAYS[3], WAYS[5]] {
            let mut s = joined_before(at, "Yes");
            for (command, params) in &steps {
                run(&mut s, command, params.clone());
            }
            let (before, wanted) = (picture(&dir, &mut s), stands(s.document().unwrap(), LINE));
            for name in ["a.vsdx", "a.diacraft", "a.odg"] {
                save_as(&dir, &mut s, name);
                let mut again = opened(&dir.path(name));
                let (found, title) = (stands(again.document().unwrap(), LINE), format!("{what}, {way}, {name}"));
                // An `.odg` holds a hundredth of a millimetre.
                let slack = if name.ends_with(".odg") { 1e-3 } else { 1e-6 };
                let apart = [found.0.0 - wanted.0.0, found.0.1 - wanted.0.1, (found.1 - wanted.1).sin()];
                assert!(apart.iter().all(|by| by.abs() < slack), "{title}: {found:?} and not {wanted:?}");
                if name.ends_with(".vsdx") {
                    assert_eq!(picture(&dir, &mut again), before, "{title}");
                }
            }
        }
    }
}

#[test]
fn a_turned_label_says_its_way_on_the_page_in_the_file() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "Yes");
    run(&mut s, "text.block_rotate", json!({ "id": LINE, "angle": 30 }));
    let (held, wanted) = (said(s.document().unwrap(), LINE, "TxtAngle"), stands(s.document().unwrap(), LINE));
    save_as(&dir, &mut s, "a.vsdx");
    let file = in_the_file(&dir, "a.vsdx");
    let turn = said(&file, LINE, "TxtAngle");
    let heading: f64 = turn
        .strip_prefix("IF(FlipX=FlipY,1,-1)*(")
        .and_then(|rest| rest.strip_suffix(" deg-Angle)"))
        .unwrap_or_else(|| panic!("{turn}"))
        .parse()
        .unwrap();
    assert!((heading.to_radians() - wanted.1).sin().abs() < 1e-9, "{heading} degrees and not {} radians", wanted.1);
    assert_eq!(said(opened(&dir.path("a.vsdx")).document().unwrap(), LINE, "TxtAngle"), held, "the number of the drawing");
}

#[test]
fn undo_after_a_save_gives_the_drawing_back_as_it_was() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "Yes");
    let was = s.document().unwrap().clone();
    run(&mut s, "text.block_move", json!({ "id": LINE, "dx": 0.4, "dy": 0.3 }));
    save_as(&dir, &mut s, "a.vsdx");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape_of(s.document().unwrap(), 1, LINE), shape_of(&was, 1, LINE));
}

#[test]
fn a_copy_of_a_connector_has_the_same_block() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "Yes");
    save_as(&dir, &mut s, "a.vsdx");
    let mut again = opened(&dir.path("a.vsdx"));
    run(&mut again, "edit.copy", json!({ "ids": [1, 2, LINE], "page": 1 }));
    run(&mut again, "edit.paste", json!({ "page": 1 }));
    let doc = again.document().unwrap();
    let copies: Vec<u32> =
        doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| *id > LINE && !said(doc, *id, "BeginX").is_empty()).collect();
    assert_eq!(copies.len(), 1);
    assert_eq!((said(doc, copies[0], "TxtWidth"), said(doc, copies[0], "TxtHeight")), ("Width*1".into(), "Height*1".into()));
    assert!(!has_a_row(doc, 1, copies[0]));
}
