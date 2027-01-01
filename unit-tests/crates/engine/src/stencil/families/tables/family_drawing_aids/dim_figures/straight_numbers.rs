//! Where the ends, the handles and the number of a straight dimension with even extension lines stand (M6 and M8 of each, S-R11, SV5): the ends at the feet of the
//! extension lines, the first handle at the end of the dimension line, and the second on the middle of that line with the number 2 pt above it, or on the number past the begin of an outside
//! dimension.

use super::further_lines::{number, numbers, on_page, place, seen, stretch, uprights};
use super::*;
use crate::draw::Reader;

/// The six, and how long each drops, in millimetres.
const SIX: [(&str, f64); 6] = [
    ("horizontal", 25.0),
    ("vertical", 25.0),
    ("aligned-even", 25.0),
    ("horizontal-outside", 10.0),
    ("vertical-outside", 10.0),
    ("aligned-out-even", 10.0),
];

fn is_outside(short: &str) -> bool {
    short.contains("out")
}

/// How far above its handle the middle of the number stands, in millimetres: 2 pt and half of its block, 0.1334 in high.
fn above(short: &str) -> f64 {
    if is_outside(short) { 0.0 } else { (2.0 / 72.0 + 0.0667) * MM }
}

/// Where the middle of the number that shows on a dimension `long` millimetres long stands along the line: half way, or past the begin with the edge of the block 12 pt before it. The block is as
/// wide as the letters of the machine make it, and 0.2934 in at least.
fn along(s: &Session, id: u32, short: &str, long: f64) -> f64 {
    let wide = numbers(s, id)[0].wide;
    assert!(wide > 0.2933 * MM, "{short}: the block is {wide} wide");
    if is_outside(short) { -(wide / 2.0 + 12.0 / 72.0 * MM) } else { long / 2.0 }
}

fn handle(s: &mut Session, id: u32, row: &str) -> P {
    seen(s, id).into_iter().find(|(name, _)| name == row).unwrap_or_else(|| panic!("no handle {row}")).1
}

/// Drags the handle `row` to the place `to` of the frame of the dimension, in millimetres.
fn pull(s: &mut Session, id: u32, row: &str, to: P) {
    let (x, y) = on_page(s, id, to);
    run(s, "shape.move_control", json!({"id": id, "page": 1, "row": row, "x": x, "y": y}));
}

#[test]
fn the_ends_stand_at_the_feet_and_the_number_above_the_line_or_past_its_begin() {
    for (short, long) in SIX {
        let (mut s, id) = dropped(short);
        let along = along(&s, id, short, long);
        for (at, end) in [((0.0, 0.0), ("BeginX", "BeginY")), ((long, 0.0), ("EndX", "EndY"))] {
            let foot = on_page(&s, id, at);
            assert!(far(foot, (cell(&s, id, end.0), cell(&s, id, end.1))) * MM < 0.01, "{short}: {} at the foot {foot:?}", end.0);
        }
        assert!(near(handle(&mut s, id, "Row_1"), (long, 7.0)), "{short}: {:?}", seen(&mut s, id));
        assert!(near(handle(&mut s, id, "Row_2"), (along, 7.0)), "{short}: {:?}", seen(&mut s, id));
        assert!(near(numbers(&s, id)[0].at, (along, 7.0 + above(short))), "{short}: {:?}", numbers(&s, id));
        let ground = Reader::new(s.document().unwrap()).number(&SheetRef::Shape(place(&s, id)), "TextBkgnd");
        assert!((ground - 2.0).abs() < 1.0e-9, "{short}: a white ground: {ground}");
    }
}

#[test]
fn the_number_goes_with_the_length_the_height_of_the_line_and_its_own_handle() {
    for (short, long) in SIX {
        let (mut s, id) = dropped(short);
        stretch(&mut s, id, long * 2.0);
        let middle = along(&s, id, short, long * 2.0);
        assert!(near(handle(&mut s, id, "Row_1"), (long * 2.0, 7.0)), "{short}: the first handle stays at the end: {:?}", seen(&mut s, id));
        assert!(near(numbers(&s, id)[0].at, (middle, 7.0 + above(short))), "{short}, twice as long: {:?}", numbers(&s, id));
        pull(&mut s, id, "Row_1", (long * 2.0, 12.0));
        assert!(near(numbers(&s, id)[0].at, (middle, 12.0 + above(short))), "{short}, its line lifted: {:?}", numbers(&s, id));
        pull(&mut s, id, "Row_2", (3.0, 16.0));
        assert!(near(numbers(&s, id)[0].at, (3.0, 16.0 + above(short))), "{short}, its number dragged: {:?}", numbers(&s, id));
        let steps = s.history().map_or(0, |h| h.undo_len());
        run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "ResetTextPosition"}));
        assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "{short}: one step");
        assert!(near(numbers(&s, id)[0].at, (middle, 12.0 + above(short))), "{short}, put back: {:?}", numbers(&s, id));
        pull(&mut s, id, "Row_1", (long * 2.0, 9.0));
        assert!(near(numbers(&s, id)[0].at, (middle, 9.0 + above(short))), "{short}: and it goes with the line again: {:?}", numbers(&s, id));
    }
}

/// The uneven dimensions have their number at the third handle, and Reset Text Position puts that one back.
#[test]
fn reset_text_position_puts_the_number_of_an_uneven_dimension_back_and_nothing_else() {
    for short in ["aligned-uneven", "aligned-out-uneven"] {
        let (mut s, id) = dropped(short);
        let (was, drawn) = (numbers(&s, id)[0].at, marks(&s, id));
        let wide = if is_outside(short) { 10.0 } else { 25.0 };
        assert!(near(was, (along(&s, id, short, wide), 7.0 + above(short))), "{short}: above the line, or level with it past the begin: {was:?}");
        pull(&mut s, id, "Row_3", (3.0, 16.0));
        assert!(near(numbers(&s, id)[0].at, (3.0, 16.0 + above(short))), "{short}: {:?}", numbers(&s, id));
        run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "ResetTextPosition"}));
        assert!(near(numbers(&s, id)[0].at, was), "{short}: {:?}, before {was:?}", numbers(&s, id));
        assert!(same(&marks(&s, id), &drawn), "{short}: the figure stays");
    }
}

/// SV5, places on the page in millimetres.
#[test]
fn sv5_a_mirrored_dimension_stands_where_the_vector_says() {
    let put = |short: &str, begin: P, end: P| {
        let (mut s, id) = dropped(short);
        for (which, at) in [("begin", begin), ("end", end)] {
            run(&mut s, "shape.set_end", json!({"page": 1, "id": id, "end": which, "x": at.0 / MM, "y": at.1 / MM}));
        }
        (s, id)
    };
    let move_end = |s: &mut Session, id: u32, at: P| {
        run(s, "shape.set_end", json!({"page": 1, "id": id, "end": "end", "x": at.0 / MM, "y": at.1 / MM}));
    };
    let paper = |s: &Session, id: u32, at: P| {
        let (x, y) = on_page(s, id, at);
        (x * MM, y * MM)
    };
    let cells = |s: &Session, id: u32| {
        let pose = Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(s, id)));
        (pose.angle.to_degrees(), pose.flip_x)
    };
    let (mut s, id) = put("horizontal", (100.0, 100.0), (125.0, 100.0));
    let drawn = marks(&s, id);
    move_end(&mut s, id, (75.0, 100.0));
    let (angle, flip) = cells(&s, id);
    assert!(angle.abs() < 1.0e-6 && flip, "{angle} {flip}");
    assert!(near(paper(&s, id, (0.0, 7.0)), (100.0, 107.0)) && near(paper(&s, id, (25.0, 7.0)), (75.0, 107.0)), "the line");
    assert!(near(paper(&s, id, number(&s, id, 25.0).at), (87.5, 107.0 + above("horizontal"))), "{:?}", numbers(&s, id));
    pull(&mut s, id, "Row_1", (25.0, 10.0));
    assert!(near(paper(&s, id, stack(&marks(&s, id))[0]), (75.0, 110.0)), "{:?}", stack(&marks(&s, id)));
    run(&mut s, "shapedata.set", json!({"page": 1, "id": id, "row": "ExtensionLines", "value": "Begin only"}));
    let left = uprights(&marks(&s, id));
    assert!(left.len() == 1 && (paper(&s, id, (left[0].0, 0.0)).0 - 100.0).abs() < 0.01, "{left:?}");
    for _ in 0..2 {
        run(&mut s, "edit.undo", json!({}));
    }
    move_end(&mut s, id, (125.0, 100.0));
    assert!(same(&marks(&s, id), &drawn) && cells(&s, id) == (0.0, false), "as dropped: {:?}", cells(&s, id));
    let (mut s, id) = put("vertical", (100.0, 100.0), (100.0, 125.0));
    move_end(&mut s, id, (100.0, 75.0));
    let (angle, flip) = cells(&s, id);
    assert!((angle - 90.0).abs() < 1.0e-6 && flip, "{angle} {flip}");
    assert!(near(paper(&s, id, (0.0, 7.0)), (93.0, 100.0)) && near(paper(&s, id, (25.0, 7.0)), (93.0, 75.0)), "the line");
    let found = number(&s, id, 25.0);
    assert!(near(paper(&s, id, found.at), (93.0 - above("vertical"), 87.5)) && (found.turn - 90.0).abs() < 0.01, "read from below: {found:?}");
}
