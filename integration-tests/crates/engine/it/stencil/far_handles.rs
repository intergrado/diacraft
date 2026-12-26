//! The handles whose place a spec's row gave as a length of the drawing over the size on paper, taken over the scale: each stands by its shape, and a drag of
//! it by a tenth of the shape's size moves that handle and nothing else of the shape, unless the words stand at it, which then go with it.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The mended handles that a person sees (a hidden one takes no drag): the master, the row, and whether the words stand at it.
const MENDED: [(&str, &str, bool); 41] = [
    ("crime-scene-outdoor.intersection", "Row_1", false),
    ("crime-scene-outdoor.intersection", "Row_2", false),
    ("crime-scene-outdoor.mini-pickup", "Row_2", true),
    ("crime-scene-outdoor.mini-van", "Row_2", true),
    ("crime-scene-outdoor.mini-van-top", "Row_2", true),
    ("crime-scene-outdoor.police-car", "Row_2", true),
    ("crime-scene-outdoor.sport-utility-vehicle", "Row_2", true),
    ("crime-scene-outdoor.streets", "Row_1", false),
    ("crime-scene-outdoor.streets", "Row_2", false),
    ("building-core.loading-dock", "Row_1", false),
    ("building-core-classic.loading-dock", "Row_1", false),
    ("crime-scene-outdoor.divider-lane", "Row_2", false),
    ("crime-scene-outdoor.divider-passing", "Row_1", false),
    ("crime-scene-outdoor.divider-passing", "Row_2", false),
    ("crime-scene-outdoor.streets", "Row_3", false),
    ("parking-roads-classic.intersection", "Row_2", false),
    ("parking-roads-classic.wrap-around-island", "Row_1", false),
    ("parking-roads-classic.wrap-around-island", "Row_2", false),
    ("parking-roads.corner-curb-3", "Row_2", false),
    ("parking-roads.intersection", "Row_2", false),
    ("parking-roads.wrap-around-island", "Row_1", false),
    ("parking-roads.wrap-around-island", "Row_2", false),
    ("ee-transmission-paths-classic.line-cable", "Row_1", false),
    ("ee-transmission-paths-classic.optical-fiber", "Row_1", false),
    ("ee-transmission-paths-classic.2-line-bus", "Row_2", false),
    ("ee-transmission-paths-classic.4-line-bus", "Row_2", false),
    ("ee-transmission-paths-classic.junction-crossing", "Row_1", false),
    ("ee-transmission-paths-classic.junction-crossing", "Row_2", false),
    ("ee-transmission-paths-classic.direction-of-flow", "Row_1", false),
    ("ee-transmission-paths-classic.direction-of-flow", "Row_2", false),
    ("ee-ic-components.switch-point", "Row_1", false),
    ("hvac-ductwork.junction", "Row_1", false),
    ("hvac-ductwork.miter-bend", "Row_3", false),
    ("hvac-ductwork.vav-box", "Row_3", false),
    ("hvac-ductwork.vav-box", "Row_4", false),
    ("parking-roads-classic.corner-curb-1", "Row_2", false),
    ("parking-roads-classic.corner-curb-2", "Row_2", false),
    ("parking-roads-classic.curb-with-ramp", "Row_2", false),
    ("parking-roads.corner-curb-1", "Row_2", false),
    ("parking-roads.corner-curb-2", "Row_2", false),
    ("parking-roads.curb-with-ramp", "Row_2", false),
];

/// The number a cell of the shape `id` holds.
fn number(s: &mut Session, id: u64, cell: &str) -> f64 {
    run(s, "sheet.cell", json!({ "page": 1, "id": id, "cell": cell }))["value"].as_f64().unwrap()
}

/// Every cell of the sheet of the shape `id`: its formula and its value.
fn cells(s: &mut Session, id: u64) -> BTreeMap<String, (Value, Value)> {
    let mut found = BTreeMap::new();
    let mut from = 0;
    loop {
        let read = run(s, "sheet.read", json!({ "page": 1, "id": id, "all": true, "from": from, "count": 2000 }));
        let lines = read["lines"].as_array().unwrap();
        for cell in lines.iter().filter_map(|line| line["cells"].as_array()).flatten() {
            if let Some(name) = cell["ref"].as_str() {
                found.insert(name.to_owned(), (cell["formula"].clone(), cell["value"].clone()));
            }
        }
        from += lines.len();
        if lines.is_empty() || read["more"].as_bool() != Some(true) {
            return found;
        }
    }
}

/// The handle `row` of the shape `id` as `shape.controls` tells it.
fn handle(s: &mut Session, id: u64, row: &str) -> Value {
    let read = run(s, "shape.controls", json!({ "page": 1, "id": id }));
    read["handles"].as_array().unwrap().iter().find(|handle| handle["row"] == row).cloned().unwrap_or_else(|| panic!("no handle {row}: {read}"))
}

fn picture(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    run(s, "file.export", json!({ "path": dir.path(name) }));
    dir.read(name)
}

/// What a drag of the handle `row` of `master` does that it should not: empty for a handle that moves by what it is dragged, on the axes it moves on,
/// and changes nothing else.
fn drag(master: &str, row: &str, words: bool, dir: &Dir) -> Vec<String> {
    let mut s = blank_session();
    let id = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 4.0 }))["id"].as_u64().unwrap();
    let (width, height) = (number(&mut s, id, "Width"), number(&mut s, id, "Height"));
    let (size, by) = (width.abs().max(height.abs()), 0.1 * width.abs().max(height.abs()));
    let before = handle(&mut s, id, row);
    let at = |held: &Value, key: &str| held[key].as_f64().unwrap();
    let mut wrong = Vec::new();
    let apart =
        (-at(&before, "local_x")).max(at(&before, "local_x") - width).max(-at(&before, "local_y")).max(at(&before, "local_y") - height).max(0.0);
    if apart > 4.0 * size {
        wrong.push(format!("{master} {row} stands {:.1} sizes off", apart / size));
    }
    let (sheet, drawn) = (cells(&mut s, id), picture(&mut s, dir, "before.svg"));
    run(&mut s, "shape.move_control", json!({ "page": 1, "id": id, "row": row, "dx": by, "dy": by }));
    let after = handle(&mut s, id, row);
    for (key, drags) in [("x", "drag_x"), ("y", "drag_y")] {
        let expected = at(&before, key) + if before[drags] == true { by } else { 0.0 };
        if (at(&after, key) - expected).abs() > 1e-6 {
            wrong.push(format!("{master} {row} {key} {} after a drag to {expected}", at(&after, key)));
        }
    }
    let own =
        |name: &str| name == format!("Controls.{row}") || name.starts_with(&format!("Controls.{row}.")) || (words && name.starts_with("TxtPin"));
    let now = cells(&mut s, id);
    for (name, held) in &sheet {
        if now.get(name) != Some(held) && !own(name) {
            wrong.push(format!("{master} {row} changed {name}: {held:?} to {:?}", now.get(name)));
        }
    }
    if !words && picture(&mut s, dir, "after.svg") != drawn {
        wrong.push(format!("{master} {row} changed the drawing"));
    }
    wrong
}

#[test]
fn a_drag_of_a_mended_handle_moves_that_handle_and_nothing_else() {
    let dir = Dir::new();
    let wrong: Vec<String> = MENDED.iter().flat_map(|&(master, row, words)| drag(master, row, words, &dir)).collect();
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}
