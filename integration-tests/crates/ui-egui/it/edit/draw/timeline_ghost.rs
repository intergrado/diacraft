//! A drag of a timeline or of the frame of a Gantt chart shows what goes along with it where the release puts it, and the arrow keys take it along too. The pointer
//! is given to egui as a person's would be; what is checked is the preview, what the last frame painted and the drawing the release leaves.

use diacraft_engine::draw::move_lock::drag_holds;
use egui::{Key, Modifiers, Rect};
use serde_json::json;

use crate::edit::draw::lock_ghost::{drop_at, execute, ghosts, press_and_move, protect, release, screen_box, select, window};
use crate::edit::text::editing::{at, frame_of, hold, key, shape_ids};
use crate::support::{Window, button, move_to};

/// The middle of the timeline's bar between its first two interim marks, where a press takes the timeline.
const HOLD: (f64, f64) = (1.4, 5.0);

/// A timeline from (1, 5) to (6, 5) with a milestone in its middle, the timeline selected. → the window, the timeline and the milestone.
fn timeline() -> (Window, u32, u32) {
    let mut w = window();
    let line = drop_at(&mut w, "timeline.block-timeline", (4.0, 5.0));
    for (end, x) in [("begin", 1.0), ("end", 6.0)] {
        execute(&mut w, "connector.reconnect", json!({"id": line, "end": end, "target": {"x": x, "y": 5.0}, "page": 1}));
    }
    let milestone = drop_at(&mut w, "timeline.diamond-milestone", (3.5, 5.0));
    select(&mut w, &[line]);
    (w, line, milestone)
}

/// How far the shape `id` went from the box `was`.
fn went(w: &Window, id: u32, was: (f64, f64, f64, f64)) -> (f64, f64) {
    let now = frame_of(w, id);
    (now.0 - was.0, now.1 - was.1)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

/// Whether one of the outlines `found` is inside the box `wanted`.
fn has_a_ghost_in(found: &[Rect], wanted: Rect) -> bool {
    found.iter().any(|ghost| wanted.expand(1.0).contains_rect(*ghost))
}

#[test]
fn a_drag_of_a_timeline_shows_its_marks_where_the_release_puts_them() {
    let by = (0.75, 1.5);
    let (mut w, line, milestone) = timeline();
    let marks: Vec<u32> = shape_ids(&w).into_iter().filter(|id| *id != line).collect();
    let was: Vec<_> = marks.iter().map(|id| frame_of(&w, *id)).collect();
    let (from, to) = (at(&w, HOLD.0, HOLD.1), at(&w, HOLD.0 + by.0, HOLD.1 + by.1));
    let there = screen_box(&w, milestone, by);
    press_and_move(&mut w, from, to);
    let preview = w.state().drag_preview().expect("a drag");
    let mut held = preview.held.clone();
    held.sort_unstable();
    assert_eq!(held, marks, "every mark goes along: {preview:?}");
    assert!(has_a_ghost_in(&ghosts(&w), there), "the milestone is drawn where it goes: {there:?}, painted {:?}", ghosts(&w));
    release(&mut w, to);
    for (id, was) in marks.iter().zip(was) {
        let gone = went(&w, *id, was);
        assert!(near(gone, by), "shape {id} went {gone:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_ghost_of_a_mark_with_a_move_lock_stays_on_the_axis() {
    let by = (0.75, 1.5);
    let (mut w, line, milestone) = timeline();
    protect(&mut w, milestone, &["move_x"]);
    select(&mut w, &[line]);
    let was = frame_of(&w, milestone);
    let (from, to) = (at(&w, HOLD.0, HOLD.1), at(&w, HOLD.0 + by.0, HOLD.1 + by.1));
    let there = screen_box(&w, milestone, (0.0, by.1));
    press_and_move(&mut w, from, to);
    assert!(has_a_ghost_in(&ghosts(&w), there), "the milestone goes up only: {there:?}, painted {:?}", ghosts(&w));
    release(&mut w, to);
    let gone = went(&w, milestone, was);
    assert!(near(gone, (0.0, by.1)), "the milestone went {gone:?}");
}

#[test]
fn a_copy_drag_of_a_timeline_shows_and_moves_no_mark() {
    let (mut w, _, milestone) = timeline();
    let was = frame_of(&w, milestone);
    let (from, to) = (at(&w, HOLD.0, HOLD.1), at(&w, HOLD.0 + 0.75, HOLD.1 + 1.5));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    hold(&mut w, Modifiers::CTRL);
    button(&mut w, from, true);
    for step in 1..=6 {
        move_to(&mut w, from + (to - from) * (step as f32 / 6.0));
    }
    let preview = w.state().drag_preview().expect("a drag");
    assert!(preview.delta.is_some(), "the timeline itself is dragged: {preview:?}");
    assert_eq!(preview.held, Vec::<u32>::new(), "{preview:?}");
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
    let gone = went(&w, milestone, was);
    assert!(near(gone, (0.0, 0.0)), "the milestone went {gone:?}");
}

#[test]
fn an_arrow_key_takes_the_marks_of_a_timeline_along() {
    let (mut w, line, _) = timeline();
    let ids = shape_ids(&w);
    let was: Vec<_> = ids.iter().map(|id| frame_of(&w, *id)).collect();
    let from = frame_of(&w, line);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let by = went(&w, line, from);
    assert!(by.1 > 1.0e-3, "the timeline went {by:?}");
    for (id, was) in ids.iter().zip(was) {
        let gone = went(&w, *id, was);
        assert!(near(gone, by), "shape {id} went {gone:?}, the timeline {by:?}");
    }
}

#[test]
fn a_drag_of_a_gantt_frame_holds_every_part_of_the_chart() {
    let mut w = window();
    let frame = drop_at(&mut w, "gantt.gantt-chart-frame", (4.0, 6.0));
    let parts: Vec<u32> = shape_ids(&w).into_iter().filter(|id| *id != frame).collect();
    let holds = drag_holds(w.state().session().document().unwrap(), 1, &[frame]).unwrap();
    let mut along = holds.along().to_vec();
    along.sort_unstable();
    assert_eq!(along, parts, "what the picture of a drag of the frame shows");
}
