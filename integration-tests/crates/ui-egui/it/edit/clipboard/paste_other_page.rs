//! The first paste on another page than the copies came from, or of shapes copied in another drawing: to their old place
//! where any part of it is in the view, else to the middle of the view, for a Cut and for a Copy alike.

use diacraft_engine::draw::shape_frame;
use egui::{Event, Key, Modifiers};
use serde_json::json;

use super::clipboard::{page_step, three};
use super::clipboard_shapes::{Shared, blank, drawing, paste, select, send, settle, window};
use super::paste_after_cut::{close, in_sight, last_on_page, look_at, middle};
use crate::edit::text::editing::{frame_of, key};
use crate::support::{Rest, Window, call, controlled, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;

/// A point of the page far from the rectangle at (3, 6) that [`three`] has selected.
const FAR: (f64, f64) = (8.0, 3.0);

/// Cuts or copies the rectangle that [`three`] has selected, adds a second page and shows it. → the window and the box the rectangle had.
fn onto_a_second_page(cut: bool) -> (Window, (f64, f64, f64, f64)) {
    let (mut w, ids) = three();
    let old = frame_of(&w, ids[0]);
    if cut {
        press(&mut w, "ribbon.Home.Cut");
        w.rest();
    } else {
        key(&mut w, Key::C, CTRL);
    }
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let second = second_page(&w);
    run_command(&mut w, "page.select", json!({"id": second}));
    (w, old)
}

fn second_page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(1).unwrap().id
}

#[test]
fn a_first_paste_on_another_page_goes_into_the_view_when_the_old_place_is_out_of_sight() {
    for cut in [true, false] {
        let (mut w, old) = onto_a_second_page(cut);
        look_at(&mut w, FAR);
        assert!(!in_sight(&w, old), "cut {cut}: the old place is out of sight");
        let (x, y) = middle(&w);
        key(&mut w, Key::V, CTRL);
        assert!(close(last_on_page(&w, 1), (x, y)), "cut {cut}: {:?} is not {:?}", last_on_page(&w, 1), (x, y));
        // The next paste on that page steps on from there.
        let step = page_step(&w);
        key(&mut w, Key::V, CTRL);
        assert!(close(last_on_page(&w, 1), (x + step, y - step)), "cut {cut}: {:?}", last_on_page(&w, 1));
    }
}

#[test]
fn a_first_paste_on_another_page_goes_into_the_view_after_a_paste_on_the_first_page() {
    let (mut w, ids) = three();
    let old = frame_of(&w, ids[0]);
    key(&mut w, Key::C, CTRL);
    key(&mut w, Key::V, CTRL);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let second = second_page(&w);
    run_command(&mut w, "page.select", json!({"id": second}));
    look_at(&mut w, FAR);
    assert!(!in_sight(&w, old), "the old place is out of sight");
    let (x, y) = middle(&w);
    key(&mut w, Key::V, CTRL);
    assert!(close(last_on_page(&w, 1), (x, y)), "{:?} is not {:?}", last_on_page(&w, 1), (x, y));
}

#[test]
fn a_first_paste_on_another_page_goes_to_the_old_place_that_is_in_sight() {
    for cut in [true, false] {
        let (mut w, old) = onto_a_second_page(cut);
        assert!(in_sight(&w, old), "cut {cut}: the whole page shows");
        key(&mut w, Key::V, CTRL);
        assert!(close(last_on_page(&w, 1), (3.0, 6.0)), "cut {cut}: {:?}", last_on_page(&w, 1));
    }
}

/// The second page is smaller: the old place lies off it, in view or not as the person has scrolled.
#[test]
fn a_first_paste_on_a_page_of_another_size_goes_by_what_the_view_shows() {
    for (at, want_old) in [((3.0, 6.0), true), ((2.5, 1.0), false)] {
        let (mut w, old) = onto_a_second_page(false);
        let second = second_page(&w);
        run_command(&mut w, "page.size", json!({"page": second, "width": 5.0, "height": 4.0}));
        look_at(&mut w, at);
        assert_eq!(in_sight(&w, old), want_old, "looking at {at:?}");
        let want = if want_old { (3.0, 6.0) } else { middle(&w) };
        key(&mut w, Key::V, CTRL);
        assert!(close(last_on_page(&w, 1), want), "looking at {at:?}: {:?} is not {want:?}", last_on_page(&w, 1));
    }
}

/// A scale of 1 to 10 is beyond the range: the copy keeps its place and size on paper, and it is that place the view is asked about.
#[test]
fn a_first_paste_on_a_page_of_another_scale_looks_for_the_old_place_on_paper() {
    let (mut w, (left, bottom, width, height)) = onto_a_second_page(false);
    let second = second_page(&w);
    run_command(&mut w, "page.scale", json!({"page": second, "paper": 1.0, "drawing": 10.0}));
    // The right edge of the old place stands 0.2 in inside the left edge of the drawing area.
    look_at(&mut w, FAR);
    let (view, room) = w.state().shown_view().unwrap();
    let (low, high) = view.visible(room);
    look_at(&mut w, (left + width - 0.2 + (high.0 - low.0) / 2.0, bottom + height / 2.0));
    assert!(in_sight(&w, (left, bottom, width, height)), "a part of the old place is in sight");
    key(&mut w, Key::V, CTRL);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(1).unwrap();
    let f = shape_frame(doc, page.id, page.shapes.iter().next().unwrap().id).unwrap();
    assert!(close(((f.x + f.width / 2.0) / 10.0, (f.y + f.height / 2.0) / 10.0), (3.0, 6.0)), "the old place on paper: {f:?}");
}

#[test]
fn a_first_paste_of_shapes_from_another_drawing_goes_by_what_the_view_shows() {
    for (at, want_old) in [((2.0, 6.0), true), ((6.0, 2.0), false)] {
        let desk = Shared::default();
        let mut a = window(drawing(false), 1, &desk, false);
        let mut b = window(blank(), 2, &desk, false);
        select(&mut a, &[1]);
        send(&mut a, Event::Copy);
        settle(&mut a);
        look_at(&mut b, at);
        assert_eq!(in_sight(&b, (1.5, 5.75, 1.0, 0.5)), want_old, "looking at {at:?}");
        let want = if want_old { (2.0, 6.0) } else { middle(&b) };
        paste(&mut b);
        assert!(close(last_on_page(&b, 0), want), "looking at {at:?}: {:?} is not {want:?}", last_on_page(&b, 0));
    }
}

/// A program over the control channel gives its own place or none: with none the paste goes to the old place, in sight or not.
#[test]
fn a_program_s_paste_on_another_page_goes_to_the_old_place() {
    let (mut w, tx) = controlled();
    let program = |w: &mut Window, command: &str, params| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    };
    program(&mut w, "file.new", json!({}));
    program(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 8.0}));
    program(&mut w, "edit.select", json!({"ids": [1]}));
    program(&mut w, "clipboard.copy", json!({}));
    program(&mut w, "page.add", json!({"name": "Second"}));
    let second = second_page(&w);
    program(&mut w, "page.select", json!({"id": second}));
    w.rest();
    look_at(&mut w, (6.0, 2.0));
    assert!(!in_sight(&w, (1.0, 7.0, 2.0, 2.0)), "nothing of the old place, round (2, 8), is in sight");
    program(&mut w, "clipboard.paste", json!({}));
    assert!(close(last_on_page(&w, 1), (2.0, 8.0)), "{:?}", last_on_page(&w, 1));
}
