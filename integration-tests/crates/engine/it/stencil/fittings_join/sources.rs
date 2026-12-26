//! A drop of a part from another stencil than the built-in one joins and is cut in too: from the Document Stencil and from a stencil file.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::{SCALE, end, id, meet, put, tee, us};
use crate::run;

/// A drop of the master named `master` of `stencil`, with the pointer at (`x`, `y`) in drawing inches.
fn drop_of(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> Value {
    run(s, "shape.drop", json!({"stencil": stencil, "master": master, "page": 1, "x": x / SCALE, "y": y / SCALE}))
}

/// A bend by a drop of `stencil`, and a wye of it cut into a pipe: each as a drop of the built-in master.
fn joins_and_is_cut(s: &mut Session, stencil: &str) {
    let tee = tee(s);
    let answer = drop_of(s, stencil, "1/4 Bend", 99.6, 60.6);
    let bend = id(&answer);
    assert_eq!(answer["fitted"], json!({"end": 0, "to": tee, "to_end": 2, "size": "3 in", "swapped": true}), "{answer}");
    assert!(meet(s, (bend, 0), (tee, 2)));
    let pipe = put(s, "pipe", 40.0, 60.0);
    for (which, y) in [("begin", 108.0), ("end", 12.0)] {
        let target = json!({"x": 40.0 / SCALE, "y": y / SCALE});
        run(s, "connector.reconnect", json!({"id": pipe, "end": which, "page": 1, "target": target}));
    }
    let cut = drop_of(s, stencil, "Wye", 40.0, 60.0);
    let wye = id(&cut);
    assert_eq!(cut["split"]["cut"], json!(pipe), "{cut}");
    let added = u32::try_from(cut["split"]["added"].as_u64().unwrap_or_else(|| panic!("{cut}"))).unwrap();
    assert!(meet(s, (wye, 1), (pipe, 0)) && meet(s, (wye, 0), (added, 1)));
    near_end(s, pipe, (40.0, 64.8125));
    run(s, "edit.undo", json!({}));
    near_end(s, pipe, (40.0, 12.0));
}

fn near_end(s: &Session, pipe: u32, want: (f64, f64)) {
    let at = end(s, pipe, 0).0;
    assert!((at.0 - want.0).abs() < 0.0005 && (at.1 - want.1).abs() < 0.0005, "{at:?} is not {want:?}");
}

#[test]
fn a_part_dropped_from_the_document_stencil_joins_and_is_cut_in() {
    let mut s = us();
    // The masters come into the drawing with a first drop of each, far from what follows.
    for (kind, at) in [("quarter-bend", 140.0), ("wye", 170.0)] {
        put(&mut s, kind, at, 100.0);
    }
    joins_and_is_cut(&mut s, "document");
}

#[test]
fn a_part_dropped_from_a_stencil_file_joins_and_is_cut_in() {
    let mut s = us();
    let stencil = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.copy_to", json!({"from": "dwv-fittings", "masters": ["1/4 Bend", "Wye"], "stencil": stencil}));
    joins_and_is_cut(&mut s, &stencil);
}
