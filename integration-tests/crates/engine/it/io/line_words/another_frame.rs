//! A connector that another program laid out anew: a level frame as wide as the way across and as high as the way up, a quarter of an inch wide for an upright line, with a height below zero for one
//! that goes down. The label stands at the middle of its line, level and in one piece, and the drawing can be worked on and saved again.

use serde_json::json;

use super::*;
use crate::support::native_common::opened;

/// The drawing of the file `name` with its connector in the frame another program gives it, and the formulas of its block worked out again, written as the file `to`.
fn laid_out_anew(dir: &Dir, name: &str, to: &str) {
    let mut doc = in_the_file(dir, name);
    let [x0, y0, x1, y1] = ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| number(&doc, LINE, cell));
    let side = |way: f64| if way.abs() < 0.25 { 0.25 } else { way };
    let (width, height) = (side(x1 - x0), side(y1 - y0));
    let place = stands(&doc, LINE).0;
    let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let frame = [
        ("Angle", 0.0),
        ("Width", width),
        ("Height", height),
        ("LocPinX", width / 2.0),
        ("LocPinY", height / 2.0),
        ("PinX", middle.0),
        ("PinY", middle.1),
    ];
    for (cell, n) in frame.into_iter().chain([("TxtPinX", place.0 - middle.0 + width / 2.0), ("TxtPinY", place.1 - middle.1 + height / 2.0)]) {
        put(&mut doc, cell, n, false);
    }
    for (cell, unit) in [("TxtWidth", "in"), ("TxtHeight", "in"), ("TxtAngle", "rad"), ("TxtLocPinX", "in"), ("TxtLocPinY", "in")] {
        let formula = said(&doc, LINE, cell);
        let n = if formula.parse::<f64>().is_ok() { formula.parse().unwrap() } else { worked_out(dir, &doc, &formula, unit) };
        put(&mut doc, cell, n, true);
    }
    dir.write(to, &diacraft_vsdx::write(&doc, None).unwrap());
}

/// The block of the label is as large as its words on one line, and stands at `wanted`.
#[track_caller]
fn assert_whole(what: &str, doc: &Document, wanted: ((f64, f64), f64)) {
    assert_stands(what, stands(doc, LINE), wanted);
    let (width, height) = (number(doc, LINE, "TxtWidth"), number(doc, LINE, "TxtHeight"));
    assert!(width > 0.2 && width < 0.6 && height > 0.1 && height < 0.4, "{what}: a block of {width} by {height} in for a word on one line");
}

#[test]
fn a_label_stays_level_and_whole_at_the_middle_of_its_line_whichever_way_it_goes() {
    let dir = Dir::new();
    for style in STYLES {
        for (way, at) in WAYS {
            let mut s = joined_before(at, "Yes");
            run(&mut s, "connector.style", json!({ "ids": [LINE], "style": style }));
            let wanted = (stands(s.document().unwrap(), LINE).0, 0.0);
            save_as(&dir, &mut s, "a.vsdx");
            laid_out_anew(&dir, "a.vsdx", "b.vsdx");
            let what = format!("{style}, {way}");
            assert_whole(&what, &in_the_file(&dir, "b.vsdx"), wanted);
            let opened = opened(&dir.path("b.vsdx"));
            let doc = opened.document().unwrap();
            assert_whole(&format!("{what}, opened here"), doc, wanted);
            assert!(goes_by_the_words(&said(doc, LINE, "TxtWidth")) && !has_a_row(doc, 1, LINE), "{what}: the block of the file stays");
        }
    }
}

#[test]
fn a_connector_that_comes_back_can_be_worked_on_and_saved_in_each_format() {
    let dir = Dir::new();
    for (way, at) in WAYS {
        let mut s = joined_before(at, "Yes");
        save_as(&dir, &mut s, "a.vsdx");
        laid_out_anew(&dir, "a.vsdx", "b.vsdx");
        let edits = [
            ("shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.75 })),
            ("connector.reverse_ends", json!({ "id": LINE })),
            ("text.block_move", json!({ "id": LINE, "dx": 0.3, "dy": 0.25 })),
        ];
        for (command, params) in edits {
            let mut s = opened(&dir.path("b.vsdx"));
            run(&mut s, command, params);
            let what = format!("{way}, {command}");
            let wanted = stands(s.document().unwrap(), LINE);
            assert_whole(&what, s.document().unwrap(), (wanted.0, 0.0));
            for name in ["c.diacraft", "c.odg", "c.vsdx"] {
                save_as(&dir, &mut s, name);
                let again = opened(&dir.path(name));
                let found = stands(again.document().unwrap(), LINE);
                let near = |a: f64, b: f64| (a - b).abs() < 1e-3;
                assert!(
                    near(found.0.0, wanted.0.0) && near(found.0.1, wanted.0.1) && near(found.1.sin(), 0.0) && found.1.cos() > 0.0,
                    "{what}, {name}: {found:?} and not {wanted:?}"
                );
            }
        }
    }
}

#[test]
fn a_second_trip_there_and_back_changes_nothing() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "Approved by the head of the department");
    save_as(&dir, &mut s, "a.vsdx");
    laid_out_anew(&dir, "a.vsdx", "b.vsdx");
    let mut once = opened(&dir.path("b.vsdx"));
    save_as(&dir, &mut once, "c.vsdx");
    laid_out_anew(&dir, "c.vsdx", "d.vsdx");
    let twice = opened(&dir.path("d.vsdx"));
    for name in ["Angle", "Width", "Height", "TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"] {
        assert_eq!(said(twice.document().unwrap(), LINE, name), said(once.document().unwrap(), LINE, name), "{name}");
    }
}
