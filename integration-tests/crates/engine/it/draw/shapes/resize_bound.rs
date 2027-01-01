//! `shape.resize` of a shape whose `Height` is a `BOUND`, as BPMN's Text Annotation has one and a file's shape may (`docs/commands/containers.md`
//!). A resize that gives the height the shape has gives none of its own: the `BOUND` is not written, and the box still goes where the
//! resize puts it. A height a lock keeps is another matter and holds its axis.
//!
//! Numbers are inches on a page of the default scale. A window sends each number rounded to a millionth of an inch, which [`sent`] does.

use serde_json::json;

use crate::draw::container::container::{assert_box, boxed, two_in_a_container};
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::{blank_session, run};

const NOTE: &str = "bpmn.text-annotation";
/// Where a note is dropped, and its size then.
const AT: (f64, f64) = (4.0, 4.0);
const WIDTH: f64 = 1.0;
const HEIGHT: f64 = 0.3125;
/// Words that take several lines in a note of any width of these tests.
const LONG: &str = "a run of words long enough to take several lines of the note, and more of them when the note is narrower than as dropped";

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 2.0e-6
}

fn pin(s: &diacraft_engine::Session, id: u32) -> P {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

fn size(s: &diacraft_engine::Session, id: u32) -> P {
    (num(doc(s), id, "Width"), num(doc(s), id, "Height"))
}

/// A number as a window sends it.
fn sent(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

fn resize(s: &mut diacraft_engine::Session, id: u32, (x, y, width, height): (f64, f64, f64, f64)) {
    run(s, "shape.resize", json!({"page": 1, "id": id, "x": x, "y": y, "width": width, "height": height}));
}

fn set(s: &mut diacraft_engine::Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

fn words(s: &mut diacraft_engine::Session, id: u32, text: &str) {
    run(s, "shape.set_text", json!({"page": 1, "id": id, "text": text}));
}

#[test]
fn a_note_given_the_height_it_has_goes_up_and_down_as_asked() {
    for width in [WIDTH, 2.0] {
        let mut s = blank_session();
        let note = drop_shape(&mut s, NOTE, AT.0, AT.1);
        resize(&mut s, note, (4.5, 4.84375, width, HEIGHT));
        let (got, now) = (pin(&s, note), size(&s, note));
        assert!(near(got.0, 4.5 + width / 2.0) && near(got.1, 5.0) && near(now.0, width) && near(now.1, HEIGHT), "width {width}: {got:?} {now:?}");
    }
}

#[test]
fn a_rectangle_whose_height_is_a_bound_goes_where_it_is_put() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", AT.0, AT.1);
    set(&mut s, shape, "Height", "BOUND(1 in,0,FALSE,0.5 in,3 in)");
    resize(&mut s, shape, (3.0, 5.0, 2.0, 1.0));
    let (got, now) = (pin(&s, shape), size(&s, shape));
    assert!(near(got.0, 4.0) && near(got.1, 5.5) && near(now.0, 2.0) && near(now.1, 1.0), "{got:?} {now:?}");
}

#[test]
fn a_turned_or_a_flipped_note_given_its_height_goes_where_it_is_put() {
    // The pin of a note of `width` by `HEIGHT` whose own lower left is at (6, 5): the middle of the note, seen from that corner, turned or flipped.
    type At = fn(f64) -> P;
    let cases: [(&str, serde_json::Value, At); 3] = [
        ("shape.rotate", json!({"angle": 90}), |width| (6.0 - HEIGHT / 2.0, 5.0 + width / 2.0)),
        ("shape.flip", json!({"axis": "vertical"}), |width| (6.0 + width / 2.0, 5.0 - HEIGHT / 2.0)),
        ("shape.flip", json!({"axis": "horizontal"}), |width| (6.0 - width / 2.0, 5.0 + HEIGHT / 2.0)),
    ];
    for (command, mut params, at) in cases {
        for width in [WIDTH, 1.5] {
            let mut s = blank_session();
            let note = drop_shape(&mut s, NOTE, AT.0, AT.1);
            params["ids"] = json!([note]);
            run(&mut s, command, params.clone());
            resize(&mut s, note, (6.0, 5.0, width, HEIGHT));
            let (got, want, now) = (pin(&s, note), at(width), size(&s, note));
            assert!(
                near(got.0, want.0) && near(got.1, want.1) && near(now.1, HEIGHT),
                "{command} {params}, width {width}: {got:?} is not {want:?}, {now:?}"
            );
        }
    }
}

#[test]
fn a_side_pulled_so_that_the_words_wrap_anew_keeps_the_edge_that_was_not_pulled() {
    for width in [0.75, 2.0] {
        for (rounding, what) in [(false, "as the engine holds them"), (true, "as a window sends them")] {
            let mut s = blank_session();
            let note = drop_shape(&mut s, NOTE, AT.0, AT.1);
            words(&mut s, note, LONG);
            let (held, was) = (size(&s, note).1, pin(&s, note));
            assert!(held > HEIGHT + 0.1, "several lines: {held}");
            let (left, low) = (was.0 - WIDTH / 2.0, was.1 - held / 2.0);
            let number = |v: f64| if rounding { sent(v) } else { v };
            resize(&mut s, note, (number(left), number(low), width, number(held)));
            let (now, at) = (size(&s, note), pin(&s, note));
            assert!(
                if width < WIDTH { now.1 > held + 0.05 } else { now.1 < held - 0.05 },
                "width {width} {what}: the words wrap anew: {held} then {}",
                now.1
            );
            assert!(near(at.0, left + width / 2.0) && near(at.1 - now.1 / 2.0, low), "width {width} {what}: {at:?} of {now:?}, not on {left}, {low}");
            // The side gave no height of its own: with one word the note is as low as it was dropped.
            words(&mut s, note, "word");
            assert!(near(size(&s, note).1, HEIGHT), "width {width} {what}: {}", size(&s, note).1);
        }
    }
}

#[test]
fn a_side_pulled_in_past_the_words_moves_nothing_in_the_numbers_of_a_window() {
    for (pulled, lower) in [("the lower side", true), ("the upper side", false)] {
        let mut s = blank_session();
        let note = drop_shape(&mut s, NOTE, AT.0, AT.1);
        words(&mut s, note, LONG);
        let (held, was) = (size(&s, note).1, pin(&s, note));
        assert!(held > HEIGHT + 0.2, "several lines: {held}");
        let low = was.1 - held / 2.0 + if lower { 0.2 } else { 0.0 };
        resize(&mut s, note, (sent(was.0 - WIDTH / 2.0), sent(low), WIDTH, sent(held - 0.2)));
        let (now, at) = (size(&s, note), pin(&s, note));
        assert!(near(now.1, held) && near(at.0, was.0) && near(at.1, was.1), "{pulled}: {at:?} of {now:?}, not {was:?}, {held}");
    }
}

/// On a drawing with a scale of 100 the millionth of an inch of paper that a window rounds to is a ten thousandth of the drawing's unit.
#[test]
fn a_side_pulled_in_past_a_least_height_moves_nothing_on_a_scaled_page() {
    let scale = 100.0;
    for (pulled, lower) in [("the lower side", true), ("the upper side", false)] {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": scale}));
        let shape = drop_shape(&mut s, "rectangle", AT.0, AT.1);
        set(&mut s, shape, "Height", &format!("BOUND({0} in,0,FALSE,{0} in,100000 in)", 1.234_567_89 * scale));
        // In inches of paper, as the command takes them.
        let paper = |s: &diacraft_engine::Session| {
            let ((x, y), (width, height)) = (pin(s, shape), size(s, shape));
            (x / scale, y / scale, width / scale, height / scale)
        };
        let was = paper(&s);
        let low = was.1 - was.3 / 2.0 + if lower { 0.2 } else { 0.0 };
        resize(&mut s, shape, (sent(was.0 - was.2 / 2.0), sent(low), sent(was.2), sent(was.3 - 0.2)));
        let now = paper(&s);
        assert!(near(now.3, was.3) && near(now.0, was.0) && near(now.1, was.1), "{pulled}: {now:?}, not {was:?}");
    }
}

#[test]
fn a_note_with_its_height_locked_stays_at_its_height_on_the_page() {
    let mut s = blank_session();
    let note = drop_shape(&mut s, NOTE, AT.0, AT.1);
    set(&mut s, note, "LockHeight", "1");
    resize(&mut s, note, (4.5, 4.84375, WIDTH, HEIGHT));
    let got = pin(&s, note);
    assert!(near(got.0, 5.0) && near(got.1, AT.1), "{got:?}");
}

/// A container of two squares whose `Height` is a `BOUND` of the height it has, as a file may hold it.
fn bound_container() -> (diacraft_engine::Session, u32, u32, u32) {
    let (mut s, a, b, c) = two_in_a_container();
    let height = num(doc(&s), c, "Height");
    set(&mut s, c, "Height", &format!("BOUND({height} in,0,FALSE,0.5 in,20 in)"));
    (s, a, b, c)
}

#[test]
fn a_container_with_a_bound_for_its_height_grows_upwards_with_a_member() {
    let (mut s, a, _, c) = bound_container();
    let was = boxed(doc(&s), c);
    run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.0, "dy": 0.5}));
    assert_box("grown upwards", boxed(doc(&s), c), (was.0, was.1, was.2, was.3 + 0.5));
}

#[test]
fn a_fit_that_leaves_a_bound_height_as_it_is_carries_the_container_up_with_its_members() {
    let (mut s, a, b, c) = bound_container();
    run(&mut s, "container.auto_resize", json!({"ids": [c], "mode": "none"}));
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": 0.0, "dy": 0.5}));
    let was = boxed(doc(&s), c);
    run(&mut s, "container.fit", json!({"ids": [c]}));
    assert_box("fitted", boxed(doc(&s), c), (was.0, was.1 + 0.5, was.2, was.3 + 0.5));
}

#[test]
fn a_rectangle_locked_in_proportion_grows_in_height_with_the_width_asked() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", AT.0, AT.1);
    set(&mut s, shape, "Width", "2 in");
    set(&mut s, shape, "Height", "BOUND(1 in,0,FALSE,0.5 in,3 in)");
    set(&mut s, shape, "LockAspect", "1");
    let was = pin(&s, shape);
    resize(&mut s, shape, (was.0 - 1.0, was.1 - 0.5, 4.0, 1.0));
    let (got, now) = (pin(&s, shape), size(&s, shape));
    assert!(near(now.0, 4.0) && near(now.1, 2.0) && near(got.0, was.0 + 1.0) && near(got.1, was.1), "{got:?} {now:?}");
}
