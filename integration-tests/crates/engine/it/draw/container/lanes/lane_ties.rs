//! The ties of a shape in a lane: it names its
//! lane, the list of lanes and the phase it lies in as its containers, and each of them names it. The ties follow the shape and the lines between the phases, and a shape is moved, copied, deleted and
//! sized for once, by its lane.
//!
//! A plain flowchart of these tests has two lanes, 2 inches thick, from (1, 8) down and 9 inches long. Its phases begin at 1.5, where the lanes' titles end.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::{dropped, items};
use crate::draw::container::container::{add_container, assert_box, boxed, info, members, near, ties};
use crate::draw::container::lanes::phase_lines::{Chart, Dice, WAYS, a_file};
use crate::draw::container::lanes::swimlane::{codes, structure};
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::protect::protect::copies;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A flowchart or a pool of a test, and its parts.
pub(crate) struct Lanes {
    pub(crate) s: Session,
    frame: u32,
    pub(crate) list: u32,
    pub(crate) lanes: Vec<u32>,
    pub(crate) phase_list: Option<u32>,
    pub(crate) phases: Vec<u32>,
}

/// The lane that each shape is in, `None` for a shape in none.
type Model = BTreeMap<u32, Option<u32>>;

impl Lanes {
    /// The first structure of the page of `s`.
    pub(crate) fn read(mut s: Session) -> Lanes {
        let st = structure(&mut s);
        let id = |v: &Json| v.as_u64().and_then(|id| u32::try_from(id).ok());
        let of = |list: &str| st[list].as_array().unwrap().iter().map(|part| id(&part["id"]).unwrap()).collect();
        Lanes {
            frame: id(&st["frame"]).unwrap(),
            list: id(&st["lane_list"]).unwrap(),
            lanes: of("lanes"),
            phase_list: id(&st["phase_list"]),
            phases: of("phases"),
            s,
        }
    }

    /// A plain flowchart with `phases` phases.
    pub(crate) fn plain(phases: usize) -> Lanes {
        let mut s = blank_session();
        run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": 9.0, "thickness": 2.0, "lanes": 2, "phases": phases}));
        Lanes::read(s)
    }

    /// A BPMN pool with `lanes` lanes and `phases` phases.
    pub(crate) fn pool(lanes: usize, phases: usize) -> Lanes {
        let mut s = blank_session();
        drop_shape(&mut s, "bpmn.pool", 5.0, 6.0);
        for _ in 1..lanes {
            run(&mut s, "swimlane.insert", json!({}));
        }
        // The first Separator of a pool makes two phases.
        for _ in 1..phases.max(2) {
            run(&mut s, "swimlane.insert_phase", json!({}));
        }
        let mut made = Lanes::read(s);
        if phases == 1 {
            let last = made.phases.pop().unwrap();
            run(&mut made.s, "shape.delete", json!({ "ids": [last] }));
        }
        assert_eq!((made.lanes.len(), made.phases.len()), (lanes, phases), "the fixture");
        made
    }

    /// Where the lane `lane` and the phase `phase` cross.
    pub(crate) fn crossing(&self, lane: usize, phase: usize) -> (f64, f64) {
        let (l, p) = (boxed(doc(&self.s), self.lanes[lane]), boxed(doc(&self.s), self.phases[phase]));
        (f64::midpoint(p.0, p.2), f64::midpoint(l.1, l.3))
    }

    /// A shape of `master` dropped where the lane and the phase cross.
    fn put(&mut self, master: &str, lane: usize, phase: usize) -> u32 {
        let (x, y) = self.crossing(lane, phase);
        drop_shape(&mut self.s, master, x, y)
    }

    /// Moves the shape so that its middle is at the place. → the answer
    pub(crate) fn go_to(&mut self, id: u32, (x, y): (f64, f64)) -> Json {
        let (x0, y0) = middle(&self.s, id);
        run(&mut self.s, "shape.move", json!({"ids": [id], "dx": x - x0, "dy": y - y0}))
    }

    /// Moves the shape where the lane and the phase cross. → the answer
    pub(crate) fn go(&mut self, id: u32, lane: usize, phase: usize) -> Json {
        let to = self.crossing(lane, phase);
        self.go_to(id, to)
    }

    pub(crate) fn run(&mut self, command: &str, params: Json) -> Json {
        run(&mut self.s, command, params)
    }

    /// The parts that may name a shape: the frame, both lists, the lanes and the phases.
    pub(crate) fn parts(&self) -> Vec<u32> {
        [self.frame, self.list].into_iter().chain(self.lanes.iter().copied()).chain(self.phase_list).chain(self.phases.iter().copied()).collect()
    }

    /// The shape names `holders` as its containers, in this order, and nothing else, and of the parts of the structure these name it and no other.
    #[track_caller]
    pub(crate) fn assert_names(&self, what: &str, id: u32, holders: &[u32]) {
        assert_eq!(ties(doc(&self.s), id), in_containers(holders), "{what}: shape {id}");
        for part in self.parts().into_iter().filter(|part| doc(&self.s).find_shape(diacraft_doc::Owner::Page(1), *part).is_some()) {
            let named = codes(doc(&self.s), part).get(&1).is_some_and(|members| members.contains(&id));
            assert_eq!(named, holders.contains(&part), "{what}: part {part} and shape {id}");
        }
    }

    /// The shape names the lane, the list of lanes and the phase.
    #[track_caller]
    fn assert_at(&self, what: &str, id: u32, lane: usize, phase: usize) {
        self.assert_names(what, id, &[self.lanes[lane], self.list, self.phases[phase]]);
    }
}

/// The text of a `Relationships` cell that names `holders` as the containers the shape is in, and nothing else.
pub(crate) fn in_containers(holders: &[u32]) -> String {
    if holders.is_empty() {
        return String::new();
    }
    let named: Vec<String> = holders.iter().map(|id| format!("Sheet.{id}!SheetRef()")).collect();
    format!("SUM(DEPENDSON(4,{}))", named.join(","))
}

pub(crate) fn middle(s: &Session, id: u32) -> (f64, f64) {
    let b = boxed(doc(s), id);
    (f64::midpoint(b.0, b.2), f64::midpoint(b.1, b.3))
}

/// A command that did its work and had nothing to say.
#[track_caller]
fn assert_silent(answer: &Json) {
    for word in ["says", "notes", "locked", "left"] {
        assert!(answer.get(word).is_none_or(|said| said.as_array().is_some_and(Vec::is_empty)), "{word}: {answer}");
    }
}

/// A move that took the shape `id` out of a locked container: it has nothing to say but that the shape is a member still.
#[track_caller]
pub(crate) fn assert_kept(answer: &Json, id: u32) {
    assert_eq!((&answer["moved"], &answer["kept"]), (&json!(1), &json!([id])), "{answer}");
    let words = format!("shape {id} moved, and stays a member of the locked container ");
    let notes = answer["notes"].as_array().unwrap();
    assert!(notes.len() == 1 && notes[0].as_str().is_some_and(|note| note.len() > words.len() && note.starts_with(&words)), "{answer}");
    assert!(["says", "locked", "left"].iter().all(|word| answer.get(*word).is_none()), "{answer}");
}

/// Undoes the last step, which gives the drawing of `was` back.
#[track_caller]
pub(crate) fn assert_undone(s: &mut Session, was: &crate::Snapshot) {
    assert_eq!(snapshot(s).undo_steps, was.undo_steps + 1, "one step");
    run(s, "edit.undo", json!({}));
    assert!(snapshot(s).document == was.document, "one undo gives everything back");
}

// ---- the three ties --------------------------------------------------------------------------------------------------------------------------------------------

/// V40, its last bullet: a Task in a pool with one phase.
#[test]
fn v40_a_task_names_its_lane_the_list_and_the_phase_and_changes_the_lane_when_it_is_moved() {
    let mut c = Lanes::pool(2, 1);
    let task = c.put("bpmn.task", 0, 0);
    c.assert_at("let go in the first lane", task, 0, 0);
    let was = snapshot(&c.s);
    assert_silent(&c.go(task, 1, 0));
    c.assert_at("dragged into the second lane", task, 1, 0);
    assert_undone(&mut c.s, &was);
}

/// A plain flowchart does the same.
#[test]
fn v42_the_shapes_of_a_plain_flowchart_name_their_lane_the_list_and_their_phase() {
    let mut c = Lanes::plain(2);
    let shapes = [(0, 0), (0, 0), (1, 0), (0, 1)].map(|(lane, phase)| (c.put("process", lane, phase), lane, phase));
    for (id, lane, phase) in shapes {
        c.assert_at("let go", id, lane, phase);
    }
    c.go(shapes[0].0, 1, 0);
    c.assert_at("dragged into the second lane", shapes[0].0, 1, 0);
    for (id, lane, phase) in &shapes[1..] {
        c.assert_at("the others", *id, *lane, *phase);
    }
    // Out of the flowchart, and back over its titles, where no phase is.
    c.go_to(shapes[0].0, (5.0, 2.0));
    c.assert_names("out of the frame", shapes[0].0, &[]);
    c.go_to(shapes[0].0, (1.2, 7.0));
    c.assert_names("over the titles", shapes[0].0, &[c.lanes[0], c.list]);
    check_session(&c.s).unwrap();
}

#[test]
fn a_shape_in_a_container_names_the_container_alone_and_the_container_the_lane() {
    let mut c = Lanes::plain(2);
    let shape = c.put("process", 0, 1);
    let around = add_container(&mut c.s, json!({ "ids": [shape] }));
    c.assert_names("a container put round it", shape, &[around]);
    assert_eq!(codes(doc(&c.s), around).get(&4), Some(&vec![c.lanes[0], c.list, c.phases[1]]), "the container stands in the lane");
    // Add to Underlying Container changes nothing for a shape that is where it belongs.
    let was = snapshot(&c.s);
    let beside = c.put("process", 1, 0);
    let steps = snapshot(&c.s).undo_steps;
    c.run("container.add_member", json!({ "ids": [beside] }));
    assert_eq!(snapshot(&c.s).undo_steps, steps, "no step");
    c.assert_at("as it was", beside, 1, 0);
    c.run("edit.undo", json!({}));
    assert!(snapshot(&c.s).document == was.document);
    // The container taken away, its shape stands in the lane itself.
    c.run("container.disband", json!({ "ids": [around] }));
    c.assert_at("the container disbanded", shape, 0, 1);
    // Named, a lane takes the shape with the list and the phase.
    c.run("container.add_member", json!({"ids": [shape], "container": c.lanes[1]}));
    c.assert_at("put in the second lane by name", shape, 1, 1);
    // A lane taken away leaves its shapes in no lane.
    c.run("container.disband", json!({ "ids": [c.lanes[1]] }));
    c.assert_names("the lane disbanded", shape, &[]);
}

#[test]
fn a_group_and_the_shapes_of_a_group_taken_apart_have_the_ties_of_their_own_places() {
    for (places, group_at) in [([(3.0, 7.0), (8.4, 7.0)], (0, 1)), ([(3.0, 7.0), (3.0, 4.6)], (1, 0))] {
        let mut c = Lanes::plain(2);
        let ids = places.map(|(x, y)| drop_shape(&mut c.s, "rectangle", x, y));
        let was: Vec<String> = ids.iter().map(|id| ties(doc(&c.s), *id)).collect();
        let group = id_of(&c.run("shape.group", json!({ "ids": ids })));
        c.assert_at("the group", group, group_at.0, group_at.1);
        c.run("shape.ungroup", json!({ "ids": [group] }));
        let now: Vec<String> = ids.iter().map(|id| ties(doc(&c.s), *id)).collect();
        assert_eq!(now, was, "{places:?}: each is where it was");
        check_session(&c.s).unwrap();
    }
}

/// The items of a class are in the containers the class is in, and take its phase when a line passes it.
#[test]
fn the_items_of_a_class_in_a_lane_have_the_ties_of_the_class() {
    let mut c = Lanes::plain(2);
    let class = dropped(&mut c.s, "uml-class.class", 3.5, 7.0);
    let held = items(&mut c.s, class);
    assert_eq!(held.len(), 3, "the fixture: a class of three items");
    let assert_all = |c: &Lanes, what: &str, lane: usize, phase: usize| {
        for id in held.iter().chain([&class]) {
            assert_eq!(codes(doc(&c.s), *id).get(&4), Some(&vec![c.lanes[lane], c.list, c.phases[phase]]), "{what}: shape {id}");
        }
    };
    assert_all(&c, "let go", 0, 0);
    c.go(class, 1, 0);
    assert_all(&c, "dragged into the second lane", 1, 0);
    c.run("swimlane.resize", json!({"id": c.phases[0], "size": 1.0}));
    assert_all(&c, "the line moved back past it", 1, 1);
    assert_eq!(items(&mut c.s, class), held);
    check_session(&c.s).unwrap();
}

/// An Expanded Sub-Process that fits in a lane takes the ties of a Task, one that does not takes none, and what stands in it names it alone.
#[test]
fn v44_an_expanded_sub_process_takes_the_three_ties_where_it_fits_in_the_lane() {
    for (thick, fits) in [(5.75, true), (3.5, false)] {
        let mut c = Lanes::pool(1, 1);
        c.run("swimlane.resize", json!({"id": c.lanes[0], "size": thick}));
        c.run("swimlane.resize", json!({"id": c.lanes[0], "length": 10.6}));
        let process = drop_shape(&mut c.s, "bpmn.expanded-sub-process", 20.0, 6.0);
        let b = boxed(doc(&c.s), process);
        c.run("shape.resize", json!({"id": process, "x": b.0, "y": b.1, "width": 6.0, "height": 4.0}));
        let of_process = |c: &Lanes| codes(doc(&c.s), process).get(&4).cloned().unwrap_or_default();
        assert_eq!(of_process(&c), Vec::<u32>::new(), "outside the pool");
        c.go(process, 0, 0);
        let names = if fits { vec![c.lanes[0], c.list, c.phases[0]] } else { Vec::new() };
        assert_eq!(of_process(&c), names, "{thick}: dragged in");
        if !fits {
            continue;
        }
        let (x, y) = middle(&c.s, process);
        c.go_to(process, (x + 0.5, y));
        assert_eq!(of_process(&c), names, "dragged half an inch within the lane");
        let task = drop_shape(&mut c.s, "bpmn.task", x + 0.5, y);
        c.assert_names("in the sub-process", task, &[process]);
    }
}

// ---- the locks -------------------------------------------------------------------------------------------------------------------------------------------------

/// V43, its second and third bullets.
#[test]
fn v43_a_locked_lane_or_phase_lets_a_member_go_keeps_its_tie_and_takes_none() {
    let made = || {
        let mut c = Lanes::pool(2, 2);
        let tasks = [(0, 0), (0, 1), (1, 1)].map(|(lane, phase)| c.put("bpmn.task", lane, phase));
        (c, tasks)
    };
    let (mut c, [_, second, _]) = made();
    let phase = c.phases[1];
    c.run("container.lock", json!({"ids": [phase], "locked": true}));
    // A phase lays shapes out and is never named as the container of one, so nothing is said.
    assert_silent(&c.go(second, 0, 0));
    let at = c.crossing(0, 0);
    let now = middle(&c.s, second);
    assert!(near(now.0, at.0) && near(now.1, at.1), "it moved: {now:?}");
    c.assert_at("dragged out of the locked phase", second, 0, 1);
    let new = c.put("bpmn.task", 1, 1);
    c.assert_names("let go in the locked phase", new, &[c.lanes[1], c.list]);

    let (mut c, [first, ..]) = made();
    let lane = c.lanes[0];
    c.run("container.lock", json!({"ids": [lane], "locked": true}));
    let boxes: Vec<_> = c.parts().iter().map(|part| boxed(doc(&c.s), *part)).collect();
    assert_kept(&c.go(first, 1, 0), first);
    c.assert_at("dragged out of the locked lane", first, 0, 0);
    let new = c.put("bpmn.task", 0, 0);
    c.assert_names("let go in the locked lane", new, &[c.list, c.phases[0]]);
    assert_eq!(c.parts().iter().map(|part| boxed(doc(&c.s), *part)).collect::<Vec<_>>(), boxes, "no lane reached for it");
    // A member of a locked phase, a locked lane or a locked list is not deleted.
    for part in [c.phases[0], c.list] {
        c.run("container.lock", json!({"ids": [lane], "locked": false}));
        c.run("container.lock", json!({"ids": [part], "locked": true}));
        let e = c.s.execute("shape.delete", &json!({ "ids": [first] })).unwrap_err().to_string();
        assert!(
            e.contains(&format!("member of the locked container {part}")) || e.contains(&format!("member of the locked container {}", c.phases[0])),
            "{e}"
        );
    }
}

/// V45, its first bullet, and V46, its first.
#[test]
fn v45_and_v46_a_member_of_a_locked_container_moves_out_and_is_its_member_still() {
    let mut s = blank_session();
    let (first, second) = (drop_shape(&mut s, "rectangle", 2.5, 7.0), drop_shape(&mut s, "rectangle", 5.0, 7.0));
    let k = add_container(&mut s, json!({ "ids": [first, second] }));
    run(&mut s, "container.lock", json!({"ids": [k], "locked": true}));
    let (was, around) = (snapshot(&s), boxed(doc(&s), k));
    assert_kept(&run(&mut s, "shape.move", json!({"ids": [second], "dx": -0.25, "dy": -2.75})), second);
    let now = middle(&s, second);
    assert!(near(now.0, 4.75) && near(now.1, 4.25), "{now:?}");
    assert_eq!((ties(doc(&s), second), members(&mut s, k)), (in_containers(&[k]), vec![first, second]));
    assert_box("the container", boxed(doc(&s), k), around);
    assert_undone(&mut s, &was);
    // It is not deleted, a rectangle let go inside does not join, and the container is not disbanded.
    let was = snapshot(&s);
    for (command, id) in [("shape.delete", second), ("container.disband", k)] {
        assert!(s.execute(command, &json!({ "ids": [id] })).unwrap_err().to_string().contains("locked"), "{command}");
        assert_eq!(snapshot(&s), was, "{command}: nothing changed");
    }
    let new = drop_shape(&mut s, "rectangle", 3.75, 7.0);
    assert_eq!((ties(doc(&s), new), members(&mut s, k)), (String::new(), vec![first, second]));
}

// ---- a phase that goes ---------------------------------------------------------------------------------------------------------------------------------------

/// V43, its first bullet.
#[test]
fn v53_a_phase_goes_alone_and_its_shapes_take_the_phase_that_grows_over_its_place() {
    let made = || {
        let mut c = Lanes::pool(2, 2);
        let tasks = [(0, 0), (0, 1), (1, 1)].map(|(lane, phase)| c.put("bpmn.task", lane, phase));
        (c, tasks)
    };
    for locked in [false, true] {
        for (command, count, step) in [("shape.delete", "deleted", "Delete"), ("edit.cut", "cut", "Cut")] {
            let (mut c, tasks) = made();
            if locked {
                c.run("sheet.set_cell", json!({"id": tasks[1], "page": 1, "cell": "LockDelete", "formula": "1"}));
            }
            let (was, phase) = (snapshot(&c.s), c.phases[1]);
            let boxes = tasks.map(|id| boxed(doc(&c.s), id));
            let answer = c.run(command, json!({"ids": [phase], "page": 1}));
            assert_eq!(answer[count], 1, "{command}: {answer}");
            assert_silent(&answer);
            assert_eq!(snapshot(&c.s).next_undo.as_deref(), Some(step));
            for (id, lane) in tasks.into_iter().zip([0, 0, 1]) {
                c.assert_at(command, id, lane, 0);
            }
            assert_eq!(tasks.map(|id| boxed(doc(&c.s), id)), boxes, "{command}: no shape moved");
            assert_eq!(codes(doc(&c.s), c.phase_list.unwrap()).get(&2), Some(&vec![c.phases[0]]), "{command}");
            if command == "edit.cut" {
                assert_eq!(copies(&c.s), Some(1), "the Separator alone");
            }
            assert_undone(&mut c.s, &was);
        }
    }
    // A copy takes the Separator alone too.
    let (mut c, tasks) = made();
    c.run("edit.copy", json!({ "ids": [c.phases[1]] }));
    assert_eq!(copies(&c.s), Some(1));
    // Both phases named without the flowchart stay, and a shape named with them goes.
    let was = snapshot(&c.s);
    let both = c.phases.clone();
    assert!(c.s.execute("shape.delete", &json!({ "ids": both })).unwrap_err().to_string().contains("keeps at least one phase"));
    assert_eq!(snapshot(&c.s), was);
    let answer = c.run("shape.delete", json!({ "ids": [both[0], both[1], tasks[0]] }));
    assert_eq!((answer["deleted"].clone(), answer["locked"].clone()), (json!(1), json!(both)), "{answer}");
    c.assert_at("the others", tasks[1], 0, 1);
    // The frame takes them all.
    let answer = c.run("shape.delete", json!({ "ids": [c.frame] }));
    assert_eq!(answer["deleted"], 9, "seven parts and two Tasks: {answer}");
}

/// V45, its second bullet, and V46, its second.
#[test]
fn v45_and_v46_the_shapes_of_a_deleted_phase_name_its_neighbor() {
    let mut c = Lanes::pool(1, 3);
    let tasks = [0, 1, 2].map(|phase| c.put("bpmn.task", 0, phase));
    c.run("shape.delete", json!({ "ids": [c.phases[1]] }));
    for (id, phase) in tasks.into_iter().zip([0, 2, 2]) {
        c.assert_at("the middle one of three deleted", id, 0, phase);
    }
    for (gone, left) in [(1, 0), (0, 1)] {
        let mut c = Lanes::pool(1, 2);
        let tasks = [0, 1].map(|phase| c.put("bpmn.task", 0, phase));
        c.run("shape.delete", json!({ "ids": [c.phases[gone]] }));
        let was = snapshot(&c.s);
        assert!(c.s.execute("shape.delete", &json!({ "ids": [c.phases[left]] })).unwrap_err().to_string().contains("keeps at least one phase"));
        assert_eq!(snapshot(&c.s), was, "the only phase stays");
        for id in tasks {
            c.assert_at("one of two deleted", id, 0, left);
        }
    }
}

// ---- the lines ----------------------------------------------------------------------------------------------------------------------------------------------

/// Each of the three rectangles of `c`, at `along`, names the phase that `phases` says.
#[track_caller]
fn assert_phases(c: &Chart, what: &str, along: [f64; 3], phases: [usize; 3]) {
    for ((id, along), phase) in c.held.iter().zip(along).zip(phases) {
        assert!(near(c.middle(*id), along), "{what}: shape {id} is at {}, not {along}", c.middle(*id));
        assert_eq!(ties(doc(&c.s), *id), in_containers(&[c.lanes[0], c.lane_list, c.phases[phase]]), "{what}: shape {id} at {along}");
    }
}

#[test]
fn a_line_moved_back_past_a_shape_changes_its_phase() {
    for way in WAYS {
        let mut c = Chart::new(way);
        let (dx, dy) = way.step(1.5);
        let first = c.held[0];
        run(&mut c.s, "shape.move", json!({"ids": [first], "dx": dx, "dy": dy}));
        assert_phases(&c, "as it is made", [3.5, 5.0, 8.0], [0, 1, 2]);
        let was = snapshot(&c.s);
        for (what, line, along, phases) in [
            ("the line moved back past it", 3.0, [3.5, 4.0, 7.0], [1, 1, 2]),
            ("the line on its middle", 3.5, [3.5, 4.5, 7.5], [1, 1, 2]),
            ("the line moved away", 5.0, [3.5, 6.0, 9.0], [0, 1, 2]),
        ] {
            c.drag(0, None, Some(line));
            assert_phases(&c, what, along, phases);
            assert_undone(&mut c.s, &was);
            // The same by a width that a program gives.
            let phase = c.phases[0];
            run(&mut c.s, "swimlane.resize", json!({"id": phase, "size": line - 1.5}));
            assert_phases(&c, what, along, phases);
            assert_undone(&mut c.s, &was);
        }
        check_session(&c.s).unwrap();
    }
}

#[test]
fn a_phase_dragged_by_its_label_changes_nothing() {
    let mut c = Lanes::plain(3);
    let shapes = [0, 1, 2].map(|phase| c.put("process", 0, phase));
    let was = snapshot(&c.s);
    assert!(c.s.execute("shape.move", &json!({"ids": [c.phases[1]], "dx": 3.0, "dy": 0.5})).is_err());
    assert_eq!(snapshot(&c.s), was, "no box, no tie, no step");
    // Moved beside its phase, a shape goes where it is moved, and the phase takes nothing along.
    let others = [boxed(doc(&c.s), shapes[0]), boxed(doc(&c.s), shapes[1])];
    c.run("shape.move", json!({"ids": [c.phases[2], c.phases[1], shapes[2]], "dx": 0.0, "dy": -2.0}));
    c.assert_at("named with the phase it stands in", shapes[2], 1, 2);
    assert_eq!([boxed(doc(&c.s), shapes[0]), boxed(doc(&c.s), shapes[1])], others);
    // The list of phases that a program moves takes its phases along, and none of the shapes.
    let list = c.phase_list.unwrap();
    c.run("shape.move", json!({"ids": [list], "dx": 0.0, "dy": -2.0}));
    assert_eq!([boxed(doc(&c.s), shapes[0]), boxed(doc(&c.s), shapes[1])], others);
}

#[test]
fn a_separator_put_between_two_shapes_parts_them() {
    for (place, new_first) in [("before", true), ("after", false)] {
        let mut c = Lanes::plain(1);
        let (old, near_one, far_one) = (c.phases[0], drop_shape(&mut c.s, "process", 3.0, 7.0), drop_shape(&mut c.s, "process", 8.0, 5.0));
        let was = snapshot(&c.s);
        let new = id_of(&c.run("swimlane.insert_phase", json!({"at": 5.0, "where": place, "label": "Review"})));
        c.phases.push(new);
        let phases = structure(&mut c.s)["phases"].clone();
        let (first, second) = if new_first { (new, old) } else { (old, new) };
        assert_eq!((&phases[0]["id"], &phases[1]["id"]), (&json!(first), &json!(second)), "{place}");
        let texts = if new_first { ["Review", "Phase"] } else { ["Phase", "Review"] };
        assert_eq!([&phases[0]["text"], &phases[1]["text"]], texts, "{place}: the old one keeps its label");
        c.assert_names(place, near_one, &[c.lanes[0], c.list, first]);
        c.assert_names(place, far_one, &[c.lanes[1], c.list, second]);
        assert_undone(&mut c.s, &was);
    }
}

#[test]
fn the_first_separator_gives_the_shapes_their_phases() {
    let mut c = Lanes::plain(0);
    let shapes = [3.0, 8.0].map(|x| drop_shape(&mut c.s, "process", x, 7.0));
    for id in shapes {
        c.assert_names("no phase", id, &[c.lanes[0], c.list]);
    }
    c.run("swimlane.insert_phase", json!({}));
    let c = Lanes::read(c.s);
    assert_eq!(c.phases.len(), 2);
    for (phase, id) in shapes.into_iter().enumerate() {
        c.assert_at("two phases", id, 0, phase);
    }
}

#[test]
fn a_phase_that_changes_places_takes_its_shapes_once() {
    for way in WAYS {
        let mut c = Chart::new(way);
        let from_edge = |c: &Chart| -> Vec<f64> { c.held.iter().zip(&c.phases).map(|(id, phase)| c.middle(*id) - c.span(*phase).0).collect() };
        let was = from_edge(&c);
        let first = c.phases[0];
        run(&mut c.s, "swimlane.move", json!({"lane": first, "to": 1}));
        assert!(c.span(c.phases[1]).0 < c.span(first).0, "{way:?}: the second is the first");
        let now = from_edge(&c);
        assert!(was.iter().zip(&now).all(|(a, b)| near(*a, *b)), "{way:?}: from the near edges {was:?}, now {now:?}");
        for (id, phase) in c.held.iter().zip(&c.phases) {
            assert_eq!(ties(doc(&c.s), *id), in_containers(&[c.lanes[0], c.lane_list, *phase]), "{way:?}: shape {id}");
        }
        check_session(&c.s).unwrap();
    }
}

// ---- each shape once ------------------------------------------------------------------------------------------------------------------------------------------

/// Two lanes and two phases with ten shapes, each with its lane and its phase.
fn ten() -> (Lanes, Vec<(u32, usize, usize)>) {
    let mut c = Lanes::plain(2);
    let mut shapes = Vec::new();
    for (lane, y) in [(0, 7.2), (1, 4.7)] {
        for (phase, x) in [(0, 2.1), (0, 3.3), (0, 4.6), (1, 6.4), (1, 8.9)] {
            shapes.push((drop_shape(&mut c.s, "process", x, y), lane, phase));
        }
    }
    (c, shapes)
}

#[test]
fn the_shapes_of_a_flowchart_are_deleted_copied_and_moved_once() {
    let (mut c, shapes) = ten();
    let was = snapshot(&c.s);
    let assert_all = |c: &Lanes, what: &str| {
        for (id, lane, phase) in &shapes {
            c.assert_at(what, *id, *lane, *phase);
        }
    };
    assert_all(&c, "as they are made");
    let answer = c.run("shape.delete", json!({ "ids": [c.frame] }));
    assert_eq!(answer["deleted"], 17, "seven parts and ten shapes: {answer}");
    assert_undone(&mut c.s, &was);
    c.run("edit.copy", json!({ "ids": [c.frame] }));
    assert_eq!(copies(&c.s), Some(17));
    let middles: Vec<(f64, f64)> = shapes.iter().map(|(id, ..)| middle(&c.s, *id)).collect();
    let assert_middles = |c: &Lanes, what: &str, want: &dyn Fn((f64, f64)) -> (f64, f64)| {
        for ((id, ..), from) in shapes.iter().zip(&middles) {
            let (now, want) = (middle(&c.s, *id), want(*from));
            assert!(near(now.0, want.0) && near(now.1, want.1), "{what}: shape {id} is at {now:?}, not {want:?}");
        }
    };
    c.run("shape.move", json!({"ids": [c.frame], "dx": 0.5, "dy": 0.25}));
    assert_middles(&c, "the frame moved", &|(x, y)| (x + 0.5, y + 0.25));
    assert_all(&c, "the frame moved");
    assert_undone(&mut c.s, &was);
    // The mirror stands on the middle of the lists, which lie from 1 to 10.
    c.run("swimlane.direction", json!({"direction": "right_to_left"}));
    assert_middles(&c, "the mirror", &|(x, y)| (11.0 - x, y));
    assert_all(&c, "the mirror");
    assert_undone(&mut c.s, &was);
    // A turn changes the distances from the lane's and the phase's first edge for each other.
    let edges = |c: &Lanes, across: bool| -> Vec<(f64, f64)> {
        let of = |(id, lane, phase): &(u32, usize, usize)| {
            let (at, lane, phase) = (middle(&c.s, *id), boxed(doc(&c.s), c.lanes[*lane]), boxed(doc(&c.s), c.phases[*phase]));
            if across { (at.0 - lane.0, phase.3 - at.1) } else { (lane.3 - at.1, at.0 - phase.0) }
        };
        shapes.iter().map(of).collect()
    };
    let lying = edges(&c, false);
    c.run("swimlane.orientation", json!({"orientation": "vertical"}));
    let standing = edges(&c, true);
    assert!(lying.iter().zip(&standing).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "{lying:?} {standing:?}");
    assert_all(&c, "the turn");
    check_session(&c.s).unwrap();
}

#[test]
fn a_lane_moved_takes_its_shapes_and_its_delete_too() {
    let (mut c, shapes) = ten();
    let lane = c.lanes[0];
    c.run("swimlane.move", json!({"lane": lane, "to": 1}));
    for (id, lane, phase) in &shapes {
        c.assert_at("the lanes changed places", *id, *lane, *phase);
        assert!(near(middle(&c.s, *id).1, if *lane == 0 { 5.2 } else { 6.7 }), "shape {id} is at {:?}", middle(&c.s, *id));
    }
    let answer = c.run("shape.delete", json!({ "ids": [lane] }));
    assert_eq!(answer["deleted"], 6, "the lane and its five shapes: {answer}");
    let left: Vec<u32> = shapes.iter().filter(|(_, lane, _)| *lane == 1).map(|(id, ..)| *id).collect();
    assert_eq!(members(&mut c.s, c.list), left, "the list names the others alone");
}

#[test]
fn a_lane_is_sized_for_its_shapes_and_the_list_and_the_phases_are_not() {
    let (mut c, shapes) = ten();
    let was = snapshot(&c.s);
    c.run("container.fit", json!({ "ids": [c.list, c.phases[0], c.phases[1]] }));
    assert!(snapshot(&c.s).document == was.document, "nothing is sized");
    let contents = c.run("container.select_contents", json!({ "ids": [c.phases[0], c.list, c.lanes[0]] }));
    let named: BTreeSet<u64> = contents["ids"].as_array().unwrap().iter().filter_map(Json::as_u64).collect();
    assert_eq!((named.len(), contents["ids"].as_array().unwrap().len()), (10, 10), "each once: {contents}");
    // A shape let go over a lane's edge leaves the lane its size.
    let lane = boxed(doc(&c.s), c.lanes[0]);
    drop_shape(&mut c.s, "process", 5.0, 6.1);
    assert_box("the lane", boxed(doc(&c.s), c.lanes[0]), lane);
    c.run("edit.undo", json!({}));
    // Fit to Contents of the lane: its shapes, which are all as high, and its margin.
    let margin = info(&mut c.s, &[c.lanes[0]])[0]["margin"].as_f64().unwrap();
    let shape = boxed(doc(&c.s), shapes[0].0);
    c.run("container.fit", json!({ "ids": [c.lanes[0]] }));
    let lane = boxed(doc(&c.s), c.lanes[0]);
    assert!(near(lane.3 - lane.1, shape.3 - shape.1 + 2.0 * margin), "the lane is {} thick", lane.3 - lane.1);
    let other = boxed(doc(&c.s), c.lanes[1]);
    assert!(near(lane.0, other.0) && near(lane.2, other.2), "and as long as the other: {lane:?} {other:?}");
}

// ---- a walk ---------------------------------------------------------------------------------------------------------------------------------------------------

/// The containers that a shape in the lane `lane` names where it lies now.
fn expected(c: &Lanes, id: u32, lane: Option<u32>, phases: &[(u32, f64)]) -> Vec<u32> {
    let Some(lane) = lane else { return Vec::new() };
    let at = middle(&c.s, id).0;
    let phase = phases.iter().rfind(|(_, begins)| *begins - at <= 1.0e-9);
    [lane, c.list].into_iter().chain(phase.map(|(id, _)| *id)).collect()
}

/// Every shape of `model` names the containers of its place, and each part names the shapes that name it.
fn assert_agree(c: &mut Lanes, model: &Model, what: &str) {
    let phases: Vec<u32> =
        structure(&mut c.s)["phases"].as_array().unwrap().iter().map(|p| u32::try_from(p["id"].as_u64().unwrap()).unwrap()).collect();
    let begin: Vec<(u32, f64)> = phases.iter().map(|id| (*id, boxed(doc(&c.s), *id).0)).collect();
    let mut wanted: BTreeMap<u32, BTreeSet<u32>> = c.lanes.iter().chain([&c.list]).chain(&phases).map(|part| (*part, BTreeSet::new())).collect();
    for (id, lane) in model {
        let holders = expected(c, *id, *lane, &begin);
        assert_eq!(ties(doc(&c.s), *id), in_containers(&holders), "{what}: shape {id}");
        for holder in holders {
            wanted.get_mut(&holder).unwrap().insert(*id);
        }
    }
    for (part, want) in wanted {
        let named = codes(doc(&c.s), part).get(&1).cloned().unwrap_or_default();
        assert_eq!((named.len(), named.into_iter().collect::<BTreeSet<u32>>()), (want.len(), want), "{what}: part {part}");
    }
}

#[test]
fn ties_agree() {
    let mut c = Lanes::plain(3);
    c.run("page.auto_size", json!({ "on": false }));
    let mut dice = Dice(4_711);
    let mut model = Model::new();
    let mut undone: Vec<Model> = Vec::new();
    for n in 0..300 {
        let phases: Vec<u32> =
            structure(&mut c.s)["phases"].as_array().unwrap().iter().map(|p| u32::try_from(p["id"].as_u64().unwrap()).unwrap()).collect();
        let phase = phases[dice.next(phases.len() as u64)];
        let picked = model.keys().copied().nth(dice.next(model.len().max(1) as u64));
        // In a lane, over its title, or below the flowchart.
        let place = (1.21 + dice.next(80) as f64 * 0.107, [7.03, 5.03, 2.03][dice.next(3)] + dice.next(7) as f64 * 0.11 - 0.33);
        let before = snapshot(&c.s).document;
        let kind = dice.next(10);
        let was = model.clone();
        let (command, params) = match (kind, picked) {
            (3..=5, Some(id)) => {
                let (x, y) = middle(&c.s, id);
                ("shape.move", json!({"ids": [id], "dx": place.0 - x, "dy": place.1 - y}))
            }
            (6, Some(id)) => ("shape.delete", json!({ "ids": [id] })),
            (7, _) => ("swimlane.resize", json!({"id": phase, "size": 0.5 + dice.next(30) as f64 * 0.125})),
            (8, _) if phases.len() > 1 && dice.next(2) == 0 => ("shape.delete", json!({ "ids": [phase] })),
            (8, _) => ("swimlane.insert_phase", json!({ "phase": phase })),
            (9, _) if !undone.is_empty() => ("edit.undo", json!({})),
            _ => ("shape.drop", json!({"master": "process", "page": 1, "x": place.0, "y": place.1})),
        };
        let what = format!("edit {n}, {command} {params}");
        // A phase too thin to split.
        let Ok(answer) = c.s.execute(command, &params) else {
            assert_eq!(command, "swimlane.insert_phase", "{what}");
            continue;
        };
        let lane_at = |c: &Lanes, (x, y): (f64, f64)| {
            c.lanes.iter().copied().find(|lane| {
                let b = boxed(doc(&c.s), *lane);
                (b.0..=b.2).contains(&x) && (b.1..=b.3).contains(&y)
            })
        };
        match (command, kind) {
            ("edit.undo", _) => model = undone.pop().unwrap(),
            ("shape.drop", _) => {
                model.insert(id_of(&answer), lane_at(&c, place));
            }
            ("shape.move", _) => {
                model.insert(picked.unwrap(), lane_at(&c, place));
            }
            ("shape.delete", 6) => {
                model.remove(&picked.unwrap());
            }
            _ => {}
        }
        // A command that changes nothing makes no step.
        if command != "edit.undo" && snapshot(&c.s).document != before {
            undone.push(was);
        }
        assert_agree(&mut c, &model, &what);
    }
    assert!(model.len() > 20, "the walk made shapes: {}", model.len());
    check_session(&c.s).unwrap();
}

// ---- the files -------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_three_ties_come_back_from_each_format_and_a_second_save_changes_none() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut c, shapes) = ten();
        let dir = Dir::new();
        let path = dir.path(&format!("ties.{ext}"));
        c.run("file.save_as", json!({ "path": path }));
        let mut bytes = Vec::new();
        for turn in 0..2 {
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": path }));
            let back = Lanes::read(s);
            assert_eq!(back.parts(), c.parts(), "{ext}, {turn}");
            for (id, lane, phase) in &shapes {
                back.assert_at(&format!("{ext}, {turn}"), *id, *lane, *phase);
            }
            c = back;
            c.run("file.save", json!({}));
            bytes.push(std::fs::read(&path).unwrap());
        }
        // An `.odg` with no edit is written as it is; the other two hold the time of the save.
        assert!(ext != "odg" || bytes[0] == bytes[1], "{ext}: the same bytes");
    }
}

/// A flowchart of a file whose shapes name their lane alone, as an older DiaCraft wrote them: 9 at 2.25 and 10 at 5.25, the line at 4.
#[test]
fn a_files_shapes_keep_their_ties_until_an_edit_moves_them_or_a_line() {
    let named = |s: &Session| [9, 10].map(|id| codes(doc(s), id).get(&4).cloned().unwrap_or_default());
    let (mut s, _dir, _path) = opened(&a_file());
    assert_eq!(named(&s), [vec![4], vec![4]], "as they are read");
    for (command, params) in [
        ("swimlane.resize", json!({"id": 4, "size": 2.0})),
        ("swimlane.insert", json!({})),
        ("shape.delete", json!({ "ids": [5] })),
        ("shape.set_text", json!({"id": 9, "text": "Pay"})),
    ] {
        run(&mut s, command, params);
        assert_eq!(named(&s), [vec![4], vec![4]], "{command} moves no line and no shape out of its place");
    }
    run(&mut s, "shape.move", json!({"ids": [9], "dx": 0.1, "dy": 0.0}));
    assert_eq!(named(&s), [vec![4, 2, 7], vec![4]], "a shape moved takes the ties of its place");
    let (mut s, _dir, _path) = opened(&a_file());
    run(&mut s, "shape.resize", json!({"id": 7, "x": 1.5, "y": 5.0, "width": 0.6, "height": 3.5}));
    assert_eq!(named(&s), [vec![4, 2, 8], vec![4, 2, 8]], "the line moved past the first one");
    assert_eq!([2, 7, 8].map(|part| codes(doc(&s), part).get(&1).cloned().unwrap_or_default()), [vec![9, 10], vec![], vec![9, 10]]);
}
