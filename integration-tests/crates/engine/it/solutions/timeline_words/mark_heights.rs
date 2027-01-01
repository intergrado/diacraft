//! The dates and ticks of the marks of a block timeline stay in their places on the paper when one mark has another height.

use diacraft_engine::Session;
use serde_json::json;

use super::{cell, dropped, marks_of};
use crate::run;

/// The `User` rows of a mark that its figure reads.
const ROWS: [&str; 9] = ["TickFrom", "TickTo", "TickTwice", "DateAt", "DateGrows", "DateSide", "DateOff", "DateWide", "DateHidden"];

/// A block timeline of four quarters and the finish.
fn quarters() -> (Session, u32, Vec<u32>) {
    let (mut s, line) = dropped("timeline.block-timeline");
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2027-01-01", "finish": "2028-01-01", "scale": "quarters"}));
    let marks = marks_of(&mut s, line);
    assert_eq!(marks.len(), 5, "four quarters and the finish");
    (s, line, marks)
}

/// A block timeline of two quarter marks.
fn two_marks() -> (Session, u32, Vec<u32>) {
    let (mut s, line) = dropped("timeline.block-timeline");
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2027-01-01", "finish": "2027-04-01", "scale": "quarters"}));
    let marks = marks_of(&mut s, line);
    assert_eq!(marks.len(), 2, "two quarter marks");
    (s, line, marks)
}

/// The values of the rows that the figure of the mark `id` reads.
fn rows_of(s: &mut Session, id: u32) -> [f64; 9] {
    ROWS.map(|row| {
        let answer = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": format!("User.{row}")}));
        match answer["value"].as_f64() {
            Some(number) => number,
            None if answer["value"] == true => 1.0,
            None => 0.0,
        }
    })
}

/// The values of the rows of each mark in `marks`.
fn rows_of_each(s: &mut Session, marks: &[u32]) -> Vec<[f64; 9]> {
    marks.iter().map(|id| rows_of(s, *id)).collect()
}

/// Where on the paper the tick of `mark` reaches at `row`, which is `TickFrom` or `TickTo`.
fn tick_end(s: &mut Session, mark: u32, row: &str) -> f64 {
    let (height, pin_y, loc_pin_y, share) =
        (cell(s, mark, "Height"), cell(s, mark, "PinY"), cell(s, mark, "LocPinY"), cell(s, mark, &format!("User.{row}")));
    pin_y + height * share - loc_pin_y
}

/// Whether the ticks of the marks `one` and `other` reach the same heights on the paper.
fn assert_ticks_match(s: &mut Session, one: u32, other: u32, case: &str) {
    for row in ["TickFrom", "TickTo"] {
        let (a, b) = (tick_end(s, one, row), tick_end(s, other, row));
        assert!((a - b).abs() < 1.0e-6, "{case}: {row} of mark {one} reaches {a:.6} in and that of mark {other} reaches {b:.6} in");
    }
}

#[test]
fn a_taller_first_mark_keeps_the_rows_of_the_others_and_its_tick_on_the_paper() {
    let (mut s, line, marks) = quarters();
    let before = rows_of_each(&mut s, &marks);
    run(&mut s, "shape.size", json!({"ids": [marks[0]], "height": 0.9, "page": 1}));
    assert_ticks_match(&mut s, marks[0], marks[1], "after the first mark is made higher");
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": -0.25, "page": 1}));
    let after = rows_of_each(&mut s, &marks);
    for (mark, (was, now)) in marks.iter().zip(before.iter().zip(&after)).skip(1) {
        assert_eq!(now, was, "the rows of mark {mark} changed");
    }
    assert_ticks_match(&mut s, marks[0], marks[1], "after the timeline moved");
}

#[test]
fn a_taller_middle_mark_keeps_the_rows_of_the_others_and_its_tick_on_the_paper() {
    let (mut s, line, marks) = quarters();
    let before = rows_of_each(&mut s, &marks);
    let middle = marks[2];
    run(&mut s, "shape.size", json!({"ids": [middle], "height": 0.9, "page": 1}));
    assert_ticks_match(&mut s, middle, marks[1], "after the middle mark is made higher");
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": -0.25, "page": 1}));
    let after = rows_of_each(&mut s, &marks);
    for (i, (mark, (was, now))) in marks.iter().zip(before.iter().zip(&after)).enumerate() {
        if i != 2 {
            assert_eq!(now, was, "the rows of mark {mark} changed");
        }
    }
    assert_ticks_match(&mut s, middle, marks[1], "after the timeline moved");
}

#[test]
fn a_timeline_of_two_marks_of_two_heights_uses_the_lower_of_the_two() {
    let (mut s, line, marks) = two_marks();
    let before = rows_of_each(&mut s, &marks);
    run(&mut s, "shape.size", json!({"ids": [marks[0]], "height": 0.9, "page": 1}));
    assert_ticks_match(&mut s, marks[0], marks[1], "after the first of two marks is made higher");
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": -0.25, "page": 1}));
    let after = rows_of_each(&mut s, &marks);
    assert_eq!(after[1], before[1], "the rows of the shorter mark changed");
    assert_ticks_match(&mut s, marks[0], marks[1], "after the timeline moved");
}

#[test]
fn an_undo_gives_the_rows_of_the_marks_back() {
    let (mut s, line, marks) = quarters();
    let before = rows_of_each(&mut s, &marks);
    run(&mut s, "shape.size", json!({"ids": [marks[0]], "height": 0.9, "page": 1}));
    let sized = rows_of_each(&mut s, &marks);
    assert_ne!(sized[0], before[0], "the first mark's rows follow its height in the step that sizes it");
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": -0.25, "page": 1}));
    assert_ticks_match(&mut s, marks[0], marks[1], "after the timeline moved");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(rows_of_each(&mut s, &marks), sized, "after the undo of the move");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(rows_of_each(&mut s, &marks), before, "after the undo of the sizing");
}
