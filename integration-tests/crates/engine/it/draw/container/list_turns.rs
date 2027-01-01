//! A list and its rows turned and flipped (`docs/commands/containers.md`, "A list turns with its rows"): the rows are one body with the list, whether a command turns or flips the list
//! or the group it is in, and a classifier list that is turned with its rows is laid out in its own frame.
//!
//! Where a row stands "in the list" is measured along the list's own bottom and left sides from its first corner, on each of the row's four corners, so that a row that did not turn, or
//! was mirrored the other way, stands somewhere else.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::{dropped, items};
use crate::draw::container::lanes::swimlane::made;
use crate::draw::shapes::edit::{doc, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// How near two places in inches are to be one.
const NEAR: f64 = 1.0e-6;

/// The masters a drop fills with rows, and the classifier lists: each with the place it is dropped at.
const LISTS: [&str; 14] = [
    "ui-controls.list-box",
    "ui-controls.tree-control",
    "ui-toolbars.menu-bar",
    "ui-toolbars.drop-down-menu",
    "ui-dialogs.tab-bar",
    "ui-dialogs.status-bar",
    "todo-list.task-list",
    "uml-class.class",
    "uml-class.interface",
    "uml-class.enumeration",
    "uml-sequence.alternative-fragment",
    "idef1x.entity",
    "crows-foot.entity-with-attributes",
    "uml-database.entity",
];

const OPS: [Op; 5] = [Op::Turn90, Op::Turn30, Op::FlipAcross, Op::FlipDown, Op::GroupTurn];

const EDITS: [Edit; 6] = [
    ("a row added by command", |s, list| {
        let new = dropped(s, "uml-class.member", 7.5, 2.0);
        run(s, "list.insert", json!({"list": list, "ids": [new]}));
    }),
    ("a row taken away", |s, list| {
        let first = items(s, list)[0];
        run(s, "shape.delete", json!({"ids": [first]}));
    }),
    ("a row moved", |s, list| {
        let last = *items(s, list).last().unwrap();
        run(s, "list.reorder", json!({"list": list, "ids": [last], "at": 1}));
    }),
    ("a row resized", |s, list| {
        let first = items(s, list)[0];
        run(s, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "Height", "formula": "12 mm"}));
    }),
    ("a row's text edited", |s, list| {
        let first = items(s, list)[0];
        run(s, "shape.set_text", json!({"id": first, "text": "one\ntwo\nthree\nfour"}));
    }),
    ("a row dropped on the list", |s, list| {
        let c = corners(s, list);
        let (x, y) = (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0);
        dropped(s, "uml-class.member", x, y);
    }),
];

/// What is done to a list.
#[derive(Clone, Copy, Debug)]
enum Op {
    Turn90,
    Turn30,
    FlipAcross,
    FlipDown,
    GroupTurn,
}

type Point = (f64, f64);

type Box4 = [Point; 4];

/// A row added, taken away, moved, resized and typed in: each leaves a turned Class as it leaves an upright one, seen in the list's own frame.
type Edit = (&'static str, fn(&mut Session, u32));

fn corners(s: &Session, id: u32) -> Box4 {
    shape_corners(doc(s), 1, id).unwrap()
}

/// The corners of each of `rows` along the list's own sides, from its first corner.
fn body(s: &Session, list: u32, rows: &[u32]) -> Vec<Box4> {
    let c = corners(s, list);
    let unit = |a: Point, b: Point| {
        let (x, y) = (b.0 - a.0, b.1 - a.1);
        let length = x.hypot(y);
        (x / length, y / length)
    };
    let (ex, ey) = (unit(c[0], c[1]), unit(c[0], c[3]));
    let seen = |p: Point| {
        let (x, y) = (p.0 - c[0].0, p.1 - c[0].1);
        (x * ex.0 + y * ex.1, x * ey.0 + y * ey.1)
    };
    rows.iter().map(|row| corners(s, *row).map(seen)).collect()
}

fn same(a: &[Box4], b: &[Box4]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < NEAR && (p.1 - q.1).abs() < NEAR))
}

fn assert_same(a: &[Box4], b: &[Box4], what: &str) {
    assert!(same(a, b), "{what}: the rows do not stand where they did in the list\n  {a:?}\n  {b:?}");
}

/// The command of `op` on the list `list`, and, for a turn of the group it is in, the grouping that comes first.
fn act(s: &mut Session, list: u32, op: Op) -> Result<Json, String> {
    let (command, params) = match op {
        Op::Turn90 => ("shape.rotate", json!({"ids": [list], "by": 90.0})),
        Op::Turn30 => ("shape.rotate", json!({"ids": [list], "by": 30.0})),
        Op::FlipAcross => ("shape.flip", json!({"ids": [list], "axis": "horizontal"})),
        Op::FlipDown => ("shape.flip", json!({"ids": [list], "axis": "vertical"})),
        Op::GroupTurn => {
            let group = s.execute("shape.group", &json!({"ids": [list]})).map_err(|e| e.to_string())?["id"].as_u64().unwrap();
            ("shape.rotate", json!({"ids": [group], "by": 30.0}))
        }
    };
    s.execute(command, &params).map_err(|e| e.to_string())
}

/// What became of the rows of the list that `make` makes when `op` is done to it.
fn outcome(make: &dyn Fn() -> (Session, u32), op: Op) -> String {
    let (mut s, list) = make();
    let rows = items(&mut s, list);
    if rows.is_empty() {
        return "no rows".into();
    }
    let before = body(&s, list, &rows);
    let angle = num(doc(&s), list, "Angle");
    match act(&mut s, list, op) {
        Err(_) => "refused".into(),
        Ok(_) => {
            // A turn that wrote nothing is no turn: the group's case turns the group, not the list.
            let turned = matches!(op, Op::GroupTurn) || (num(doc(&s), list, "Angle") - angle).abs() > NEAR || !matches!(op, Op::Turn90 | Op::Turn30);
            assert!(turned, "{op:?}: the list did not turn");
            assert_eq!(check_session(&s), Ok(()));
            if same(&before, &body(&s, list, &rows)) { "with it".into() } else { "ROWS STAY".into() }
        }
    }
}

fn dropped_list(master: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = dropped(&mut s, master, 4.0, 6.0);
    (s, id)
}

/// The list of lanes of a flowchart or a pool made as the person makes one.
fn lanes_of_a_flowchart() -> (Session, u32) {
    let (mut s, r) = made("horizontal");
    let lane = r["lanes"][0].as_u64().unwrap();
    let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let list = ids.into_iter().find(|id| items(&mut s, *id).iter().any(|item| u64::from(*item) == lane)).unwrap();
    (s, list)
}

fn lanes_of_a_pool() -> (Session, u32) {
    let mut s = blank_session();
    let frame = dropped(&mut s, "bpmn.pool", 4.0, 6.0);
    let list = items(&mut s, frame);
    let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let lanes = ids.into_iter().chain(list).find(|id| !items(&mut s, *id).is_empty()).unwrap();
    (s, lanes)
}

/// The table of every kind of list under every turn and flip: a row stays behind nowhere. It is printed, for the report.
#[test]
fn the_table_of_lists_under_turns_and_flips_has_no_row_that_stays_behind() {
    let mut table = String::from("| List | Turn 90 | Turn 30 | Flip across | Flip down | Group turned |\n|---|---|---|---|---|---|\n");
    let mut behind = Vec::new();
    let mut add = |name: &str, make: &dyn Fn() -> (Session, u32)| {
        let cells: Vec<String> = OPS.iter().map(|op| outcome(make, *op)).collect();
        for (op, cell) in OPS.iter().zip(&cells) {
            if cell == "ROWS STAY" {
                behind.push(format!("{name}: {op:?}"));
            }
        }
        table.push_str(&format!("| {name} | {} |\n", cells.join(" | ")));
    };
    for master in LISTS {
        add(master, &|| dropped_list(master));
    }
    add("flowchart lanes", &lanes_of_a_flowchart);
    add("BPMN pool lanes", &lanes_of_a_pool);
    println!("{table}");
    assert!(behind.is_empty(), "{behind:#?}\n{table}");
}

/// The list box and the tree control turn by 30 and 90 degrees with their rows: the rows are turned by as much, and the turn is one undo step.
#[test]
fn a_turned_list_takes_its_rows_with_it_in_one_undo_step() {
    for master in ["ui-controls.list-box", "ui-controls.tree-control", "ui-toolbars.menu-bar"] {
        for by in [30.0, 90.0, 180.0, -45.0] {
            let (mut s, list) = dropped_list(master);
            let rows = items(&mut s, list);
            assert!(!rows.is_empty(), "{master}");
            let before = body(&s, list, &rows);
            let was = doc(&s).clone();
            let steps = s.history().unwrap().undo_len();
            let done = run(&mut s, "shape.rotate", json!({"ids": [list], "by": by}));
            assert_eq!(done["rotated"], 1, "{master}: the rows are not counted");
            assert_same(&before, &body(&s, list, &rows), &format!("{master} by {by}"));
            for row in &rows {
                assert!((num(doc(&s), *row, "Angle") - num(doc(&s), list, "Angle")).abs() < NEAR, "{master} by {by}: row {row}");
            }
            assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{master} by {by}: one step");
            run(&mut s, "edit.undo", json!({}));
            assert!(*doc(&s) == was, "{master} by {by}: undo");
        }
    }
}

/// A flip across and down mirrors the rows with their list, and undo is one step.
#[test]
fn a_flipped_list_mirrors_its_rows_with_it_in_one_undo_step() {
    for axis in ["horizontal", "vertical"] {
        let (mut s, list) = dropped_list("ui-controls.tree-control");
        let rows = items(&mut s, list);
        let before = body(&s, list, &rows);
        let was = doc(&s).clone();
        let done = run(&mut s, "shape.flip", json!({"ids": [list], "axis": axis}));
        assert_eq!(done["flipped"], 1, "{axis}: the rows are not counted");
        assert_same(&before, &body(&s, list, &rows), axis);
        run(&mut s, "edit.undo", json!({}));
        assert!(*doc(&s) == was, "{axis}: undo");
    }
}

/// A connector glued to a row stays glued when the list is flipped with it, whether the row is named or goes along with its list, and one glued to a shape that is not flipped lets go
/// (`docs/commands/shapes.md`).
#[test]
fn a_connector_glued_to_a_row_stays_glued_when_the_list_is_flipped_with_it() {
    let glued = |s: &Session, line: u32| doc(s).page(1).unwrap().connects.iter().filter(|c| c.from_sheet == line).count();
    for master in ["ui-controls.list-box", "ui-controls.tree-control", "ui-toolbars.menu-bar", "ui-dialogs.tab-bar"] {
        for (what, rows_named, other_named, ends) in
            [("all named", true, true, 2), ("the row not named", false, true, 2), ("one end stays", true, false, 0)]
        {
            for axis in ["horizontal", "vertical"] {
                let (mut s, list) = dropped_list(master);
                let rows = items(&mut s, list);
                let other = dropped(&mut s, "ui-controls.button", 7.5, 2.0);
                let made = run(&mut s, "connector.add", json!({"from": {"id": rows[0]}, "to": {"id": other}}));
                let line = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
                assert_eq!(glued(&s, line), 2, "{master}");
                let mut ids = vec![list, line];
                ids.extend(rows.iter().filter(|_| rows_named));
                ids.extend(other_named.then_some(other));
                let before = body(&s, list, &rows);
                let done = run(&mut s, "shape.flip", json!({"ids": ids, "axis": axis}));
                assert_eq!(glued(&s, line), ends, "{master}, {what}, {axis}: {done}");
                assert_eq!(done.get("notes").is_some(), ends == 0, "{master}, {what}, {axis}: {done}");
                assert_same(&before, &body(&s, list, &rows), &format!("{master}, {what}, {axis}"));
                assert_eq!(check_session(&s), Ok(()), "{master}, {what}, {axis}");
            }
        }
    }
}

/// The rotation handle turns to an angle and a set turns about a point: the rows go as the list goes, and a list selected with its rows is the same body.
#[test]
fn rows_go_with_their_list_for_an_angle_a_point_and_a_selection_that_names_them_too() {
    let (mut s, list) = dropped_list("ui-controls.list-box");
    let rows = items(&mut s, list);
    let before = body(&s, list, &rows);
    run(&mut s, "shape.rotate", json!({"ids": [list], "angle": 45.0}));
    assert_same(&before, &body(&s, list, &rows), "to an angle");
    run(&mut s, "shape.rotate", json!({"ids": [list], "by": 60.0, "about": {"x": 1.0, "y": 1.0}}));
    assert_same(&before, &body(&s, list, &rows), "about a point");
    let mut all = vec![list];
    all.extend(&rows);
    run(&mut s, "shape.rotate", json!({"ids": all, "angle": 10.0}));
    assert_same(&before, &body(&s, list, &rows), "rows named too, to an angle");
    run(&mut s, "shape.rotate", json!({"ids": all, "by": 30.0}));
    assert_same(&before, &body(&s, list, &rows), "rows named too, by an angle");
    run(&mut s, "shape.flip", json!({"ids": all, "axis": "horizontal"}));
    assert_same(&before, &body(&s, list, &rows), "rows named too, flipped");
}

/// A list that its own lock holds and whose rows are free stays where it is when all are flipped: the rows go with their list, the answer names the locked list, and a row
/// named alone still flips.
#[test]
fn a_locked_list_keeps_its_rows_when_all_are_flipped() {
    for axis in ["horizontal", "vertical"] {
        let (mut s, list) = dropped_list("ui-controls.list-box");
        let rows = items(&mut s, list);
        assert!(!rows.is_empty(), "the list has rows");
        run(&mut s, "shape.protect", json!({"ids": [list], "locks": {"rotate": true}}));
        let ids: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert!(ids.contains(&list) && rows.iter().all(|row| ids.contains(row)), "{axis}: every shape is named");
        let before = doc(&s).clone();
        let done = run(&mut s, "shape.flip", json!({"ids": ids, "axis": axis}));
        assert_eq!(done["flipped"], 0, "{axis}: {done}");
        assert!(*doc(&s) == before, "{axis}: the list and its rows stayed where they were: {done}");
        let locked: Vec<u64> = done["locked"].as_array().map(|n| n.iter().filter_map(Json::as_u64).collect()).unwrap_or_default();
        assert_eq!(locked, [u64::from(list)], "{axis}: the answer names the locked list: {done}");
        let row = rows[0];
        let cell = if axis == "horizontal" { "FlipX" } else { "FlipY" };
        let was = num(doc(&s), row, cell);
        let flipped = run(&mut s, "shape.flip", json!({"ids": [row], "axis": axis}));
        assert_eq!(flipped["flipped"], 1, "{axis}: a row named alone flips: {flipped}");
        assert_ne!(num(doc(&s), row, cell), was, "{axis}: a row named alone flips");
    }
}

/// A row a locked layer holds cannot go with its list, so the turn and the flip are refused and nothing changes.
#[test]
fn a_row_on_a_locked_layer_refuses_the_turn_and_the_flip_of_its_list() {
    let (mut s, list) = dropped_list("ui-controls.list-box");
    let rows = items(&mut s, list);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Rows"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [rows[1]], "layers": ["Rows"]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Rows", "lock": true}));
    let was = doc(&s).clone();
    for (command, params) in [("shape.rotate", json!({"ids": [list], "by": 30.0})), ("shape.flip", json!({"ids": [list], "axis": "horizontal"}))] {
        let refused = s.execute(command, &params).unwrap_err().to_string();
        assert!(refused.contains("locked") && refused.contains(&format!("shape {}", rows[1])), "{command}: {refused}");
        assert!(*doc(&s) == was, "{command}: nothing changed");
    }
}

/// The turned list box comes back turned, with its rows in their places, from each of the four formats a drawing is saved in. A draw.io diagram has no list ties, so its shapes are
/// compared where they stand.
#[test]
fn a_turned_list_and_its_rows_come_back_from_the_four_formats() {
    for ext in ["diacraft", "vsdx", "odg", "drawio"] {
        let (mut s, list) = dropped_list("ui-controls.list-box");
        let rows = items(&mut s, list);
        let upright = body(&s, list, &rows);
        run(&mut s, "shape.rotate", json!({"ids": [list], "by": 30.0}));
        let kept = body(&s, list, &rows);
        assert_same(&upright, &kept, ext);
        let stood = stands(&s);
        let dir = Dir::new();
        let path = dir.path(&format!("turned.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        if ext == "drawio" {
            assert_stands(&stood, &stands(&back), ext);
        } else {
            assert_eq!(items(&mut back, list), rows, "{ext}");
            assert_same(&kept, &body(&back, list, &rows), ext);
        }
    }
}

/// Every corner of every top-level shape of page 1, sorted by the place of the shape.
fn stands(s: &Session) -> Vec<Box4> {
    let mut all: Vec<Box4> = doc(s).page(1).unwrap().shapes.iter().map(|shape| corners(s, shape.id)).collect();
    let key = |b: &Box4| (b.iter().map(|p| p.0).sum::<f64>(), b.iter().map(|p| p.1).sum::<f64>());
    all.sort_by(|a, b| key(a).0.total_cmp(&key(b).0).then(key(a).1.total_cmp(&key(b).1)));
    all
}

/// A draw.io file holds lengths to fewer places: within a hundredth of an inch.
fn assert_stands(a: &[Box4], b: &[Box4], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (a, b) in a.iter().zip(b) {
        for p in a {
            assert!(b.iter().any(|q| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01), "{what}: {a:?} against {b:?}");
        }
    }
}

// ---- a classifier list turned: it is laid out in its own frame --------------------------------------------------------------------------------------------------------

/// A Class with the lock against turning taken off, upright or turned or flipped by `op`, and its items.
fn class_turned(op: Option<Op>) -> (Session, u32) {
    let (mut s, list) = dropped_list("uml-class.class");
    run(&mut s, "sheet.set_cell", json!({"id": list, "page": 1, "cell": "LockRotate", "formula": "0"}));
    if let Some(op) = op {
        act(&mut s, list, op).unwrap();
    }
    (s, list)
}

/// Where the rows of the list stand in it, and how big it is.
fn laid(s: &mut Session, list: u32) -> (Vec<Box4>, [f64; 2]) {
    let rows = items(s, list);
    (body(s, list, &rows), [num(doc(s), list, "Width"), num(doc(s), list, "Height")])
}

#[test]
fn a_turned_class_is_laid_out_in_its_own_frame_after_every_edit_of_its_rows() {
    for (what, edit) in EDITS {
        let (mut upright, up_list) = class_turned(None);
        edit(&mut upright, up_list);
        let want = laid(&mut upright, up_list);
        assert!(!want.0.is_empty(), "{what}");
        for op in [Op::Turn90, Op::Turn30, Op::FlipAcross, Op::FlipDown] {
            let (mut s, list) = class_turned(Some(op));
            edit(&mut s, list);
            let got = laid(&mut s, list);
            assert_same(&want.0, &got.0, &format!("{what} after {op:?}"));
            assert!(
                (want.1[0] - got.1[0]).abs() < NEAR && (want.1[1] - got.1[1]).abs() < NEAR,
                "{what} after {op:?}: {:?} against {:?}",
                want.1,
                got.1
            );
            assert_eq!(check_session(&s), Ok(()), "{what} after {op:?}");
        }
    }
}
