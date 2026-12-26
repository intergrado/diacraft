//! A drag of a segment's round mark never straightens it: let go on the chord the row is an elliptical arc drawn flat, and its mark stays.

use egui::Modifiers;

use crate::edit::points::edit_points::{WIDE, kinds, mark, near_p, next_undo, pencil_on_a_path, undo_steps};
use crate::edit::text::editing::{at, drag_with, edit_window};
use crate::support::{Rest as _, button, move_to};

#[test]
fn a_mark_dragged_back_to_the_line_leaves_an_arc_with_its_mark_on_it() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    drag_with(&mut w, (5.0, 3.0), (5.0, 2.25), Modifiers::NONE);
    assert_eq!(kinds(&w, id)[1], "EllipticalArcTo");
    let steps = undo_steps(&w);
    drag_with(&mut w, (5.0, 2.25), (5.0, 3.0), Modifiers::NONE);
    assert_eq!(kinds(&w, id), ["MoveTo", "EllipticalArcTo", "LineTo", "LineTo"], "no drag straightens the row");
    assert_eq!(undo_steps(&w), steps + 1);
    assert_eq!(next_undo(&w).as_deref(), Some("Edit Segment"));
    assert!(near_p(mark(&w, "control", 2), (5.0, 3.0)), "the round mark still shows, on the chord: {:?}", mark(&w, "control", 2));
}

#[test]
fn a_mark_dragged_away_and_back_in_one_drag_changes_nothing() {
    let mut w = edit_window(WIDE);
    let id = pencil_on_a_path(&mut w);
    let steps = undo_steps(&w);
    let (from, away) = (at(&w, 5.0, 3.0), at(&w, 5.0, 2.25));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, away);
    move_to(&mut w, from);
    button(&mut w, from, false);
    w.rest();
    assert_eq!(undo_steps(&w), steps, "a drag that came back to where it began sends nothing");
    assert_eq!(kinds(&w, id)[1], "LineTo");
}
