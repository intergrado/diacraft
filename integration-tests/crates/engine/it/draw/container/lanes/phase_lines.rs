//! The lines between the phases of a cross-functional flowchart:
//! one phase changes its width at a time, what stands behind it moves along, a phase is not moved by itself, and the last one stays.
//!
//! Most tests stand on one flowchart: lanes from 1 to 10 whose titles end at 1.5, lines at 4 and 7, and rectangles at 2, 5 and 8 in the first lane, the first two joined by a glued
//! connector. The places are inches **along the lanes**, so that each test runs with lanes that lie, from right to left, and standing ([`Way`]).

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, ShapeList, Value, splitmix64};
use diacraft_engine::Session;
use diacraft_engine::draw::move_lock::drag_holds;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{assert_box, boxed, near};
use crate::draw::container::lanes::swimlane::{codes, ids, structure, user_text};
use crate::draw::container::lanes::swimlane_cells::{master, model, of_master, opened, shape_at, tied};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

/// Why a phase that a person moves stays.
const KEEPS_ITS_PLACE: &str = "A phase keeps its place. Drag the line at its end to make it wider or narrower.";

/// Why the only phase that a person deletes stays.
const KEEPS_ONE: &str =
    "A cross-functional flowchart keeps at least one phase, so its last separator is not deleted. To remove the flowchart, delete its frame.";

/// Where a place along lanes that do not lie from left to right is on the page: at this sum less the place.
const TURNED: f64 = 14.0;

/// Every way.
pub(super) const WAYS: [Way; 3] = [Way::Right, Way::Left, Way::Down];

/// How the lanes of a test lie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Right,
    Left,
    Down,
}

/// The flowchart of a test.
pub(super) struct Chart {
    pub(super) s: Session,
    way: Way,
    frame: u32,
    pub(super) lane_list: u32,
    pub(super) lanes: Vec<u32>,
    phase_list: u32,
    pub(super) phases: Vec<u32>,
    /// The three rectangles of the first lane.
    pub(super) held: Vec<u32>,
    line: u32,
}

/// A row of random numbers with a fixed seed.
pub(super) struct Dice(pub(super) u64);

impl Way {
    /// A box as (near, far) along the lanes.
    fn along(self, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> (f64, f64) {
        match self {
            Way::Right => (x0, x1),
            Way::Left => (TURNED - x1, TURNED - x0),
            Way::Down => (TURNED - y1, TURNED - y0),
        }
    }

    /// The box `b` with other edges along the lanes, as (x, y, width, height).
    fn with(self, (x0, y0, x1, y1): (f64, f64, f64, f64), (a, b): (f64, f64)) -> (f64, f64, f64, f64) {
        match self {
            Way::Right => (a, y0, b - a, y1 - y0),
            Way::Left => (TURNED - b, y0, b - a, y1 - y0),
            Way::Down => (x0, TURNED - b, x1 - x0, b - a),
        }
    }

    /// A step along the lanes, as a step on the page.
    pub(super) fn step(self, by: f64) -> (f64, f64) {
        match self {
            Way::Right => (by, 0.0),
            Way::Left => (-by, 0.0),
            Way::Down => (0.0, -by),
        }
    }
}

impl Chart {
    /// Two lanes 2 inches thick from 1 to 10 with `phases` phases, and the three rectangles joined in part.
    fn made(way: Way, phases: usize) -> Chart {
        let mut s = blank_session();
        let (x, y, orientation) = match way {
            Way::Right => (1.0, 8.0, "horizontal"),
            Way::Left => (TURNED - 10.0, 8.0, "horizontal"),
            Way::Down => (2.0, TURNED - 1.0, "vertical"),
        };
        let r = run(
            &mut s,
            "swimlane.create",
            json!({"x": x, "y": y, "length": 9.0, "thickness": 2.0, "lanes": 2, "phases": phases, "orientation": orientation}),
        );
        if way == Way::Left {
            run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
        }
        let at = |along: f64| match way {
            Way::Right => (along, 7.0),
            Way::Left => (TURNED - along, 7.0),
            Way::Down => (3.0, TURNED - along),
        };
        let held: Vec<u32> = [2.0, 5.0, 8.0].into_iter().map(|along| drop_shape(&mut s, "rectangle", at(along).0, at(along).1)).collect();
        let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": held[0]}, "to": {"id": held[1]}})));
        let one = |key: &str| u32::try_from(r[key].as_u64().unwrap()).unwrap();
        let chart = Chart {
            way,
            frame: one("frame"),
            lane_list: one("lane_list"),
            lanes: ids(&r["lanes"]),
            phase_list: one("phase_list"),
            phases: ids(&r["phases"]),
            held,
            line,
            s,
        };
        assert_eq!(chart.members(), chart.held, "{way:?}: the rectangles are the first lane's");
        chart
    }

    /// [`Chart::made`] with three phases, whose lines are at 4 and 7.
    pub(super) fn new(way: Way) -> Chart {
        let mut chart = Chart::made(way, 3);
        chart.assert_lines("as it is made", &[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)], [2.0, 5.0, 8.0]);
        chart
    }

    /// The rectangles that the first lane holds, in their order.
    fn members(&self) -> Vec<u32> {
        let held = codes(doc(&self.s), self.lanes[0]).get(&1).cloned().unwrap_or_default();
        held.into_iter().filter(|id| self.held.contains(id)).collect()
    }

    pub(super) fn span(&self, id: u32) -> (f64, f64) {
        self.way.along(boxed(doc(&self.s), id))
    }

    pub(super) fn middle(&self, id: u32) -> f64 {
        let (near, far) = self.span(id);
        f64::midpoint(near, far)
    }

    /// The phases of the flowchart now, in their order.
    fn phases_now(&mut self) -> Vec<u32> {
        structure(&mut self.s)["phases"].as_array().unwrap().iter().map(|p| u32::try_from(p["id"].as_u64().unwrap()).unwrap()).collect()
    }

    /// The phases lie at `phases` in their order, the lanes, the lists and the frame end with the last one, the rectangles have their middles at `middles`, each in its lane, and the connector is
    /// glued at both ends.
    #[track_caller]
    fn assert_lines(&mut self, what: &str, phases: &[(f64, f64)], middles: [f64; 3]) {
        let way = self.way;
        let now = self.phases_now();
        let spans: Vec<(f64, f64)> = now.iter().map(|id| self.span(*id)).collect();
        let same = |a: &(f64, f64), b: &(f64, f64)| near(a.0, b.0) && near(a.1, b.1);
        assert!(
            spans.len() == phases.len() && spans.iter().zip(phases).all(|(a, b)| same(a, b)),
            "{way:?}, {what}: phases at {spans:?}, not {phases:?}"
        );
        let end = phases.last().unwrap().1;
        for lane in self.lanes.iter().chain([&self.lane_list]) {
            assert!(same(&self.span(*lane), &(1.0, end)), "{way:?}, {what}: lane {lane} is {:?}, not from 1 to {end}", self.span(*lane));
        }
        assert!(same(&self.span(self.phase_list), &(1.5, end)), "{way:?}, {what}: the list of phases is {:?}", self.span(self.phase_list));
        assert!(near(self.span(self.frame).1, end), "{way:?}, {what}: the frame ends at {}, not {end}", self.span(self.frame).1);
        let at: Vec<f64> = self.held.iter().map(|id| self.middle(*id)).collect();
        assert!(at.iter().zip(middles).all(|(a, b)| near(*a, b)), "{way:?}, {what}: the rectangles are at {at:?}, not {middles:?}");
        assert_eq!(self.members(), self.held, "{way:?}, {what}: each is still in its lane");
        assert_eq!(glued_ends(doc(&self.s), self.line), 2, "{way:?}, {what}: the connector is glued");
        check_session(&self.s).unwrap();
    }

    /// Drags the near or the far edge of the phase `n`, as its handles do.
    pub(super) fn drag(&mut self, n: usize, near_to: Option<f64>, far_to: Option<f64>) {
        let id = self.phases[n];
        let (a, b) = self.span(id);
        let (x, y, width, height) = self.way.with(boxed(doc(&self.s), id), (near_to.unwrap_or(a), far_to.unwrap_or(b)));
        run(&mut self.s, "shape.resize", json!({"id": id, "x": x, "y": y, "width": width, "height": height}));
    }

    /// Runs a command that is refused in the words `words`, with nothing changed and no step.
    #[track_caller]
    fn refused(&mut self, command: &str, params: Json, words: &str) {
        let before = snapshot(&self.s);
        let e = self.s.execute(command, &params).expect_err(command).to_string();
        assert!(e.contains(words) && !e.contains("Protection"), "{:?}, {command} {params}: {e}", self.way);
        assert_eq!(snapshot(&self.s), before, "{:?}, {command} {params}: a refusal changes nothing", self.way);
    }

    /// Every shape of the flowchart, as Select All names them.
    fn everything(&self) -> Vec<u32> {
        doc(&self.s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
    }
}

impl Dice {
    pub(super) fn next(&mut self, sides: u64) -> usize {
        self.0 = self.0.wrapping_add(1);
        usize::try_from(splitmix64(self.0) % sides).unwrap()
    }

    /// A length from `least` on in steps of an eighth of an inch, `steps` of them.
    fn length(&mut self, least: f64, steps: u64) -> f64 {
        least + self.next(steps) as f64 * 0.125
    }
}

/// How many ends of the connector `line` are glued.
fn glued_ends(d: &Document, line: u32) -> usize {
    d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == line).count()
}

/// The last step of the history.
fn last_step(s: &Session) -> String {
    snapshot(s).next_undo.unwrap_or_default()
}

// ---- a line that is dragged ------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_reading_whole() {
    for by_the_far_edge in [true, false] {
        let mut s = blank_session();
        let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": 1}));
        run(&mut s, "swimlane.insert_phase", json!({"at": 0.75 + 5.0667}));
        let phases: Vec<u32> = ids_in(&mut s, "phases");
        let (frame, lanes) = (u32::try_from(r["frame"].as_u64().unwrap()).unwrap(), ids(&r["lanes"]));
        let (before, was) = (snapshot(&s), boxed(doc(&s), phases[1]));
        let first = boxed(doc(&s), phases[0]);
        assert!(near(first.2 - first.0, 5.0667));
        let line = 0.75 + 6.0625;
        let (id, x0, x1, b) = if by_the_far_edge { (phases[0], 0.75, line, first) } else { (phases[1], line, was.2, was) };
        run(&mut s, "shape.resize", json!({"id": id, "x": x0, "y": b.1, "width": x1 - x0, "height": b.3 - b.1}));
        let d = doc(&s);
        let close = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
        let (first, second) = (boxed(d, phases[0]), boxed(d, phases[1]));
        assert!(close(first.0, 0.75) && close(first.2, line), "{by_the_far_edge}: {first:?}");
        assert!(
            close(second.0, line) && close(second.2 - second.0, was.2 - was.0),
            "{by_the_far_edge}: the second phase keeps its width: {second:?}"
        );
        for id in [frame, lanes[0], lanes[1]] {
            let b = boxed(d, id);
            assert!(close(b.0, 0.25) && close(b.2 - b.0, 11.4958), "{by_the_far_edge}: shape {id} is 11.4958 long: {b:?}");
        }
        assert_eq!((snapshot(&s).undo_steps, last_step(&s).as_str()), (before.undo_steps + 1, "Size Object"));
    }
}

/// The ids of the lanes or the phases (`list`) of the page's first flowchart.
fn ids_in(s: &mut Session, list: &str) -> Vec<u32> {
    structure(s)[list].as_array().unwrap().iter().map(|p| u32::try_from(p["id"].as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn a_line_moved_takes_all_behind_it_along() {
    for way in WAYS {
        for (n, near_to, far_to) in [(0, None, Some(5.0)), (1, Some(5.0), None)] {
            let mut c = Chart::new(way);
            let (before, steps) = (doc(&c.s).clone(), snapshot(&c.s).undo_steps);
            c.drag(n, near_to, far_to);
            c.assert_lines("the first line dragged to 5", &[(1.5, 5.0), (5.0, 8.0), (8.0, 11.0)], [2.0, 6.0, 9.0]);
            assert_eq!((snapshot(&c.s).undo_steps, last_step(&c.s).as_str()), (steps + 1, "Size Object"), "{way:?}");
            run(&mut c.s, "edit.undo", json!({}));
            assert!(*doc(&c.s) == before, "{way:?}: one undo gives all back");
        }
        let mut c = Chart::new(way);
        c.drag(0, None, Some(3.0));
        c.assert_lines("the first line dragged to 3", &[(1.5, 3.0), (3.0, 6.0), (6.0, 9.0)], [2.0, 4.0, 7.0]);
        // Dragged back over the second rectangle, which then stands in the phase behind the line.
        let mut c = Chart::new(way);
        c.drag(1, None, Some(4.8));
        c.assert_lines("the second line dragged over a rectangle", &[(1.5, 4.0), (4.0, 4.8), (4.8, 7.8)], [2.0, 5.0, 5.8]);
    }
}

#[test]
fn the_end_of_the_last_phase_is_the_end_of_the_lanes() {
    for way in WAYS {
        let mut c = Chart::new(way);
        c.drag(2, None, Some(11.0));
        c.assert_lines("the end dragged to 11", &[(1.5, 4.0), (4.0, 7.0), (7.0, 11.0)], [2.0, 5.0, 8.0]);
        let mut c = Chart::new(way);
        run(&mut c.s, "swimlane.resize", json!({"id": c.lane_list, "length": 12.0}));
        c.assert_lines("lanes made 12 long", &[(1.5, 4.0), (4.0, 7.0), (7.0, 13.0)], [2.0, 5.0, 8.0]);
    }
}

#[test]
fn a_width_typed_changes_one_phase() {
    for way in WAYS {
        let key = if way == Way::Down { "height" } else { "width" };
        for (n, phases, middles) in [
            (0, [(1.5, 3.5), (3.5, 6.5), (6.5, 9.5)], [2.0, 4.5, 7.5]),
            (1, [(1.5, 4.0), (4.0, 6.0), (6.0, 9.0)], [2.0, 5.0, 7.0]),
            (2, [(1.5, 4.0), (4.0, 7.0), (7.0, 9.0)], [2.0, 5.0, 8.0]),
        ] {
            let mut c = Chart::new(way);
            let mut typed = json!({"ids": [c.phases[n]]});
            typed[key] = json!(2.0);
            run(&mut c.s, "shape.size", typed);
            c.assert_lines("a width of 2 typed", &phases, middles);
            let mut c = Chart::new(way);
            run(&mut c.s, "swimlane.resize", json!({"id": c.phases[n], "size": 2.0}));
            c.assert_lines("a width of 2 given by a program", &phases, middles);
            assert_eq!(last_step(&c.s), "Size Object");
        }
        // The size first, then the length, which the last phase takes up.
        let mut c = Chart::new(way);
        run(&mut c.s, "swimlane.resize", json!({"id": c.phases[1], "size": 2.0, "length": 12.0}));
        c.assert_lines("a width and a length", &[(1.5, 4.0), (4.0, 6.0), (6.0, 13.0)], [2.0, 5.0, 7.0]);
        let mut c = Chart::new(way);
        let phase = c.phases[1];
        c.refused("swimlane.resize", json!({"id": phase, "size": 0.3}), "at least 0.4 inch");
    }
}

#[test]
fn where_the_first_phase_begins_stays() {
    for way in WAYS {
        for near_to in [1.1, 2.5] {
            let mut c = Chart::new(way);
            let before = snapshot(&c.s);
            c.drag(0, Some(near_to), None);
            c.assert_lines("the near edge of the first phase dragged", &[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)], [2.0, 5.0, 8.0]);
            let after = snapshot(&c.s);
            assert!(after.document == before.document && after.undo_steps == before.undo_steps, "{way:?}: nothing changed and there is no step");
        }
    }
}

#[test]
fn a_line_dragged_past_the_start() {
    for way in WAYS {
        let mut c = Chart::new(way);
        c.drag(0, None, Some(1.6));
        c.assert_lines("the first line dragged to 1.6", &[(1.5, 1.9), (1.9, 4.9), (4.9, 7.9)], [2.0, 2.9, 5.9]);
    }
}

#[test]
fn of_several_phases_sized_at_once_the_first_one_named_decides() {
    let mut c = Chart::new(Way::Right);
    let (a, b) = (boxed(doc(&c.s), c.phases[0]), boxed(doc(&c.s), c.phases[1]));
    // The box round both, from 1.5 to 7, made 11 wide: the first would be 5 wide and the second 6.
    run(&mut c.s, "shape.resize", json!({"ids": [c.phases[0], c.phases[1]], "x": a.0, "y": b.1, "width": 11.0, "height": b.3 - b.1}));
    c.assert_lines("two phases stretched", &[(1.5, 6.5), (6.5, 9.5), (9.5, 12.5)], [2.0, 7.5, 10.5]);
    // A flowchart stretched whole keeps its proportions.
    let mut c = Chart::new(Way::Right);
    let parts: Vec<u32> = [c.frame, c.lane_list, c.phase_list].into_iter().chain(c.lanes.clone()).chain(c.phases.clone()).collect();
    let whole = boxed(doc(&c.s), c.frame);
    run(&mut c.s, "shape.resize", json!({"ids": parts, "x": 1.0, "y": whole.1, "width": 18.0, "height": whole.3 - whole.1}));
    c.assert_lines("the flowchart stretched", &[(1.5, 7.0), (7.0, 13.0), (13.0, 19.0)], [2.0, 5.0, 8.0]);
}

#[test]
fn a_shape_on_a_locked_layer_that_would_go_along_refuses_the_edit() {
    let mut c = Chart::new(Way::Right);
    run(&mut c.s, "layer.add", json!({"name": "Frozen"}));
    run(&mut c.s, "layer.assign", json!({"ids": [c.held[1]], "layers": ["Frozen"]}));
    run(&mut c.s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let b = boxed(doc(&c.s), c.phases[0]);
    let to = json!({"id": c.phases[0], "x": b.0, "y": b.1, "width": 3.5, "height": b.3 - b.1});
    c.refused("shape.resize", to, "\"Frozen\"");
    // The line behind it moves nothing that is locked.
    c.drag(1, None, Some(8.0));
    c.assert_lines("the second line dragged to 8", &[(1.5, 4.0), (4.0, 8.0), (8.0, 11.0)], [2.0, 5.0, 9.0]);
}

#[test]
fn what_a_container_in_a_lane_holds_goes_with_the_container() {
    let mut c = Chart::new(Way::Right);
    // Round the second rectangle, which stays a member of the lane's in a file that says so.
    let inner = id_of(&run(&mut c.s, "container.add", json!({"ids": [c.held[1]]})));
    let was = (c.middle(inner), c.middle(c.held[1]));
    c.drag(0, None, Some(5.0));
    assert!(
        near(c.middle(inner), was.0 + 1.0) && near(c.middle(c.held[1]), was.1 + 1.0),
        "each goes once: {} {}",
        c.middle(inner),
        c.middle(c.held[1])
    );
}

#[test]
fn a_lane_sized_by_its_handle_is_the_step_size_object_and_another_shape_keeps_its_name() {
    let mut c = Chart::new(Way::Right);
    let b = boxed(doc(&c.s), c.lanes[1]);
    run(&mut c.s, "shape.resize", json!({"id": c.lanes[1], "x": b.0, "y": b.1 - 0.5, "width": b.2 - b.0, "height": b.3 - b.1 + 0.5}));
    assert_eq!(last_step(&c.s), "Size Object");
    run(&mut c.s, "swimlane.resize", json!({"id": c.lanes[0], "size": 2.5}));
    assert_eq!(last_step(&c.s), "Size Object");
    let b = boxed(doc(&c.s), c.held[0]);
    run(&mut c.s, "shape.resize", json!({"id": c.held[0], "x": b.0, "y": b.1, "width": 0.8, "height": b.3 - b.1}));
    assert_eq!(last_step(&c.s), "Resize shape");
}

// ---- a phase that goes, and the last one -----------------------------------------------------------------------------------------------------------------

#[test]
fn a_deleted_phase_goes_to_its_neighbor() {
    for way in WAYS {
        for (gone, phases) in [
            (vec![0], vec![(1.5, 7.0), (7.0, 10.0)]),
            (vec![1], vec![(1.5, 4.0), (4.0, 10.0)]),
            (vec![2], vec![(1.5, 4.0), (4.0, 10.0)]),
            (vec![0, 1], vec![(1.5, 10.0)]),
        ] {
            for command in ["shape.delete", "edit.cut"] {
                let mut c = Chart::new(way);
                let named: Vec<u32> = gone.iter().map(|n| c.phases[*n]).collect();
                run(&mut c.s, command, json!({ "ids": named, "page": 1 }));
                c.assert_lines(&format!("{command} of {gone:?}"), &phases, [2.0, 5.0, 8.0]);
            }
        }
    }
}

/// The place of a phase's pin and its width, as the vectors tell them.
fn pin_and_width(s: &Session, id: u32) -> (f64, f64) {
    let b = boxed(doc(s), id);
    (f64::midpoint(b.0, b.2), b.2 - b.0)
}

#[test]
fn v45_and_v46_the_neighbors_of_a_deleted_phase() {
    let made = |separators: usize| {
        let mut s = blank_session();
        run(&mut s, "swimlane.create", json!({"x": 9.628, "y": 8.0, "length": 10.0, "lanes": 2, "phases": 1}));
        for _ in 0..separators {
            run(&mut s, "swimlane.insert_phase", json!({}));
        }
        let phases = ids_in(&mut s, "phases");
        (s, phases)
    };
    let assert_at = |s: &Session, id: u32, want: (f64, f64)| {
        let got = pin_and_width(s, id);
        assert!(near(got.0, want.0) && near(got.1, want.1), "phase {id} is at {got:?}, not {want:?}");
    };
    // The middle one of three goes to the right one.
    let (mut s, phases) = made(2);
    let left = pin_and_width(&s, phases[0]);
    run(&mut s, "shape.delete", json!({"ids": [phases[1]]}));
    assert_at(&s, phases[2], (17.128, 5.0));
    assert_at(&s, phases[0], left);
    // The left one of two to the right one, and the last one to the one before it.
    let (mut s, phases) = made(1);
    run(&mut s, "shape.delete", json!({"ids": [phases[1]]}));
    assert_at(&s, phases[0], (14.878, 9.5));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.delete", json!({"ids": [phases[0]]}));
    assert_at(&s, phases[1], (14.878, 9.5));
}

#[test]
fn the_only_phase_stays() {
    for way in WAYS {
        let mut c = Chart::made(way, 1);
        let (phase, alone) = (c.phases[0], [(1.5, 10.0)]);
        c.refused("shape.delete", json!({ "ids": [phase] }), KEEPS_ONE);
        // A cut copies it and leaves it.
        let before = snapshot(&c.s);
        let cut = run(&mut c.s, "edit.cut", json!({"ids": [phase], "page": 1}));
        assert_eq!((cut["cut"].clone(), cut["locked"].clone(), cut["says"].clone()), (json!(0), json!([phase]), json!(KEEPS_ONE)), "{way:?}");
        assert_eq!(cut["copied"], json!(1), "{way:?}: the phase is copied");
        assert!(snapshot(&c.s).document == before.document && snapshot(&c.s).undo_steps == before.undo_steps, "{way:?}: and stays");
        c.assert_lines("the only phase deleted", &alone, [2.0, 5.0, 8.0]);
        // A shape named beside it goes.
        let extra = drop_shape(&mut c.s, "rectangle", 20.0, 20.0);
        let answer = run(&mut c.s, "shape.delete", json!({ "ids": [phase, extra] }));
        assert_eq!(
            (answer["deleted"].clone(), answer["locked"].clone(), answer["says"].clone()),
            (json!(1), json!([phase]), json!(KEEPS_ONE)),
            "{way:?}"
        );
        assert!(doc(&c.s).find_shape(Owner::Page(1), extra).is_none(), "{way:?}");
        // All three at once.
        let mut c = Chart::new(way);
        let all = c.phases.clone();
        c.refused("shape.delete", json!({ "ids": all }), KEEPS_ONE);
        // The frame takes all.
        run(&mut c.s, "shape.delete", json!({ "ids": [c.frame] }));
        let left = c.everything();
        assert!(c.phases.iter().chain([&c.frame, &c.lane_list, &c.phase_list]).all(|id| !left.contains(id)), "{way:?}: {left:?}");
    }
}

#[test]
fn a_phase_locked_against_deletion_lets_the_others_go() {
    let mut c = Chart::new(Way::Right);
    run(&mut c.s, "sheet.set_cell", json!({"id": c.phases[1], "cell": "LockDelete", "formula": "1"}));
    let answer = run(&mut c.s, "shape.delete", json!({ "ids": c.phases }));
    assert_eq!(answer["locked"], json!([c.phases[1]]));
    assert!(answer["says"].as_str().unwrap().contains("locked against deletion"), "{answer}");
    c.assert_lines("two of three deleted", &[(1.5, 10.0)], [2.0, 5.0, 8.0]);
}

#[test]
fn everything_selected_and_deleted_is_gone_in_one_step() {
    let mut c = Chart::made(Way::Right, 1);
    let (all, steps) = (c.everything(), snapshot(&c.s).undo_steps);
    run(&mut c.s, "shape.delete", json!({ "ids": all }));
    assert_eq!(c.everything(), [0_u32; 0], "nothing is left");
    assert_eq!(snapshot(&c.s).undo_steps, steps + 1);
}

#[test]
fn the_only_phase_of_a_pool_stays_and_a_separator_then_makes_two() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.5, "y": 4.25}));
    run(&mut s, "swimlane.insert_phase", json!({}));
    let phases = ids_in(&mut s, "phases");
    run(&mut s, "shape.delete", json!({"ids": [phases[0]]}));
    let before = snapshot(&s);
    let e = s.execute("shape.delete", &json!({"ids": [phases[1]]})).unwrap_err().to_string();
    assert!(e.contains(KEEPS_ONE), "{e}");
    assert_eq!(snapshot(&s), before);
    // The reading: lanes 10.5 long with one phase, deleted and there still, and the tab's Separator.
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": 1}));
    s.execute("shape.delete", &json!({"ids": r["phases"]})).unwrap_err();
    run(&mut s, "swimlane.insert_phase", json!({}));
    let widths: Vec<f64> = ids_in(&mut s, "phases").into_iter().map(|id| pin_and_width(&s, id).1).collect();
    assert!(widths.len() == 2 && near(widths[0], 4.75) && near(widths[1], 5.25), "{widths:?}");
}

/// Takes the phases out of the flowchart of `r` and leaves their list, as DiaCraft 0.3.0 left it when the only phase was deleted.
fn with_no_phase(s: &mut Session, r: &Json) {
    let (list, frame, phases) = (r["phase_list"].as_u64().unwrap(), r["frame"].as_u64().unwrap(), ids(&r["phases"]));
    s.edit("Take the phases out", |d| {
        Arc::make_mut(d.pages.get_mut(0).unwrap()).edit_shapes(|shapes| {
            let mut kept = Vec::new();
            for shape in shapes.iter().filter(|shape| !phases.contains(&shape.id)) {
                let mut shape = Arc::clone(shape);
                if u64::from(shape.id) == list {
                    let ties = Cell::with_formula(&format!("SUM(DEPENDSON(4,Sheet.{frame}!SheetRef()))"), Some(Value::from_text("0")));
                    Arc::make_mut(&mut Arc::make_mut(&mut shape).sheet).set_cell(&CellAddr::direct("Relationships"), ties).unwrap();
                }
                kept.push(shape);
            }
            *shapes = ShapeList::from_vec(kept);
        });
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_list_without_a_phase_gets_two() {
    for dropped in [false, true] {
        let mut s = blank_session();
        let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": 1}));
        with_no_phase(&mut s, &r);
        assert_eq!(structure(&mut s)["phases"], json!([]), "the fixture");
        let shapes = doc(&s).page(1).unwrap().shapes.len();
        if dropped {
            run(&mut s, "shape.drop", json!({"master": "xfunc.separator", "page": 1, "x": 5.0, "y": 7.0}));
        } else {
            run(&mut s, "swimlane.insert_phase", json!({}));
        }
        let st = structure(&mut s);
        assert_eq!(st["phase_list"], r["phase_list"], "{dropped}: in the list that is there");
        let phases = ids_in(&mut s, "phases");
        assert_eq!((phases.len(), doc(&s).page(1).unwrap().shapes.len()), (2, shapes + 2), "{dropped}");
        assert_box("the first", boxed(doc(&s), phases[0]), (0.75, 5.5, 5.5, 8.25));
        assert_box("the second", boxed(doc(&s), phases[1]), (5.5, 5.5, 10.75, 8.25));
        for phase in phases {
            assert_eq!(codes(doc(&s), phase).get(&5), Some(&ids(&json!([r["phase_list"]]))), "{dropped}: phase {phase} names the list");
            assert_eq!(user_text(doc(&s), phase, "DiaCraftSwimlane"), "phase", "{dropped}");
        }
        check_session(&s).unwrap();
    }
}

// ---- a phase is not moved by itself -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_phase_is_not_moved_by_itself() {
    for way in WAYS {
        let mut c = Chart::new(way);
        let first = c.phases[0];
        let (dx, dy) = way.step(5.0);
        for (command, params) in [
            ("shape.move", json!({"ids": [first], "dx": dx, "dy": dy})),
            ("shape.move", json!({"ids": [first], "dx": -0.7, "dy": -1.3})),
            ("shape.move", json!({"ids": [first, c.phases[2]], "dx": dx, "dy": dy})),
            ("shape.move", json!({"ids": [first], "dx": 1.0, "dy": 0.0, "snap": {"nudge": {"tick": 0.25}}})),
            ("shape.place", json!({"ids": [first], "x": 9.0, "y": 3.0, "page": 1})),
            ("shape.align", json!({"ids": [c.held[2], first], "how": if way == Way::Down { "bottom" } else { "right" }})),
        ] {
            c.refused(command, params, KEEPS_ITS_PLACE);
        }
        // A shape named beside it moves, and the answer says what stayed.
        let free = drop_shape(&mut c.s, "rectangle", 20.0, 20.0);
        let stood = boxed(doc(&c.s), free).0;
        let answer = run(&mut c.s, "shape.move", json!({"ids": [first, free], "dx": 0.5, "dy": 0.25}));
        assert_eq!(
            (answer["moved"].clone(), answer["locked"].clone(), answer["says"].clone()),
            (json!(1), json!([first]), json!(KEEPS_ITS_PLACE)),
            "{way:?}"
        );
        assert!(near(boxed(doc(&c.s), free).0, stood + 0.5), "{way:?}: {:?}", boxed(doc(&c.s), free));
        c.assert_lines("a shape beside a phase moved", &[(1.5, 4.0), (4.0, 7.0), (7.0, 10.0)], [2.0, 5.0, 8.0]);
        // The ghost of a drag stays with it, and goes where its flowchart is dragged.
        let holds = drag_holds(doc(&c.s), 1, &[first, free]).unwrap();
        assert_eq!((holds.gone(first, (3.0, 2.0)), holds.gone(free, (3.0, 2.0))), ((0.0, 0.0), (3.0, 2.0)), "{way:?}");
        assert_eq!(drag_holds(doc(&c.s), 1, &[c.frame, first]).unwrap().gone(first, (3.0, 2.0)), (3.0, 2.0), "{way:?}");
        // With its frame: all moves once.
        let (dx, dy) = way.step(0.5);
        run(&mut c.s, "shape.move", json!({"ids": [c.frame, first], "dx": dx, "dy": dy}));
        for (id, was) in [(first, 1.5), (c.phases[1], 4.0), (c.lanes[0], 1.0), (c.phase_list, 1.5)] {
            assert!(near(c.span(id).0, was + 0.5), "{way:?}: shape {id} begins at {}", c.span(id).0);
        }
        assert!(near(c.middle(c.held[1]), 5.5), "{way:?}: the shapes go along");
    }
}

#[test]
fn a_phase_put_at_another_place_by_a_program_takes_its_shapes_along() {
    for way in WAYS {
        for command in ["swimlane.move", "list.reorder"] {
            let mut c = Chart::new(way);
            let params = if command == "swimlane.move" {
                json!({"lane": c.phases[0], "to": 2})
            } else {
                json!({"list": c.phase_list, "ids": [c.phases[0]], "at": 3})
            };
            run(&mut c.s, command, params);
            assert_eq!(c.phases_now(), [c.phases[1], c.phases[2], c.phases[0]], "{way:?}, {command}");
            c.assert_lines(command, &[(1.5, 4.5), (4.5, 7.5), (7.5, 10.0)], [8.0, 2.5, 5.5]);
        }
    }
}

// ---- another program's flowchart ---------------------------------------------------------------------------------------------------------------------------

/// A flowchart as another program writes one: frame 1 round the list of lanes 2 and the list of phases 3; lanes 4 and 5 lie from 1 to 7; phases 7 and 8 begin half an inch after the lanes' edge and
/// have their line at 4; the shapes 9 and 10 stand in the first lane, one in each phase.
pub(super) fn a_file() -> Document {
    let masters = vec![
        master(1, Some("CFF Container"), "Container"),
        master(2, Some("Swimlane List"), "List"),
        master(3, Some("Phase List"), "List"),
        master(4, Some("Swimlane"), "Container"),
        master(5, Some("Separator"), "Container"),
    ];
    model(
        vec![
            tied(of_master(shape_at(1, (0.5, 5.0, 7.0, 9.0)), 1), &[(1, &[2, 3])]),
            tied(of_master(shape_at(3, (1.5, 5.0, 7.0, 8.5)), 3), &[(4, &[1]), (2, &[7, 8])]),
            tied(of_master(shape_at(7, (1.5, 5.0, 4.0, 8.5)), 5), &[(5, &[3])]),
            tied(of_master(shape_at(8, (4.0, 5.0, 7.0, 8.5)), 5), &[(5, &[3])]),
            tied(of_master(shape_at(2, (1.0, 5.0, 7.0, 8.0)), 2), &[(4, &[1]), (2, &[4, 5])]),
            tied(of_master(shape_at(4, (1.0, 6.5, 7.0, 8.0)), 4), &[(5, &[2]), (1, &[9, 10])]),
            tied(of_master(shape_at(5, (1.0, 5.0, 7.0, 6.5)), 4), &[(5, &[2])]),
            tied(shape_at(9, (2.0, 7.0, 2.5, 7.5)), &[(4, &[4])]),
            tied(shape_at(10, (5.0, 7.0, 5.5, 7.5)), &[(4, &[4])]),
        ],
        masters,
    )
}

#[test]
fn a_files_lines_stay() {
    let across = |s: &Session, id: u32| {
        let b = boxed(doc(s), id);
        (b.0, b.2)
    };
    let assert_across = |s: &Session, what: &str, wanted: &[(u32, (f64, f64))]| {
        for (id, want) in wanted {
            let got = across(s, *id);
            assert!(near(got.0, want.0) && near(got.1, want.1), "{what}: shape {id} goes from {} to {}, not {want:?}", got.0, got.1);
        }
        for id in 1..=10_u32 {
            for row in ["DiaCraftSwimlane", "DiaCraftListDirection", "DiaCraftContainerHeading", "DiaCraftContainerStyle"] {
                if doc(s).find_shape(Owner::Page(1), id).is_some() {
                    assert_eq!(user_text(doc(s), id, row), "", "{what}: shape {id} was given the row {row}");
                }
            }
        }
    };
    let still = [(7, (1.5, 4.0)), (8, (4.0, 7.0)), (3, (1.5, 7.0)), (4, (1.0, 7.0)), (9, (2.0, 2.5)), (10, (5.0, 5.5)), (1, (0.5, 7.0))];
    for (command, params) in [
        ("swimlane.insert", json!({})),
        ("swimlane.resize", json!({"id": 4, "size": 2.0})),
        ("shape.delete", json!({"ids": [5]})),
        ("shape.move", json!({"ids": [4], "dx": 0.0, "dy": -2.0})),
    ] {
        let (mut s, _dir, _path) = opened(&a_file());
        run(&mut s, command, params);
        assert_across(&s, command, &still);
    }
    // The line moved by an inch, from either side: the shape behind it goes along, once.
    let moved =
        [(7, (1.5, 5.0)), (8, (5.0, 8.0)), (3, (1.5, 8.0)), (4, (1.0, 8.0)), (5, (1.0, 8.0)), (9, (2.0, 2.5)), (10, (6.0, 6.5)), (1, (0.5, 8.0))];
    for (id, x0, x1) in [(7, 1.5, 5.0), (8, 5.0, 7.0)] {
        let (mut s, _dir, _path) = opened(&a_file());
        run(&mut s, "shape.resize", json!({"id": id, "x": x0, "y": 5.0, "width": x1 - x0, "height": 3.5}));
        assert_across(&s, "the line moved to 5", &moved);
    }
    // Where the first phase begins stays, whether its edge is dragged or it goes.
    let (mut s, _dir, _path) = opened(&a_file());
    run(&mut s, "shape.resize", json!({"id": 7, "x": 2.5, "y": 5.0, "width": 1.5, "height": 3.5}));
    assert_across(&s, "the near edge of the first phase dragged", &still);
    run(&mut s, "shape.delete", json!({"ids": [7]}));
    assert_across(&s, "the first phase deleted", &[(8, (1.5, 7.0)), (3, (1.5, 7.0)), (9, (2.0, 2.5)), (10, (5.0, 5.5))]);
    let e = s.execute("shape.delete", &json!({"ids": [8]})).unwrap_err().to_string();
    assert!(e.contains(KEEPS_ONE), "{e}");
    // Another order: the first begins where the first one did.
    let (mut s, _dir, _path) = opened(&a_file());
    run(&mut s, "swimlane.move", json!({"lane": 8, "to": 0}));
    assert_across(&s, "the phases changed places", &[(8, (1.5, 4.5)), (7, (4.5, 7.0)), (10, (2.5, 3.0)), (9, (5.0, 5.5))]);
}

// ---- there and back ----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_turn_and_a_mirror_there_and_back_leave_every_box() {
    let boxes = |c: &Chart| -> BTreeMap<u32, (f64, f64, f64, f64)> {
        let parts = [c.frame, c.lane_list, c.phase_list].into_iter().chain(c.lanes.iter().copied()).chain(c.phases.iter().copied());
        parts.chain(c.held.iter().copied()).map(|id| (id, boxed(doc(&c.s), id))).collect()
    };
    for (command, key, there, back) in
        [("swimlane.orientation", "orientation", "vertical", "horizontal"), ("swimlane.direction", "direction", "right_to_left", "left_to_right")]
    {
        let mut c = Chart::new(Way::Right);
        c.drag(0, None, Some(4.6));
        c.drag(1, None, Some(6.1));
        let was = boxes(&c);
        for word in [there, back] {
            let mut params = json!({});
            params[key] = json!(word);
            run(&mut c.s, command, params);
        }
        for (id, want) in was {
            let got = boxed(doc(&c.s), id);
            let close = |a: f64, b: f64| (a - b).abs() < 1.0e-9;
            assert!(
                close(got.0, want.0) && close(got.1, want.1) && close(got.2, want.2) && close(got.3, want.3),
                "{command}: shape {id} is {got:?}, was {want:?}"
            );
        }
    }
}

#[test]
fn the_page_grows_for_a_longer_flowchart() {
    for grows in [true, false] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": "us"}));
        run(&mut s, "page.auto_size", json!({ "on": grows }));
        let phase = ids_in(&mut s, "phases")[0];
        let b = boxed(doc(&s), phase);
        run(&mut s, "shape.resize", json!({"id": phase, "x": b.0, "y": b.1, "width": b.2 - b.0 + 1.0, "height": b.3 - b.1}));
        let width = run(&mut s, "page.setup", json!({}))["width"].as_f64().unwrap();
        // The sheet is the paper less its two margins of a quarter of an inch.
        assert!(near(width, if grows { 11.0 + 10.5 } else { 11.0 }), "Auto Size {grows}: the page is {width} wide");
        assert!(near(pin_and_width(&s, phase).1, b.2 - b.0 + 1.0), "Auto Size {grows}");
        assert_eq!(last_step(&s), "Size Object");
    }
}

// ---- a walk ---------------------------------------------------------------------------------------------------------------------------------------------------

/// The width of each phase, by its id, and that the phases lie one after the other from the titles' end to the lanes' end. A first phase whose line is near the titles begins 0.4 inch before it.
fn widths(c: &mut Chart, what: &str) -> BTreeMap<u32, f64> {
    let close = |a: f64, b: f64| (a - b).abs() < 1.0e-7;
    let phases = c.phases_now();
    let mut at = c.span(phases[0]).1;
    at = (at - 0.4).clamp(1.0, 1.5);
    let mut out = BTreeMap::new();
    for id in phases {
        let (near, far) = c.span(id);
        assert!(close(near, at), "{what}: phase {id} begins at {near}, and {at} is where the one before it ends");
        out.insert(id, far - near);
        at = far;
    }
    let lanes = c.span(c.lane_list);
    assert!(close(lanes.0, 1.0) && close(lanes.1, at), "{what}: the lanes lie at {lanes:?} and the last phase ends at {at}");
    out
}

#[test]
fn three_hundred_edits() {
    for (way, seed) in WAYS.into_iter().zip([11, 22, 33]) {
        let mut c = Chart::new(way);
        let mut dice = Dice(seed);
        let mut was = widths(&mut c, "at the start");
        let made = snapshot(&c.s).undo_steps;
        for n in 0..100 {
            let phases = c.phases_now();
            let phase = phases[dice.next(phases.len() as u64)];
            let (near, far) = c.span(phase);
            // No undo goes back before the flowchart.
            let kind = Some(dice.next(8)).filter(|kind| *kind != 5 || snapshot(&c.s).undo_steps > made).unwrap_or(2);
            let (command, params) = match kind {
                0 => ("swimlane.insert_phase", json!({ "phase": phase })),
                1 => ("shape.delete", json!({ "ids": [phase] })),
                2 => ("swimlane.resize", json!({"id": phase, "size": dice.length(0.5, 30)})),
                3 => ("swimlane.move", json!({"lane": phase, "to": dice.next(phases.len() as u64)})),
                4 => ("swimlane.resize", json!({"id": c.lanes[dice.next(2)], "size": dice.length(1.75, 8)})),
                5 => ("edit.undo", json!({})),
                _ => {
                    // The near edge, the far one, or both, somewhere about the phase.
                    let a = if kind == 6 { near + dice.length(-1.0, 16) } else { near };
                    let b = if kind == 7 || dice.next(3) == 0 { far + dice.length(-1.0, 16) } else { far };
                    let (a, b) = if b - a > 0.05 { (a, b) } else { (near, far + 0.5) };
                    let (x, y, width, height) = way.with(boxed(doc(&c.s), phase), (a, b));
                    ("shape.resize", json!({"id": phase, "x": x, "y": y, "width": width, "height": height}))
                }
            };
            let what = format!("{way:?}, edit {n}, {command} {params}");
            let before = snapshot(&c.s);
            if c.s.execute(command, &params).is_err() {
                // The only phase deleted, and a phase too thin to split.
                assert!(matches!(kind, 0 | 1), "{what}: refused");
                assert_eq!(snapshot(&c.s), before, "{what}");
                continue;
            }
            let now = widths(&mut c, &what);
            if kind != 5 {
                let others = now.iter().filter(|(id, width)| was.get(id).is_some_and(|w| (*w - **width).abs() > 1.0e-7)).count();
                assert!(others <= 1, "{what}: {others} phases have another width: {was:?}, {now:?}");
            }
            assert!(now.values().all(|width| *width > 0.4 - 1.0e-7), "{what}: {now:?}");
            was = now;
        }
        check_session(&c.s).unwrap();
    }
}
