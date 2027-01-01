//! **A delete leaves the locked shapes and takes everything else**: a Cross-Functional Flowchart and a BPMN pool of two lanes with a task in each and one
//! outside, with the second lane or the task in it locked against deletion, and Select All or the frame alone selected; a locked member of a container and of a group; the
//! answer a window is silent about; and the file of what stays.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::container::container::{members, ties};
use crate::draw::container::lanes::swimlane;
use crate::draw::protect::protect::{BOTH, box_at, contain, drop_in, goes, group, lock_delete, names, on_page, one, trial};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// A drawing with two lanes of one frame, a shape in each and one outside: → (session, the frame, the lanes, the shapes in them, the shape outside).
struct Lanes {
    s: Session,
    frame: u32,
    lanes: [u32; 2],
    held: [u32; 2],
    outside: u32,
}

impl Lanes {
    fn flowchart() -> Lanes {
        let mut s = blank_session();
        let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 1}));
        let frame = one(&made, "frame");
        let ids = swimlane::ids(&made["lanes"]);
        let lanes = [ids[0], ids[1]];
        let held = [drop_in(&mut s, lanes[0], 0.4), drop_in(&mut s, lanes[1], 0.4)];
        let outside = drop_shape(&mut s, "rectangle", 9.0, 2.0);
        Lanes { s, frame, lanes, held, outside }
    }

    fn pool() -> Lanes {
        let mut s = blank_session();
        let frame = one(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0})), "id");
        let first = one(&swimlane::structure(&mut s)["lanes"][0], "id");
        let second = one(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"})), "id");
        let held = [drop_task(&mut s, first), drop_task(&mut s, second)];
        let outside = drop_shape(&mut s, "bpmn.task", 4.0, 1.0);
        Lanes { s, frame, lanes: [first, second], held, outside }
    }

    fn both() -> [(Lanes, &'static str); 2] {
        [(Lanes::flowchart(), "a flowchart"), (Lanes::pool(), "a BPMN pool")]
    }
}

/// The `ID`s of the shapes on the first page, as Select All names them.
fn every_shape(s: &Session) -> Vec<u32> {
    doc(s).pages.iter().find(|p| !p.background).unwrap().shapes.iter().map(|sh| sh.id).collect()
}

/// A BPMN task in the middle of the lane `lane`, which takes it as a member.
fn drop_task(s: &mut Session, lane: u32) -> u32 {
    let (x0, y0, x1, y1) = crate::draw::container::container::boxed(doc(s), lane);
    let task = id_of_drop(s, (x0 + x1) / 2.0, (y0 + y1) / 2.0);
    assert!(members(s, lane).contains(&task), "the fixture: the task is a member of {lane}");
    task
}

fn id_of_drop(s: &mut Session, x: f64, y: f64) -> u32 {
    one(&run(s, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": x, "y": y, "snap": false})), "id")
}

/// The shapes of `all` that are not among `stay`.
fn rest(all: &[u32], stay: &[u32]) -> Vec<u32> {
    all.iter().copied().filter(|id| !stay.contains(id)).collect()
}

/// A delete and a cut of `named` leave only `stay` on the page, listing `listed`, each in one undo step that one Undo takes back.
fn leaves(s: &mut Session, named: &[u32], stay: &[u32], listed: &[u32]) {
    let all = every_shape(s);
    goes(s, named, &rest(&all, stay), stay, listed);
}

/// Case a: the second lane locked and everything selected leaves only that lane; its own task goes, and so do the frame, the first lane with its task and the task outside.
#[test]
fn a_locked_lane_alone_is_left_when_everything_is_selected() {
    for (mut f, what) in Lanes::both() {
        lock_delete(&mut f.s, &[f.lanes[1]]);
        let all = every_shape(&f.s);
        leaves(&mut f.s, &all, &[f.lanes[1]], &[f.lanes[1]]);
        trial(&mut f.s, "shape.delete", &all, |s, answer| assert_eq!(every_shape(s), [f.lanes[1]], "{what}: {answer}"));
    }
}

/// Case b: the second lane locked and only the frame selected leaves the lane with its task and the task outside; the frame and the first lane with its task go.
#[test]
fn a_locked_lane_keeps_its_task_when_the_frame_alone_is_selected() {
    for (mut f, what) in Lanes::both() {
        lock_delete(&mut f.s, &[f.lanes[1]]);
        let (frame, lane, task) = (f.frame, f.lanes[1], f.held[1]);
        leaves(&mut f.s, &[frame], &[lane, task, f.outside], &[lane]);
        trial(&mut f.s, "shape.delete", &[frame], |s, answer| assert!(names(s, lane, task), "{what}: {answer}"));
    }
}

/// Case c: only the task in the second lane locked and everything selected leaves only that task; its lane goes.
#[test]
fn a_locked_task_alone_is_left_when_everything_is_selected() {
    for (mut f, what) in Lanes::both() {
        lock_delete(&mut f.s, &[f.held[1]]);
        let all = every_shape(&f.s);
        let task = f.held[1];
        leaves(&mut f.s, &all, &[task], &[task]);
        trial(&mut f.s, "shape.delete", &all, |s, answer| assert_eq!(ties(doc(s), task), "", "{what}: {answer}"));
    }
}

/// One lock never keeps the whole: a locked shape selected beside a free one leaves the free one to go.
#[test]
fn a_locked_shape_beside_a_free_one_leaves_the_free_one_to_go() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    lock_delete(&mut s, &[b]);
    goes(&mut s, &[a, b], &[a], &[b], &[b]);
}

/// A container with a locked member goes, and the member stays; a locked container inside it stays with all it holds.
#[test]
fn a_container_with_a_locked_member_goes_and_the_member_stays_with_what_it_holds() {
    let mut s = blank_session();
    let (free, kept) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let outer = contain(&mut s, &[free, kept]);
    lock_delete(&mut s, &[kept]);
    leaves(&mut s, &[outer], &[kept], &[kept]);

    let mut s = blank_session();
    let (held, free) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let inner = contain(&mut s, &[held]);
    let outer = contain(&mut s, &[inner, free]);
    lock_delete(&mut s, &[inner]);
    leaves(&mut s, &[outer], &[inner, held], &[inner]);
    trial(&mut s, "shape.delete", &[outer], |s, answer| assert!(names(s, inner, held), "{answer}"));
}

/// A group's lock on a member holds for the member alone: the group goes whole, the member with it.
#[test]
fn a_group_with_a_locked_member_goes_whole() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let g = group(&mut s, &[a, b]);
    lock_delete(&mut s, &[b]);
    for cmd in BOTH {
        trial(&mut s, cmd, &[g], |s, answer| {
            assert!(!on_page(s, g) && answer.get("locked").is_none(), "{cmd}: {answer}");
        });
    }
}

/// Where every shape listed stayed for its lock against deletion alone, the answer says `quiet`; a lock of another kind does not.
#[test]
fn an_answer_is_quiet_when_only_the_delete_lock_kept_shapes() {
    let mut f = Lanes::pool();
    lock_delete(&mut f.s, &[f.lanes[1]]);
    let all = every_shape(&f.s);
    for cmd in BOTH {
        trial(&mut f.s, cmd, &all, |_, answer| assert_eq!(answer["quiet"], Value::Bool(true), "{cmd}: {answer}"));
    }
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 4.0), box_at(&mut s, 5.0, 4.0));
    let c = contain(&mut s, &[a, b]);
    let free = run(&mut s, "shape.delete", json!({"ids": [c], "page": 1}));
    assert!(free.get("quiet").is_none(), "nothing was kept: {free}");
}

/// Each shape left on the first page: its `ID`, its `Relationships` and its box to a millionth of an inch.
fn left(s: &Session) -> Vec<(u32, String, [i64; 4])> {
    let millionth = |v: f64| (v * 1.0e6).round() as i64;
    every_shape(s)
        .into_iter()
        .map(|id| {
            let (x0, y0, x1, y1) = crate::draw::container::container::boxed(doc(s), id);
            (id, ties(doc(s), id), [millionth(x0), millionth(y0), millionth(x1), millionth(y1)])
        })
        .collect()
}

/// A locked lane that outlives its frame names nothing that went, and its drawing opens and is saved again with no difference.
#[test]
fn a_lane_that_outlives_its_frame_is_a_shape_of_its_own_in_every_format() {
    for ext in ["diacraft", "vsdx", "odg"] {
        for (mut f, what) in Lanes::both() {
            lock_delete(&mut f.s, &[f.lanes[1]]);
            let gone = rest(&every_shape(&f.s), &[f.lanes[1], f.held[1], f.outside]);
            run(&mut f.s, "shape.delete", json!({"ids": [f.frame], "page": 1}));
            for id in [f.lanes[1], f.held[1]] {
                let held = ties(doc(&f.s), id);
                assert!(gone.iter().all(|g| !held.contains(&format!("Sheet.{g}!"))), "{what} {ext}: {id} names what went: {held}");
            }
            let dir = Dir::new();
            let (first, second) = (dir.path(&format!("first.{ext}")), dir.path(&format!("second.{ext}")));
            run(&mut f.s, "file.save_as", json!({ "path": first }));
            let mut once = Session::isolated();
            run(&mut once, "file.open", json!({ "path": first }));
            let was = left(&once);
            assert_eq!(was.len(), 3, "{what} {ext}: the lane, its task and the task outside: {was:?}");
            run(&mut once, "file.save_as", json!({ "path": second }));
            let mut twice = Session::isolated();
            run(&mut twice, "file.open", json!({ "path": second }));
            assert_eq!(left(&twice), was, "{what} {ext}: saved again with a difference");
        }
    }
}
