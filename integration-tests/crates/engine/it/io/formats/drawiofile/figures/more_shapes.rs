//! More of the shapes draw.io draws itself, opened, saved and opened again: by their name, with the values that drew them; and resized with the measures that stay in px.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};
use serde_json::json;

use crate::check_session;
use crate::io::formats::drawiofile::drawio_library::{cell_of, file_of, lab, named, number, opened, saved, text, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::run;

/// The most used of them in public drawings.
const FIRST: [&str; 16] = [
    "actor",
    "component",
    "message",
    "ext",
    "plus",
    "lollipop",
    "datastore",
    "startState",
    "offPageConnector",
    "endState",
    "delay",
    "or",
    "isoRectangle",
    "note2",
    "dimension",
    "xor",
];

/// Cells of the other names, and of those whose values a save writes back: the style, and what stands in the saved style.
const OTHERS: [(&str, &[(&str, &str)]); 36] = [
    ("shape=isoCube;", &[]),
    ("shape=isoCube2;isoAngle=25;", &[("isoAngle", "25")]),
    ("shape=requires;size=14;inset=4;", &[("size", "14"), ("inset", "4")]),
    ("shape=requiredInterface;", &[]),
    ("shape=providedRequiredInterface;inset=5;", &[("inset", "5")]),
    ("shape=umlDestroy;", &[]),
    ("shape=umlBoundary;", &[]),
    ("ellipse;shape=umlControl;", &[("perimeter", "ellipsePerimeter")]),
    ("ellipse;shape=umlEntity;", &[("perimeter", "ellipsePerimeter")]),
    ("shape=loopLimit;size=12;rounded=1;", &[("size", "12"), ("rounded", "1")]),
    ("shape=manualInput;size=14;boundedLbl=1;", &[("size", "14"), ("boundedLbl", "1")]),
    ("shape=orEllipse;perimeter=ellipsePerimeter;", &[("perimeter", "ellipsePerimeter")]),
    ("shape=sumEllipse;", &[]),
    ("shape=lineEllipse;", &[]),
    ("shape=tapeData;", &[]),
    ("shape=crossbar;", &[]),
    ("shape=tape;size=0.7;boundedLbl=1;", &[("size", "0.7"), ("boundedLbl", "1")]),
    ("shape=switch;", &[]),
    ("shape=corner;dx=30;dy=8;", &[("dx", "30"), ("dy", "8")]),
    ("shape=tee;dx=30;dy=8;", &[("dx", "30"), ("dy", "8")]),
    ("shape=cross;size=0.5;", &[("size", "0.5")]),
    ("shape=display;size=0.4;", &[("size", "0.4")]),
    ("shape=dataStorage;fixedSize=1;size=8;", &[("fixedSize", "1"), ("size", "8")]),
    ("shape=collate;", &[]),
    ("shape=sortShape;", &[]),
    ("shape=associativeEntity;", &[]),
    ("shape=process2;size=0.2;", &[("size", "0.2")]),
    ("shape=internalStorage;dx=12;dy=9;", &[("dx", "12"), ("dy", "9")]),
    ("shape=umlState;rounded=1;arcSize=0.3;", &[("rounded", "1"), ("arcSize", "0.3")]),
    ("shape=umlState;umlStateSymbol=collapseState;", &[("umlStateSymbol", "collapseState")]),
    ("shape=umlState;umlStateConnection=connPointRefExit;", &[("umlStateConnection", "connPointRefExit")]),
    ("shape=ext;double=1;margin=4;", &[("double", "1"), ("margin", "4")]),
    ("shape=datastore;strokeWidth=3;", &[("strokeWidth", "3")]),
    ("shape=dimension;strokeWidth=3;", &[("strokeWidth", "3")]),
    ("shape=transparent;", &[]),
    ("shape=plus;rounded=1;", &[("rounded", "1")]),
];

/// The `Geometry` sections of a shape's own sheet, in order.
fn own_geometry(shape: &Shape) -> Vec<Arc<Section>> {
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect()
}

fn opens_saves_and_opens_the_same(name: &str, style: &str, written: &[(&str, &str)]) {
    let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "Text", 100.0, 100.0, 120.0, 80.0)));
    let doc = s.document().unwrap();
    let first = named(doc);
    assert_eq!(first.len(), 1, "{style}");
    let xml = saved(doc);
    let cell = cell_of(doc);
    let out = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{out}");
    assert!(!out.contains("stencil("), "{out}");
    for (key, value) in written {
        assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(*value), "{style}: {out}");
    }
    let back = reopen(&xml);
    let again = named(&back);
    assert_eq!(again.len(), 1, "{style}");
    assert_eq!(user(&again[0], "drawio_shape").as_deref(), Some(name));
    assert_eq!(user(&again[0], "drawio_library_values"), user(&first[0], "drawio_library_values"), "{style}");
    assert_eq!(text(&again[0]), "Text");
    assert_eq!(own_geometry(&again[0]), own_geometry(&first[0]), "{style}: the same outline");
    assert_eq!(check_session(&s), Ok(()));
}

fn name_of(style: &str) -> &str {
    style.split("shape=").nth(1).and_then(|rest| rest.split(';').next()).unwrap()
}

#[test]
fn the_most_used_shapes_are_saved_by_their_names_and_open_the_same() {
    for name in FIRST {
        opens_saves_and_opens_the_same(name, &format!("shape={name};whiteSpace=wrap;html=1;"), &[]);
    }
}

#[test]
fn the_other_shapes_are_saved_by_their_names_and_values_and_open_the_same() {
    for (style, written) in OTHERS {
        opens_saves_and_opens_the_same(name_of(style), &format!("{style}whiteSpace=wrap;html=1;"), written);
    }
}

/// A `Geometry` section as px from the left of the box: the `X` of each row, and of an `Ellipse`, whose `X` is its centre, the `A` of the point on its right.
fn xs(shape: &Shape, section: usize) -> Vec<f64> {
    own_geometry(shape)[section]
        .rows
        .iter()
        .filter_map(|row| {
            let cell = if row.row_type.as_deref() == Some("Ellipse") { "A" } else { "X" };
            row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
        })
        .map(|x| x * 100.0)
        .collect()
}

/// A shape made twice as wide keeps what draw.io keeps in px: the jetties of a component, the fold of a note and the rim of an end state.
#[test]
fn a_resized_shape_keeps_its_px() {
    for (name, section) in [("component", 1), ("note2", 1), ("endState", 0)] {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", &format!("shape={name};"), "", 100.0, 100.0, 100.0, 80.0)));
        let (id, page) = super::round_trip::first_shape(&s);
        let before = named(s.document().unwrap())[0].clone();
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Width", "formula": "2"}));
        let after = named(s.document().unwrap())[0].clone();
        assert_eq!(number(&after, "Width"), 2.0);
        let (old, new) = (xs(&before, section), xs(&after, section));
        assert_eq!(old.len(), new.len(), "{name}");
        for (a, b) in old.iter().zip(&new) {
            // A place at a distance in px from the left or from the right of the box keeps it.
            assert!((a - b).abs() < 1e-6 || ((100.0 - a) - (200.0 - b)).abs() < 1e-6, "{name}: {old:?} became {new:?}");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A new line weight is no new outline: the shape is saved by its name, with the weight.
#[test]
fn a_new_line_weight_does_not_make_the_shape_a_stencil() {
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=dimension;strokeWidth=3;", "", 100.0, 100.0, 120.0, 80.0)));
    let (id, page) = super::round_trip::first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "LineWeight", "formula": "0.05"}));
    let doc = s.document().unwrap();
    let out = style_of(&saved(doc), &cell_of(doc));
    assert!(out.contains("shape=dimension") && !out.contains("stencil("), "{out}");
    let cell = cell_of(doc);
    assert_eq!(key_of(&saved(doc), &cell, "strokeWidth").as_deref(), Some("5"), "{out}");
}

/// The inner box of an `ext` with `double=1` takes the line alone, and after a move the shape goes back by its name and keys.
#[test]
fn a_double_ext_takes_the_line_alone_and_goes_back_by_its_name_after_a_move() {
    for style in ["shape=ext;double=1;", "shape=ext;rounded=1;double=1;"] {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "Text", 100.0, 100.0, 120.0, 80.0)));
        let first = named(s.document().unwrap());
        assert_eq!(first.len(), 1, "{style}");
        let sections = own_geometry(&first[0]);
        assert_eq!(sections.len(), 2, "{style}: the outer box and the inner box");
        let no_fill = sections[1].cells.get("NoFill").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
        assert_eq!(no_fill, Some(1.0), "{style}: the inner box takes the line alone");
        let (id, page) = super::round_trip::first_shape(&s);
        run(&mut s, "shape.move", json!({"ids": [id], "page": page, "dx": 1.0, "dy": 0.5}));
        let doc = s.document().unwrap();
        let xml = saved(doc);
        let cell = cell_of(doc);
        let out = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("ext"), "{style}: {out}");
        assert_eq!(key_of(&xml, &cell, "double").as_deref(), Some("1"), "{style}: {out}");
        assert!(!out.contains("stencil("), "{style}: {out}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{style}");
        assert_eq!(own_geometry(&again[0]), sections, "{style}: the same outline");
        assert_eq!(check_session(&s), Ok(()), "{style}");
    }
}
