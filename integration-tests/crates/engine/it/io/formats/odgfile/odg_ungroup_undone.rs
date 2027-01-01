//! **An Ungroup of a turned or flipped group is undone after a save, and the drawing is saved again.** The members took the turn of the group with them, and the file's data of each said so. Back in the group a
//! member has no turn of its own, and its element says the group's.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::pinned;
use crate::support::odg_build::{Dir, open_bytes_in};

type Step = (&'static str, Value);

/// The pose of a shape, by its `ID`: how it is turned, and whether it is flipped in x and in y.
type Pose = (u32, [i64; 3]);

/// What is done to the group 3, or to its members before they are grouped.
fn turns() -> [Vec<Step>; 5] {
    let turned = |id: u32, angle: f64| -> Step { ("shape.rotate", json!({ "ids": [id], "angle": angle })) };
    let flipped = |id: u32, axis: &str| -> Step { ("shape.flip", json!({ "ids": [id], "axis": axis })) };
    [
        vec![],
        vec![turned(3, 30.0)],
        vec![flipped(3, "horizontal")],
        vec![turned(3, 90.0), flipped(3, "vertical")],
        vec![flipped(3, "horizontal"), flipped(3, "vertical"), turned(3, 200.0)],
    ]
}

/// The pose of each shape, a group before its members.
fn poses(s: &Session) -> Vec<Pose> {
    let shapes = &s.document().unwrap().pages.get(0).unwrap().shapes;
    let all = shapes.iter().flat_map(|shape| std::iter::once(shape).chain(shape.children.iter()));
    all.map(|shape| {
        let of = |cell: &str| shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
        (shape.id, ["Angle", "FlipX", "FlipY"].map(|cell| (of(cell) * 1e6).round() as i64))
    })
    .collect()
}

/// Runs `command`, saves, and holds the file against the session.
#[track_caller]
fn saved(dir: &Dir, s: &mut Session, (command, params): Step, what: &str) -> Vec<Pose> {
    run(s, command, params);
    save(s);
    let shown = poses(s);
    assert_eq!(poses(&open_bytes_in(dir, "b.odg", &dir.read("a.odg"))), shown, "{what}, {command}");
    shown
}

#[test]
fn an_ungroup_that_is_undone_after_a_save_is_saved_and_the_members_have_no_turn_of_their_own() {
    let of_a_master = |master: &str, x: f64| -> Step { ("shape.drop", json!({ "stencil": "basic", "master": master, "page": 1, "x": x, "y": 3.0 })) };
    let drawn = |x: f64| -> Step { ("shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 1.0], [x + 1.0, 2.0]] })) };
    let turned_before = vec![
        of_a_master("rectangle", 2.0),
        of_a_master("ellipse", 4.0),
        ("shape.rotate", json!({ "ids": [1], "angle": 20.0 })),
        ("shape.flip", json!({ "ids": [2], "axis": "horizontal" })),
    ];
    for members in [vec![of_a_master("rectangle", 2.0), of_a_master("ellipse", 4.0)], vec![drawn(2.0), drawn(4.0)], turned_before] {
        for turns in turns() {
            let what = format!("{members:?} {turns:?}");
            let dir = Dir::new();
            let mut made = pinned();
            for (command, params) in members.iter().chain([&("shape.group", json!({ "ids": [1, 2] }))]).chain(&turns) {
                run(&mut made, command, params.clone());
            }
            run(&mut made, "file.save_as", json!({ "path": dir.path("made.odg") }));
            let mut s = open_bytes_in(&dir, "a.odg", &dir.read("made.odg"));
            let grouped = poses(&s);
            let apart = saved(&dir, &mut s, ("shape.ungroup", json!({ "ids": [3] })), &what);
            assert_eq!(saved(&dir, &mut s, ("edit.undo", json!({})), &what), grouped, "{what}");
            assert_eq!(saved(&dir, &mut s, ("edit.redo", json!({})), &what), apart, "{what}");
        }
    }
}
