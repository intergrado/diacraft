//! A milestone or an interval that an edit moves along its timeline takes the dates of its place, to the day, in the step of the edit.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::json;

use super::drawn::Drawn;
use super::{cell, handle, named, texts};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, run, snapshot};

/// Inches a day on a line of 9.1 inches over the 364 days of 2026.
const DAY: f64 = 9.1 / 364.0;

/// The dates that the marks of [`Year`] are made with.
const AS_MADE: [&str; 3] = ["2026-03-01", "2026-04-01", "2026-05-01"];

/// A block timeline of the year 2026, 9.1 inches long from (1, 4) on, with a milestone on 1 March and an interval from 1 April to 1 May.
struct Year {
    s: Session,
    line: u32,
    milestone: u32,
    interval: u32,
}

impl Year {
    fn new() -> Year {
        let mut s = blank_session();
        let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
        for (end, x) in [("begin", 1.0), ("end", 10.1)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 4.0}, "page": 1}));
        }
        run(&mut s, "timeline.configure", json!({"id": line, "start": "2026-01-01", "finish": "2026-12-31", "page": 1}));
        let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 4.0);
        run(&mut s, "timeline.configure", json!({"id": milestone, "start": "2026-03-01", "page": 1}));
        let interval = drop_shape(&mut s, "timeline.block-interval", 5.5, 4.0);
        run(&mut s, "timeline.configure", json!({"id": interval, "start": "2026-04-01", "finish": "2026-05-01", "page": 1}));
        Year { s, line, milestone, interval }
    }

    fn date(&mut self, id: u32, label: &str) -> String {
        date_of(&mut self.s, id, label)
    }

    fn dates(&mut self) -> [String; 3] {
        let (milestone, interval) = (self.milestone, self.interval);
        [self.date(milestone, "Start"), self.date(interval, "Start"), self.date(interval, "Finish")]
    }

    fn shift(&mut self, ids: &[u32], (dx, dy): (f64, f64)) {
        run(&mut self.s, "shape.move", json!({"ids": ids, "dx": dx, "dy": dy, "page": 1}));
    }

    /// Gives the interval the ends `from` and `to` on the page, as a drag of a handle of its box does.
    fn stretch(&mut self, from: f64, to: f64) {
        let id = self.interval;
        let (y, high) = (cell(&mut self.s, id, "PinY"), cell(&mut self.s, id, "Height"));
        run(&mut self.s, "shape.resize", json!({"id": id, "x": from, "y": y - high / 2.0, "width": to - from, "height": high, "page": 1}));
    }

    fn set(&mut self, id: u32, name: &str, formula: &str) {
        run(&mut self.s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": name, "formula": formula}));
    }

    /// The lines of words that the shape `id` shows.
    fn words(&self, id: u32) -> Vec<String> {
        texts(&Drawn::of(doc(&self.s), 1).lines_of(id))
    }
}

/// The date in the Shape Data row of the shape `id` that shows `label`, as `YYYY-MM-DD`.
pub(super) fn date_of(s: &mut Session, id: u32, label: &str) -> String {
    let answer = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
    let field = answer["fields"].as_array().unwrap().iter().find(|field| field["label"] == label).unwrap();
    field["value"].as_str().unwrap_or_default().chars().take(10).collect()
}

#[test]
fn a_milestone_dragged_to_the_middle_of_the_year_is_on_the_second_of_july() {
    for keys in [false, true] {
        let mut year = Year::new();
        assert_eq!(year.dates(), AS_MADE);
        let (id, before, steps) = (year.milestone, doc(&year.s).clone(), snapshot(&year.s).undo_steps);
        let to = 5.55 - cell(&mut year.s, id, "PinX");
        run(&mut year.s, "shape.move", json!({"ids": [id], "dx": to, "dy": 0.0, "keys": keys, "page": 1}));
        assert_eq!(year.dates(), ["2026-07-02", AS_MADE[1], AS_MADE[2]]);
        assert_eq!(year.words(id)[0], "2 Jul 2026", "its caption says so");
        assert!((cell(&mut year.s, id, "PinX") - 5.55).abs() < 1.0e-9, "it stands where the drag left it");
        assert_eq!(snapshot(&year.s).undo_steps, steps + 1, "one step");
        run(&mut year.s, "edit.undo", json!({}));
        assert_eq!(doc(&year.s), &before, "an undo gives the place and the date back");
        run(&mut year.s, "edit.redo", json!({}));
        assert_eq!(year.dates()[0], "2026-07-02");
    }
}

#[test]
fn a_date_is_that_of_the_nearest_day_and_the_timeline_takes_it_along() {
    let mut year = Year::new();
    let (line, id) = (year.line, year.milestone);
    for (by, date) in [(0.4 * DAY, "2026-03-01"), (0.4 * DAY, "2026-03-02"), (-DAY, "2026-03-01"), (10.0 * DAY, "2026-03-11")] {
        year.shift(&[id], (by, 0.0));
        assert_eq!(year.dates()[0], date, "moved by {by}");
    }
    year.shift(&[line], (0.5, 0.5));
    assert_eq!(year.dates()[0], "2026-03-11");
    // The timeline moved: the milestone stands at its date again, 69 days after the start.
    assert!((cell(&mut year.s, id, "PinX") - 1.5 - 69.0 * DAY).abs() < 1.0e-6);
}

#[test]
fn an_interval_that_is_moved_keeps_its_length_in_days() {
    let mut year = Year::new();
    let id = year.interval;
    year.shift(&[id], (10.3 * DAY, 0.1));
    assert_eq!(year.dates(), [AS_MADE[0], "2026-04-11", "2026-05-11"]);
    assert_eq!(year.words(id).first().map(String::as_str), Some("11 Apr 2026 – 11 May 2026"));
    year.shift(&[id], (-30.3 * DAY, 0.0));
    assert_eq!(year.dates(), [AS_MADE[0], "2026-03-12", "2026-04-11"]);
}

#[test]
fn an_end_of_an_interval_that_is_drawn_out_takes_the_date_of_its_place() {
    let mut year = Year::new();
    let at = |days: f64| 1.0 + days * DAY;
    // 1 April is the 90th day after the first of January, and 1 May the 120th.
    year.stretch(at(90.0), at(150.0));
    assert_eq!(year.dates(), [AS_MADE[0], "2026-04-01", "2026-05-31"], "its right end");
    let steps = snapshot(&year.s).undo_steps;
    year.stretch(at(59.0), at(150.0));
    assert_eq!(year.dates(), [AS_MADE[0], "2026-03-01", "2026-05-31"], "its left end");
    assert_eq!(snapshot(&year.s).undo_steps, steps + 1, "one step");
    run(&mut year.s, "edit.undo", json!({}));
    assert_eq!(year.dates(), [AS_MADE[0], "2026-04-01", "2026-05-31"], "undone");
}

#[test]
fn a_date_that_is_locked_stays() {
    for held in ["GUARD(DATE(2026,3,1))", "DATE(2026,3,1)+User.Follows", "GUARD(46082)"] {
        let mut year = Year::new();
        let id = year.milestone;
        year.set(id, "Prop.Start", held);
        let was = year.date(id, "Start");
        year.shift(&[id], (30.0 * DAY, 0.0));
        assert_eq!(year.date(id, "Start"), was, "{held}");
    }
    // An interval of one locked date keeps both when it is moved, and the other one follows its end.
    let mut year = Year::new();
    let id = year.interval;
    year.set(id, "Prop.Start", "GUARD(DATE(2026,4,1))");
    year.shift(&[id], (10.0 * DAY, 0.0));
    assert_eq!(year.dates(), AS_MADE, "moved");
    year.shift(&[id], (-10.0 * DAY, 0.0));
    year.stretch(1.0 + 60.0 * DAY, 1.0 + 130.0 * DAY);
    assert_eq!(year.dates(), [AS_MADE[0], AS_MADE[1], "2026-05-11"], "drawn out at both ends");
}

#[test]
fn a_mark_that_leaves_the_bar_keeps_its_date() {
    for (by, why) in [((1.0, 2.0), "two inches over the line"), ((-3.0, 0.0), "before the start"), ((9.0, 0.0), "past the finish")] {
        let mut year = Year::new();
        let ids = [year.milestone, year.interval];
        for id in ids {
            year.shift(&[id], by);
        }
        assert_eq!(year.dates(), AS_MADE, "{why}");
    }
}

#[test]
fn a_mark_that_moves_with_its_timeline_or_by_it_keeps_its_date() {
    let mut year = Year::new();
    let (line, milestone, interval) = (year.line, year.milestone, year.interval);
    year.shift(&[line, milestone, interval], (0.7, 0.3));
    assert_eq!(year.dates(), AS_MADE, "moved together");
    run(&mut year.s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 7.0, "y": 6.0}, "page": 1}));
    assert_eq!(year.dates(), AS_MADE, "an end of the timeline moved");
    run(&mut year.s, "shape.group", json!({"ids": [line, milestone, interval], "page": 1}));
    assert_eq!(year.dates(), AS_MADE, "grouped");
    let copy = run(&mut year.s, "shape.duplicate", json!({"ids": [milestone], "page": 1}));
    assert_eq!(year.dates(), AS_MADE, "copied: {copy}");
}

#[test]
fn a_mark_on_a_turned_timeline_takes_the_date_of_its_place() {
    let mut year = Year::new();
    let (line, id) = (year.line, year.milestone);
    run(&mut year.s, "connector.reconnect", json!({"id": line, "end": "end", "target": {"x": 1.0, "y": 13.1}, "page": 1}));
    assert_eq!(year.dates(), AS_MADE);
    year.shift(&[id], (0.0, 31.0 * DAY));
    assert_eq!(year.dates()[0], "2026-04-01", "up the line by a month of 31 days");
}

/// A synchronized milestone shows the date of the one it follows, which its place does not change.
#[test]
fn a_synchronized_milestone_keeps_the_date_that_it_follows() {
    let mut year = Year::new();
    let id = drop_shape(&mut year.s, "timeline.synchronized-milestone", 3.0, 4.0);
    assert_eq!((named(&mut year.s, 1, id, "Timeline"), year.date(id, "Start")), (year.line, "2026-03-01".to_owned()));
    year.shift(&[id], (30.0 * DAY, 0.0));
    assert_eq!(year.date(id, "Start"), "2026-03-01");
}

/// The words that a person wrote in the caption stay, and the date behind them follows.
#[test]
fn a_caption_that_a_person_wrote_stays_while_the_date_follows() {
    let mut year = Year::new();
    let id = year.milestone;
    let member = {
        let doc = doc(&year.s);
        doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap().children.iter().rev().nth(1).unwrap().id
    };
    run(&mut year.s, "shape.set_text", json!({"id": member, "page": 1, "text": "In spring"}));
    year.shift(&[id], (31.0 * DAY, 0.0));
    assert_eq!((year.dates()[0].as_str(), year.words(id)[0].as_str()), ("2026-04-01", "In spring"));
    let (row, ..) = handle(&mut year.s, id);
    assert!(!row.is_empty());
}
