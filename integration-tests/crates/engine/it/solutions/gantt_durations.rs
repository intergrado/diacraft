//! A duration typed in the Shape Data of a Gantt task counts when the chart is built again: the finish follows from the start.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::schedule_shapes::{bars, data};
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run, snapshot};

/// A chart of two tasks that start and finish on 7 December 2026, a Monday. → the frame.
fn chart(s: &mut Session) -> u32 {
    // A frame's drop starts its tasks on the day of the session's clock, and `gantt.chart` moves no task it holds.
    s.pin_clock(Some("2026-12-07T12:00:00Z".parse::<jiff::Timestamp>().unwrap().as_second()));
    let frame = drop_shape(s, "gantt.gantt-chart-frame", 5.5, 4.0);
    run(s, "gantt.chart", json!({"id": frame, "tasks": 2, "start": "2026-12-07", "finish": "2027-03-01", "page": 1}));
    frame
}

fn set(s: &mut Session, task: usize, row: &str, value: &str) {
    let id = bars(s)[task];
    run(s, "shapedata.set", json!({"id": id, "page": 1, "row": row, "value": value}));
}

/// Builds the chart again and gives the answer.
fn rebuild(s: &mut Session, frame: u32) -> Value {
    run(s, "gantt.chart", json!({"id": frame, "page": 1}))
}

/// The finish and the duration of task `task` (from 0).
fn finish_and_duration(s: &mut Session, task: usize) -> (String, String) {
    let id = bars(s)[task];
    let finish = data(s, id, "EndDate").as_str().unwrap().chars().take(10).collect();
    (finish, data(s, id, "Duration").as_str().unwrap().to_owned())
}

#[test]
fn a_typed_duration_sets_the_finish_of_a_task() {
    let typed = [
        ("3", "2026-12-09", "3d"),
        ("3d", "2026-12-09", "3d"),
        ("1w", "2026-12-13", "7d"),
        ("1h", "2026-12-07", "1d"),
        ("12h", "2026-12-08", "2d"),
        ("1m", "2027-01-06", "31d"),
    ];
    for (words, finish, shown) in typed {
        let mut s = blank_session();
        let frame = chart(&mut s);
        set(&mut s, 0, "Duration", words);
        let answer = rebuild(&mut s, frame);
        assert_eq!(finish_and_duration(&mut s, 0), (finish.to_owned(), shown.to_owned()), "`{words}`");
        assert_eq!(finish_and_duration(&mut s, 1), ("2026-12-07".to_owned(), "1d".to_owned()), "`{words}` changed another task");
        assert_eq!(answer.get("notes"), None, "{answer}");
    }
}

#[test]
fn a_finish_changed_with_the_duration_counts_and_the_answer_says_so() {
    let mut s = blank_session();
    let frame = chart(&mut s);
    set(&mut s, 0, "Duration", "5d");
    set(&mut s, 0, "EndDate", "2026-12-10");
    let answer = rebuild(&mut s, frame);
    assert_eq!(finish_and_duration(&mut s, 0), ("2026-12-10".to_owned(), "4d".to_owned()));
    assert!(answer["notes"][0].as_str().is_some_and(|note| note.contains("finish")), "{answer}");
}

#[test]
fn a_duration_that_cannot_be_read_is_refused_in_words_and_nothing_is_written() {
    for words in ["soon", "-2d", "1e9d", "3 parsecs"] {
        let mut s = blank_session();
        let frame = chart(&mut s);
        set(&mut s, 1, "Duration", words);
        let before = snapshot(&s);
        let refused = s.execute("gantt.chart", &json!({"id": frame, "page": 1})).expect_err("a duration that cannot be read");
        let told = refused.to_string();
        assert!(told.contains("duration") && told.contains(words), "`{words}`: {told}");
        assert_eq!(snapshot(&s), before, "`{words}`");
    }
}

#[test]
fn a_typed_duration_counts_when_a_task_command_builds_the_chart_again() {
    let mut s = blank_session();
    let frame = chart(&mut s);
    set(&mut s, 0, "Duration", "3d");
    run(&mut s, "gantt.task", json!({"action": "new", "ids": [frame], "page": 1}));
    assert_eq!(finish_and_duration(&mut s, 0), ("2026-12-09".to_owned(), "3d".to_owned()));
}
