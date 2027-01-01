//! A press, a drag and a release that reach the window in one frame, as they do on a large page or a slow machine: the drawing and the pane answer as
//! they do to the same drag a frame at a time.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use serde_json::json;

use crate::edit::text::editing::{at, drag_tile_to, drag_with, edit_window, frame_of, legacy_drop, shape_ids};
use crate::support::{Rest, Window, move_to, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

pub(crate) fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

/// A drag from `from` to `to`: the press, three moves and the release.
pub(crate) fn drag_events(from: Pos2, to: Pos2) -> Vec<Event> {
    let mut events = vec![button(from, true)];
    events.extend((1..=3).map(|step| Event::PointerMoved(from + (to - from) * (step as f32 / 3.0))));
    events.push(button(to, false));
    events
}

/// Hovers `pos`, so that egui knows what is there before a press in the next frame.
pub(crate) fn hover(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
}

/// Hands `events` to the window in one frame, then draws the frames that hold back what they hold, and rests.
pub(crate) fn in_one_frame(w: &mut Window, events: Vec<Event>) {
    w.input_mut().events.extend(events);
    for _ in 0..12 {
        w.step();
    }
    w.rest();
}

pub(crate) fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The screen points of a drag between two points of the page, in inches.
pub(crate) fn points(w: &Window, from: (f64, f64), to: (f64, f64)) -> (Pos2, Pos2) {
    (at(w, from.0, from.1), at(w, to.0, to.1))
}

/// Drags between two points of the page within one frame, the pointer over the first before it.
fn quick_drag(w: &mut Window, from: (f64, f64), to: (f64, f64)) {
    let (from, to) = points(w, from, to);
    hover(w, from);
    in_one_frame(w, drag_events(from, to));
}

#[test]
fn a_shape_dragged_within_one_frame_stands_where_it_was_let_go() {
    let mut slow = edit_window(WIDE);
    let moved = legacy_drop(&mut slow, "rectangle", 3.0, 6.0);
    drag_with(&mut slow, (3.0, 6.0), (6.0, 4.0), Modifiers::NONE);

    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (start, before) = (frame_of(&w, id), steps(&w));
    quick_drag(&mut w, (3.0, 6.0), (6.0, 4.0));

    assert_ne!(frame_of(&w, id), start, "the shape moved");
    assert_eq!(frame_of(&w, id), frame_of(&slow, moved), "where a drag of frames leaves it");
    assert_eq!(steps(&w), before + 1, "one undo step");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, id), start);
}

#[test]
fn a_line_drawn_within_one_frame_is_the_line_of_a_drag_of_frames() {
    let mut slow = edit_window(WIDE);
    run_command(&mut slow, "tool.line", json!({}));
    drag_with(&mut slow, (2.0, 2.0), (6.0, 3.0), Modifiers::NONE);
    let drawn = shape_ids(&slow);
    assert_eq!(drawn.len(), 1, "a drag of frames draws the line");

    let mut w = edit_window(WIDE);
    run_command(&mut w, "tool.line", json!({}));
    quick_drag(&mut w, (2.0, 2.0), (6.0, 3.0));

    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1, "the line is drawn");
    assert_eq!(frame_of(&w, ids[0]), frame_of(&slow, drawn[0]));
}

#[test]
fn a_rubber_band_drawn_within_one_frame_selects_what_it_holds() {
    let mut w = edit_window(WIDE);
    let ids = [legacy_drop(&mut w, "rectangle", 3.0, 6.0), legacy_drop(&mut w, "rectangle", 5.0, 6.0)];
    // A drag of frames first: the band starts on bare paper in view and holds both.
    drag_with(&mut w, (1.75, 7.0), (6.5, 4.75), Modifiers::NONE);
    assert_eq!(w.state().selection(), &ids[..]);
    w.state_mut().select(&[]);
    w.rest();

    quick_drag(&mut w, (1.75, 7.0), (6.5, 4.75));

    assert_eq!(w.state().selection(), &ids[..], "both lie wholly inside the band");
}

#[test]
fn a_slider_of_the_format_pane_dragged_within_one_frame_changes_the_value() {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    let transparency = |w: &mut Window| {
        let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
        let answer = w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": page})).unwrap();
        answer["shapes"][0]["fill_transparency"].as_f64().unwrap()
    };
    let (before, was) = (steps(&w), transparency(&mut w));
    let slider = w.state().element("pane.format.fill.transparency.slider").expect("the slider is drawn").rect;
    let from = slider.left_center() + vec2(4.0, 0.0);
    hover(&mut w, from);

    in_one_frame(&mut w, drag_events(from, from + vec2(slider.width() * 0.7, 0.0)));

    let now = transparency(&mut w);
    assert!(now > was + 30.0, "the value is the one it was let go at: {now} from {was}");
    assert_eq!(steps(&w), before + 1, "one step for the whole drag");
}

#[test]
fn a_click_within_one_frame_is_done_in_that_frame() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let pos = at(&w, 3.0, 6.0);
    hover(&mut w, pos);

    w.input_mut().events.extend([button(pos, true), button(pos, false)]);
    w.step();

    assert_eq!(w.state().selection(), &[id], "no frame more is needed");
}

#[test]
fn two_drags_within_one_frame_are_both_made_in_order() {
    let mut w = edit_window(WIDE);
    let first = legacy_drop(&mut w, "rectangle", 2.0, 6.0);
    let second = legacy_drop(&mut w, "rectangle", 2.0, 3.0);
    let (start_first, start_second, before) = (frame_of(&w, first), frame_of(&w, second), steps(&w));
    let (from, to) = points(&w, (2.0, 6.0), (7.0, 6.0));
    let (again, on) = points(&w, (2.0, 3.0), (7.0, 3.0));
    hover(&mut w, from);
    let mut events = drag_events(from, to);
    events.push(Event::PointerMoved(again));
    events.extend(drag_events(again, on));

    in_one_frame(&mut w, events);

    assert_ne!(frame_of(&w, first), start_first, "the first drag was made");
    assert_ne!(frame_of(&w, second), start_second, "and the second");
    assert_eq!(steps(&w), before + 2);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(frame_of(&w, second), start_second, "the second drag is the last step");
    assert_ne!(frame_of(&w, first), start_first);
}

#[test]
fn keys_that_follow_a_drag_within_one_frame_come_after_it() {
    let mut w = edit_window(WIDE);
    let id = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let (start, before) = (frame_of(&w, id), steps(&w));
    let (from, to) = points(&w, (3.0, 6.0), (6.0, 4.0));
    hover(&mut w, from);
    let mut events = drag_events(from, to);
    for pressed in [true, false] {
        events.push(Event::Key { key: Key::Delete, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
    }

    in_one_frame(&mut w, events);

    assert!(shape_ids(&w).is_empty(), "the shape dragged is deleted");
    assert_eq!(steps(&w), before + 2, "the drag, then the deletion");
    run_command(&mut w, "edit.undo", json!({}));
    assert_ne!(frame_of(&w, id), start, "the drag was made before the key was read");
}
