//! The words of the Road Divider and of the Sidewalk ramps stand below the shape, under the middle of its width and clear of it, on a page of any scale.
//! Their text is locked against editing.

use diacraft_engine::Session;
use serde_json::json;

use crate::{blank_session, run};

const MASTERS: [&str; 3] = ["parking-roads.road-divider", "parking-roads.sidewalk-ramp", "parking-roads-classic.sidewalk-ramp"];

/// Each page of V3: its drawing length for 1 of paper, and how far the middle of the words stands below the lower edge, in millimetres of paper.
const PAGES: [(f64, f64); 3] = [(1.0, 2.12), (500.0, 2.12), (100.0, 4.74)];

const MM: f64 = 25.4;

/// The number a cell of the shape `id` holds.
fn number(s: &mut Session, id: u64, cell: &str) -> f64 {
    run(s, "sheet.cell", json!({ "page": 1, "id": id, "cell": cell }))["value"].as_f64().unwrap()
}

/// `master` dropped on a page of 1:`scale`.
fn dropped(master: &str, scale: f64) -> (Session, u64) {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "mm", "drawing": scale, "drawing_unit": "mm" }));
    let id = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0 * scale, "y": 4.0 * scale }))["id"].as_u64().unwrap();
    (s, id)
}

#[test]
fn the_words_of_the_road_divider_and_the_sidewalk_ramps_stand_clear_below_the_middle_of_the_shape() {
    let mut wrong = Vec::new();
    for master in MASTERS {
        for (scale, below) in PAGES {
            let (mut s, id) = dropped(master, scale);
            run(&mut s, "shape.protect", json!({ "page": 1, "ids": [id], "locks": { "text_edit": false } }));
            run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": "Word" }));
            let paper = |drawing: f64| drawing / scale * MM;
            let (x, y) = (number(&mut s, id, "TxtPinX"), number(&mut s, id, "TxtPinY"));
            let off = paper(x - number(&mut s, id, "Width") / 2.0);
            let apart = -paper(y);
            if off.abs() > 0.01 || (apart - below).abs() > 0.1 {
                wrong.push(format!("{master} at 1:{scale}: the words stand {apart:.2} mm below the edge and {off:.2} mm off the middle"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_text_of_the_road_divider_and_the_sidewalk_ramps_is_locked_against_editing() {
    for master in MASTERS {
        let (mut s, id) = dropped(master, 1.0);
        assert!((number(&mut s, id, "LockTextEdit") - 1.0).abs() < 1.0e-9, "{master}");
        assert!(s.execute("shape.set_text", &json!({ "page": 1, "id": id, "text": "Word" })).is_err(), "{master}: its locked text takes words");
    }
}
