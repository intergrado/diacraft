//! What stands on a timeline goes along with it, and the parts of a Gantt chart with its frame.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::change_shape::change_shape_ids::now_of;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::solutions::schedule_shapes::{along, cell, ends_of, named, pasted, tops};
use crate::support::odg_build::Dir;
use crate::{blank_session, run, snapshot};

/// The shares of the year 2027 at which 1 March, 1 September and the middle of 1 May to 1 July stand, and the share that the interval between the last two covers.
const MARCH: f64 = 59.0 / 364.0;
const SEPTEMBER: f64 = 243.0 / 364.0;
const EARLY_SUMMER: f64 = 150.5 / 364.0;
const TWO_MONTHS: f64 = 61.0 / 364.0;

/// A block timeline of the year 2027, nine inches long, with milestones on 1 March and on 1 September and an interval from 1 May to 1 July.
struct Year {
    s: Session,
    line: u32,
    march: u32,
    september: u32,
    summer: u32,
}

type P = (f64, f64);

impl Year {
    fn new() -> Year {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        for (end, x) in [("begin", 1.0), ("end", 10.0)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 4.0}, "page": 1}));
        }
        run(&mut s, "timeline.configure", json!({"id": line, "start": "2027-01-01", "finish": "2027-12-31", "page": 1}));
        let mut dated = |master: &str, dates: Value| {
            let id = drop_shape(&mut s, master, 5.5, 4.0);
            let mut params = dates;
            params["id"] = json!(id);
            params["page"] = json!(1);
            run(&mut s, "timeline.configure", params);
            id
        };
        let march = dated("timeline.diamond-milestone", json!({"start": "2027-03-01"}));
        let september = dated("timeline.diamond-milestone", json!({"start": "2027-09-01"}));
        let summer = dated("timeline.block-interval", json!({"start": "2027-05-01", "finish": "2027-07-01"}));
        Year { s, line, march, september, summer }
    }

    /// Everything of the page that names the timeline `line`: its interim marks too.
    fn on(&mut self, line: u32) -> Vec<u32> {
        tops(&self.s).into_iter().filter(|id| *id != line && named(&mut self.s, 1, *id, "Timeline") == line).collect()
    }

    fn pin(&mut self, id: u32) -> P {
        (cell(&mut self.s, id, "PinX"), cell(&mut self.s, id, "PinY"))
    }

    fn pins(&mut self, ids: &[u32]) -> Vec<P> {
        ids.iter().map(|id| self.pin(*id)).collect()
    }

    /// The milestones and the interval stand on the line at their dates, and the interval is as long as its dates are.
    fn assert_at_their_dates(&mut self, after: &str) {
        let ends = ends_of(&mut self.s, self.line);
        for (id, share) in [(self.march, MARCH), (self.september, SEPTEMBER), (self.summer, EARLY_SUMMER)] {
            let pin = self.pin(id);
            assert_near(pin, along(ends, share), &format!("{after}: shape {id}"));
        }
        let long = (ends[1].0 - ends[0].0).hypot(ends[1].1 - ends[0].1);
        let width = cell(&mut self.s, self.summer, "Width");
        assert!((width - TWO_MONTHS * long).abs() < 1.0e-6, "{after}: the interval is {width} long on a line of {long}");
    }

    fn undo_steps(&self) -> usize {
        snapshot(&self.s).undo_steps
    }

    /// The name of the step that an undo would take back.
    fn next_undo(&self) -> Option<String> {
        snapshot(&self.s).next_undo
    }
}

fn assert_near(got: P, wanted: P, of: &str) {
    assert!((got.0 - wanted.0).hypot(got.1 - wanted.1) < 1.0e-6, "{of} stands at {got:?}, not at {wanted:?}");
}

/// Each of `now` is `by` from the place in `was`.
fn assert_all_went(was: &[P], now: &[P], by: P, how: &str) {
    assert_eq!(was.len(), now.len(), "{how}");
    for (at, (old, new)) in was.iter().zip(now).enumerate() {
        assert_near(*new, (old.0 + by.0, old.1 + by.1), &format!("{how}: shape {at} of {}", was.len()));
    }
}

#[test]
fn what_stands_on_a_timeline_goes_along_with_a_drag_and_with_the_arrow_keys_in_one_step() {
    for (keys, name) in [(false, "Move Object"), (true, "Move Objects")] {
        let mut year = Year::new();
        let line = year.line;
        let marks = year.on(line);
        assert!(marks.len() > 10, "the milestones, the interval and the interim marks: {marks:?}");
        let (was, steps, before) = (year.pins(&marks), year.undo_steps(), doc(&year.s).clone());
        run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 1.25, "keys": keys, "page": 1}));
        let now = year.pins(&marks);
        assert_all_went(&was, &now, (0.5, 1.25), name);
        assert_eq!((year.undo_steps(), year.next_undo().as_deref()), (steps + 1, Some(name)), "one step");
        let after = doc(&year.s).clone();
        run(&mut year.s, "edit.undo", json!({}));
        assert_eq!(doc(&year.s), &before, "{name}: an undo takes all of it back");
        run(&mut year.s, "edit.redo", json!({}));
        assert_eq!(doc(&year.s), &after, "{name}: a redo makes all of it again");
    }
}

/// The result of a Change Shape has an `ID` of its own, and the marks name their timeline by its `ID` as a plain number.
#[test]
fn what_stands_on_a_timeline_goes_along_after_the_timeline_is_changed_to_another() {
    let mut year = Year::new();
    let (old, before) = (year.line, doc(&year.s).clone());
    let marks = year.on(old);
    let said = run(&mut year.s, "shape.change", json!({"ids": [old], "master": "timeline.line-timeline", "page": 1}));
    year.line = now_of(&said, old);
    let line = year.line;
    assert_eq!(year.on(line), marks, "each mark names the timeline by the new ID");
    year.assert_at_their_dates("after the change");
    let was = year.pins(&marks);
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 1.25, "page": 1}));
    let now = year.pins(&marks);
    assert_all_went(&was, &now, (0.5, 1.25), "the changed timeline moved");
    run(&mut year.s, "edit.undo", json!({}));
    run(&mut year.s, "edit.undo", json!({}));
    assert_eq!(doc(&year.s), &before, "an undo of the change gives every mark its timeline back");
}

#[test]
fn a_synchronized_milestone_names_a_milestone_that_is_changed_to_another() {
    let mut s = blank_session();
    let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
    let follower = drop_shape(&mut s, "timeline.synchronized-milestone", 7.0, 2.0);
    assert_eq!((named(&mut s, 1, milestone, "Timeline"), named(&mut s, 1, follower, "Follows")), (line, milestone));
    let said = run(&mut s, "shape.change", json!({"ids": [milestone], "master": "timeline.circle-milestone", "page": 1}));
    let now = now_of(&said, milestone);
    assert_eq!((named(&mut s, 1, now, "Timeline"), named(&mut s, 1, follower, "Follows")), (line, now));
}

#[test]
fn a_mark_keeps_the_share_of_its_date_when_either_end_of_the_timeline_is_moved() {
    for (end, target) in [("end", (11.0, 4.0)), ("end", (6.0, 4.0)), ("begin", (0.0, 4.0)), ("begin", (3.0, 4.0)), ("end", (8.0, 6.0))] {
        let mut year = Year::new();
        year.assert_at_their_dates("as it was made");
        let (line, steps) = (year.line, year.undo_steps());
        run(&mut year.s, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": target.0, "y": target.1}, "page": 1}));
        year.assert_at_their_dates(&format!("the {end} at {target:?}"));
        assert_eq!(year.undo_steps(), steps + 1, "one step");
        run(&mut year.s, "edit.undo", json!({}));
        year.assert_at_their_dates("after the undo");
    }
}

#[test]
fn an_interim_mark_keeps_its_share_of_the_line_and_its_distance_under_it() {
    let mut year = Year::new();
    let (line, dated) = (year.line, [year.march, year.september, year.summer]);
    let interim: Vec<u32> = year.on(line).into_iter().filter(|id| !dated.contains(id)).collect();
    let was = year.pins(&interim);
    // One inch longer at its end, of nine.
    run(&mut year.s, "sheet.set_cell", json!({"id": line, "page": 1, "cell": "EndX", "formula": "11 in"}));
    let now = year.pins(&interim);
    for (old, new) in was.iter().zip(&now) {
        assert_near(*new, (1.0 + (old.0 - 1.0) * 10.0 / 9.0, old.1), "an interim mark");
    }
    year.assert_at_their_dates("an end typed in the ShapeSheet");
}

#[test]
fn a_turned_timeline_turns_what_stands_on_it_and_takes_it_along() {
    let mut year = Year::new();
    let (line, march, summer) = (year.line, year.march, year.summer);
    run(&mut year.s, "shape.rotate", json!({"ids": [line], "by": 30, "page": 1}));
    year.assert_at_their_dates("turned by 30 degrees");
    for id in [march, summer] {
        let angle = cell(&mut year.s, id, "Angle");
        assert!((angle - 30.0).abs() < 1.0e-6, "shape {id} is turned by {angle} degrees");
    }
    let marks = year.on(line);
    let was = year.pins(&marks);
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": -0.25, "dy": 0.5, "page": 1}));
    let now = year.pins(&marks);
    assert_all_went(&was, &now, (-0.25, 0.5), "a turned timeline moved");
    run(&mut year.s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 1.0, "y": 8.0}, "page": 1}));
    year.assert_at_their_dates("its end moved");
}

#[test]
fn a_flipped_timeline_takes_its_marks_to_their_dates_and_leaves_them_the_right_way_up() {
    for axis in ["horizontal", "vertical"] {
        let mut year = Year::new();
        let line = year.line;
        run(&mut year.s, "shape.flip", json!({"ids": [line], "axis": axis, "page": 1}));
        year.assert_at_their_dates(axis);
        for id in year.on(line) {
            let angle = cell(&mut year.s, id, "Angle");
            assert!(angle.abs() < 1.0e-9, "{axis}: shape {id} is turned by {angle}");
        }
    }
}

#[test]
fn an_align_of_a_timeline_takes_its_marks_along() {
    let mut year = Year::new();
    let line = year.line;
    let to = drop_shape(&mut year.s, "rectangle", 5.0, 6.0);
    let marks = year.on(line);
    let (was, from) = (year.pins(&marks), year.pin(line));
    run(&mut year.s, "shape.align", json!({"ids": [to, line], "how": "middle", "page": 1}));
    let at = year.pin(line);
    let by = (at.0 - from.0, at.1 - from.1);
    assert!((by.1 - 2.0).abs() < 1.0e-6, "the timeline went up to the rectangle: {by:?}");
    let now = year.pins(&marks);
    assert_all_went(&was, &now, by, "an align");
}

#[test]
fn a_timeline_moved_in_or_with_its_group_takes_the_milestones_of_the_page_along() {
    let mut year = Year::new();
    let (line, march) = (year.line, year.march);
    let beside = drop_shape(&mut year.s, "rectangle", 5.0, 1.0);
    let group = id_of(&run(&mut year.s, "shape.group", json!({"ids": [line, beside], "page": 1})));
    let marks: Vec<u32> = tops(&year.s).into_iter().filter(|id| *id != group).collect();
    let was = year.pins(&marks);
    run(&mut year.s, "shape.move", json!({"ids": [group], "dx": 0.5, "dy": 0.75, "page": 1}));
    let now = year.pins(&marks);
    assert_all_went(&was, &now, (0.5, 0.75), "the group moved");
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.25, "dy": 0.0, "page": 1}));
    let again = year.pins(&marks);
    assert_all_went(&now, &again, (0.25, 0.0), "the timeline moved in its group");
    run(&mut year.s, "shape.rotate", json!({"ids": [group], "by": 90, "page": 1}));
    let angle = cell(&mut year.s, march, "Angle");
    assert!((angle - 90.0).abs() < 1.0e-6, "the group turned: the milestone is turned by {angle} degrees");
}

#[test]
fn a_group_of_a_timeline_and_its_marks_is_moved_and_turned_as_it_is() {
    let mut year = Year::new();
    let (line, march, summer) = (year.line, year.march, year.summer);
    let all = tops(&year.s);
    let group = id_of(&run(&mut year.s, "shape.group", json!({"ids": all, "page": 1})));
    let cells = |year: &mut Year| {
        [line, march, summer].map(|id| ["PinX", "PinY", "Width", "Angle"].map(|name| (cell(&mut year.s, id, name) * 1.0e6).round()))
    };
    let was = cells(&mut year);
    run(&mut year.s, "shape.move", json!({"ids": [group], "dx": 0.5, "dy": 0.25, "page": 1}));
    run(&mut year.s, "shape.rotate", json!({"ids": [group], "by": 45, "page": 1}));
    run(&mut year.s, "shape.flip", json!({"ids": [group], "axis": "horizontal", "page": 1}));
    assert_eq!(cells(&mut year), was, "the members stand in the group as they stood");
}

#[test]
fn a_mark_selected_with_its_timeline_goes_once() {
    let mut year = Year::new();
    let (line, march, summer) = (year.line, year.march, year.summer);
    let marks = year.on(line);
    for ids in [vec![line, march], vec![summer, march, line], marks.iter().copied().chain([line]).collect()] {
        let was = year.pins(&marks);
        run(&mut year.s, "shape.move", json!({"ids": ids, "dx": 0.25, "dy": -0.25, "page": 1}));
        let now = year.pins(&marks);
        assert_all_went(&was, &now, (0.25, -0.25), &format!("{} shapes selected", ids.len()));
    }
}

#[test]
fn a_mark_put_off_the_line_keeps_its_distance_from_it() {
    let mut year = Year::new();
    let (line, march) = (year.line, year.march);
    run(&mut year.s, "shape.move", json!({"ids": [march], "dx": 0.0, "dy": -1.0, "page": 1}));
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.5, "page": 1}));
    let pin = year.pin(march);
    assert_near(pin, (1.5 + MARCH * 9.0, 3.5), "the milestone after the move");
    run(&mut year.s, "connector.reconnect", json!({"id": line, "end": "begin", "target": {"x": 0.5, "y": 4.5}, "page": 1}));
    let pin = year.pin(march);
    assert_near(pin, (0.5 + MARCH * 10.0, 3.5), "the milestone on the longer line");
}

/// The words of `notes` of an answer.
fn notes(answer: &Value) -> Vec<String> {
    answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

#[test]
fn a_mark_that_a_move_lock_holds_stays_on_the_axis_and_the_answer_says_so() {
    for (locks, went) in [(&["LockMoveX"][..], (0.0, 0.75)), (&["LockMoveY"][..], (0.5, 0.0)), (&["LockMoveX", "LockMoveY"][..], (0.0, 0.0))] {
        let mut year = Year::new();
        let (line, march, september) = (year.line, year.march, year.september);
        for name in locks {
            run(&mut year.s, "sheet.set_cell", json!({"id": march, "page": 1, "cell": name, "formula": "1"}));
        }
        let was = year.pins(&[march, september]);
        let answer = run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.75, "page": 1}));
        let now = year.pins(&[march, september]);
        assert_near(now[0], (was[0].0 + went.0, was[0].1 + went.1), &format!("the milestone with {locks:?}"));
        assert_near(now[1], (was[1].0 + 0.5, was[1].1 + 0.75), "the milestone with no lock");
        let said = notes(&answer);
        assert!(said.iter().any(|note| note.contains("is locked against moving")), "{locks:?}: {answer}");
    }
}

#[test]
fn a_mark_on_a_locked_layer_stays_and_the_answer_says_so() {
    let mut year = Year::new();
    let (line, march, september) = (year.line, year.march, year.september);
    run(&mut year.s, "layer.add", json!({"name": "Held"}));
    run(&mut year.s, "layer.assign", json!({"ids": [march], "layers": ["Held"]}));
    run(&mut year.s, "layer.set", json!({"layer": "Held", "lock": true}));
    let was = year.pins(&[march, september]);
    let answer = run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.75, "page": 1}));
    let now = year.pins(&[march, september]);
    assert_near(now[0], was[0], "the milestone on the locked layer");
    assert_near(now[1], (was[1].0 + 0.5, was[1].1 + 0.75), "the milestone on no locked layer");
    assert!(notes(&answer).iter().any(|note| note.contains("\"Held\", which is locked")), "{answer}");
}

#[test]
fn an_expanded_timeline_and_the_one_it_expands_take_their_own_marks_along() {
    let mut year = Year::new();
    let line = year.line;
    let expanded = drop_shape(&mut year.s, "timeline.expanded-timeline", 5.5, 6.5);
    let own = drop_shape(&mut year.s, "timeline.diamond-milestone", 5.0, 6.5);
    let (of_line, of_expanded) = (year.on(line), year.on(expanded));
    assert!(of_expanded.contains(&own) && !of_expanded.iter().any(|id| of_line.contains(id)), "{of_expanded:?}, {of_line:?}");
    let was = (year.pins(&of_line), year.pins(&of_expanded));
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.25, "dy": -0.5, "page": 1}));
    let now = (year.pins(&of_line), year.pins(&of_expanded));
    assert_all_went(&was.0, &now.0, (0.25, -0.5), "the timeline moved, its marks");
    assert_all_went(&was.1, &now.1, (0.0, 0.0), "the timeline moved, the marks of the expanded one");
    run(&mut year.s, "shape.move", json!({"ids": [expanded], "dx": -0.5, "dy": 0.25, "page": 1}));
    let last = (year.pins(&of_line), year.pins(&of_expanded));
    assert_all_went(&now.0, &last.0, (0.0, 0.0), "the expanded one moved, the marks of the timeline");
    assert_all_went(&now.1, &last.1, (-0.5, 0.25), "the expanded one moved, its own marks");
}

#[test]
fn the_copy_of_a_timeline_takes_the_copies_of_its_marks_along_and_no_other() {
    let mut year = Year::new();
    let line = year.line;
    let first = year.on(line);
    let copies = pasted(&mut year.s);
    let copy = copies.iter().copied().find(|id| !year.on(*id).is_empty()).expect("the copy of the timeline has marks");
    let second = year.on(copy);
    assert_eq!(second.len(), first.len(), "every mark was copied");
    let was = (year.pins(&first), year.pins(&second));
    run(&mut year.s, "shape.move", json!({"ids": [copy], "dx": 0.25, "dy": 0.25, "page": 1}));
    let now = (year.pins(&first), year.pins(&second));
    assert_all_went(&was.0, &now.0, (0.0, 0.0), "the marks of the first timeline");
    assert_all_went(&was.1, &now.1, (0.25, 0.25), "the marks of the copy");
}

/// A mark whose place is a formula of its own, as a file of another program may hold it, is followed by the evaluator, and its formulas stay.
#[test]
fn a_mark_whose_place_is_a_formula_keeps_it() {
    let mut year = Year::new();
    let (line, march) = (year.line, year.march);
    let formulas = [("PinX", format!("Sheet.{line}!BeginX+0.25*(Sheet.{line}!EndX-Sheet.{line}!BeginX)")), ("PinY", format!("Sheet.{line}!BeginY"))];
    for (name, formula) in &formulas {
        run(&mut year.s, "sheet.set_cell", json!({"id": march, "page": 1, "cell": name, "formula": formula}));
    }
    let held = |year: &mut Year| {
        ["PinX", "PinY"].map(|name| run(&mut year.s, "sheet.cell", json!({"id": march, "page": 1, "cell": name}))["formula"].clone())
    };
    let before = held(&mut year);
    assert!(before.iter().all(|formula| formula.as_str().is_some_and(|f| f.contains("BeginX") || f.contains("BeginY"))), "{before:?}");
    run(&mut year.s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.5, "page": 1}));
    let pin = year.pin(march);
    assert_near(pin, (1.5 + 0.25 * 9.0, 4.5), "the milestone, where its formulas put it");
    assert_eq!(held(&mut year), before, "the formulas of its place");
}

#[test]
fn a_timeline_that_was_saved_and_opened_again_takes_its_marks_along() {
    let dir = Dir::new();
    for format in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 4.0, 4.0);
        let path = dir.path(&format!("timeline.{format}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        assert_eq!(named(&mut s, 1, milestone, "Timeline"), line, "{format}: the milestone names its timeline");
        let marks: Vec<u32> = tops(&s).into_iter().filter(|id| *id != line).collect();
        let places = |s: &mut Session| marks.iter().map(|id| (cell(s, *id, "PinX"), cell(s, *id, "PinY"))).collect::<Vec<P>>();
        let was = places(&mut s);
        run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.5, "page": 1}));
        let now = places(&mut s);
        assert_eq!(was.len(), now.len(), "{format}");
        for (old, new) in was.iter().zip(&now) {
            // An `.odg` rounds its lengths, so a date's place is a little beside the one the file gives.
            assert!((new.0 - old.0 - 0.5).hypot(new.1 - old.1 - 0.5) < 2.0e-3, "{format}: {old:?} went to {new:?}");
        }
    }
}

/// A chart of the default tasks, the second linked to the first. → the drawing, its frame and its parts.
fn chart() -> (Session, u32, Vec<u32>) {
    let mut s = blank_session();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let bars: Vec<u32> = tops(&s).into_iter().filter(|id| is_bar(&s, *id)).collect();
    run(&mut s, "gantt.task", json!({"action": "link", "ids": bars[..2], "page": 1}));
    let parts = tops(&s).into_iter().filter(|id| *id != frame).collect();
    (s, frame, parts)
}

fn is_bar(s: &Session, id: u32) -> bool {
    let shapes = &doc(s).page(1).unwrap().shapes;
    shapes.iter().any(|shape| shape.id == id && shape.name_u.as_deref().is_some_and(|name| name.starts_with("Task bar")))
}

/// Where the parts stand: the pin of each, and the two ends of each link line.
fn stand_of(s: &mut Session, parts: &[u32]) -> Vec<P> {
    let mut out = Vec::new();
    for id in parts {
        out.push((cell(s, *id, "PinX"), cell(s, *id, "PinY")));
        let is_line = doc(s).page(1).unwrap().shapes.iter().any(|shape| shape.id == *id && shape.sheet.cell("BeginX").is_some());
        if is_line {
            out.extend(ends_of(s, *id));
        }
    }
    out
}

#[test]
fn every_part_of_a_gantt_chart_goes_along_with_its_frame() {
    let edits = [
        ("shape.move", json!({"dx": 0.5, "dy": -0.25}), Some("Move Object")),
        ("shape.move", json!({"dx": 0.5, "dy": -0.25, "keys": true}), Some("Move Objects")),
        ("shape.align", json!({"how": "middle"}), None),
    ];
    for (command, mut params, name) in edits {
        let (mut s, frame, parts) = chart();
        assert!(parts.len() > 20, "the header, the rows, the bars, the timescale and the link: {parts:?}");
        let mut ids = vec![frame];
        if command == "shape.align" {
            ids.insert(0, drop_shape(&mut s, "rectangle", 5.0, 5.0));
        }
        params["ids"] = json!(ids);
        params["page"] = json!(1);
        let (was, from, steps) = (stand_of(&mut s, &parts), stand_of(&mut s, &[frame]), snapshot(&s).undo_steps);
        assert!(was.len() > parts.len(), "a link line has two ends");
        let before = doc(&s).clone();
        run(&mut s, command, params);
        let to = stand_of(&mut s, &[frame]);
        let by = (to[0].0 - from[0].0, to[0].1 - from[0].1);
        assert!(by.0.hypot(by.1) > 0.1, "{command}: the frame moved by {by:?}");
        let now = stand_of(&mut s, &parts);
        assert_all_went(&was, &now, by, command);
        let shot = snapshot(&s);
        assert_eq!(shot.undo_steps, steps + 1, "{command}: one step");
        if name.is_some() {
            assert_eq!(shot.next_undo.as_deref(), name, "{command}");
        }
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "{command}: an undo takes all of it back");
    }
}

#[test]
fn a_gantt_frame_of_another_size_leaves_its_parts() {
    let (mut s, frame, parts) = chart();
    let was = stand_of(&mut s, &parts);
    let [wide, high, x, y] = ["Width", "Height", "PinX", "PinY"].map(|name| cell(&mut s, frame, name));
    let to = json!({"id": frame, "x": x - wide / 2.0, "y": y - high / 2.0, "width": wide + 1.0, "height": high, "page": 1});
    run(&mut s, "shape.resize", to);
    assert!((cell(&mut s, frame, "Width") - wide - 1.0).abs() < 1.0e-6, "the frame is wider");
    assert_eq!(stand_of(&mut s, &parts), was);
}
