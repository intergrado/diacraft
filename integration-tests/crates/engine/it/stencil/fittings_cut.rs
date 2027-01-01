//! **A part cut into a pipe** (`drain-waste-and-vent-fittings.md` and 2), by a drop: the vectors, what the two pieces keep
//! and what stops a cut. [`menu`] holds the items that join a part without a pointer and let it go.
//!
//! Places are in drawing inches on a page at 1 inch to 1 foot, as in [`super::fittings_join`], whose helpers these tests use.

mod menu;

use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info, shape_frame};
use serde_json::{Value, json};

use super::fittings_join::{NEAR, SCALE, angle, assert_free, choose, data, drop, end, formula, id, meet, near, pin, put, steps, us, write};
use crate::run;

/// What the begin and the end of a line are glued to, each a shape and a connection point counted from 0.
type Glued = (Option<(u32, u32)>, Option<(u32, u32)>);

/// Glues nothing: moves the end `which` of the pipe `id` to the point `to`.
fn set_end(s: &mut Session, id: u32, which: &str, to: (f64, f64)) {
    run(s, "connector.reconnect", json!({"id": id, "end": which, "page": 1, "target": {"x": to.0 / SCALE, "y": to.1 / SCALE}}));
}

/// A pipe from `from` to `to`. It is dropped far from everything, so that its own ends join nothing there.
fn pipe(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    let made = put(s, "pipe", 20.0, 200.0);
    set_end(s, made, "begin", from);
    set_end(s, made, "end", to);
    made
}

/// The place of the begin and of the end of a pipe: its points 2 and 1.
fn line(s: &Session, id: u32) -> ((f64, f64), (f64, f64)) {
    (end(s, id, 1).0, end(s, id, 0).0)
}

fn assert_line(s: &Session, id: u32, begin: (f64, f64), end_at: (f64, f64), what: &str) {
    let got = line(s, id);
    near(got.0, begin, &format!("{what}: its begin"));
    near(got.1, end_at, &format!("{what}: its end"));
}

fn long(s: &Session, id: u32) -> f64 {
    shape_frame(s.document().unwrap(), 1, id).unwrap().width
}

fn shapes(s: &Session) -> usize {
    s.document().unwrap().page(1).unwrap().shapes.len()
}

/// The two pipes that an answer names: the one cut and the one added.
fn split(answer: &Value) -> (u32, u32) {
    let both = (answer["split"]["cut"].as_u64(), answer["split"]["added"].as_u64());
    let (Some(cut), Some(added)) = both else { panic!("no split: {answer}") };
    (u32::try_from(cut).unwrap(), u32::try_from(added).unwrap())
}

/// What the ends of a line are glued to: the shape and the connection point, counted from 0.
fn glued(s: &Session, id: u32) -> Glued {
    let info = connector_info(s.document().unwrap(), 1, id);
    let point = |glue: Option<EndGlue>| match glue {
        Some(EndGlue::Point { shape, index }) => Some((shape, index)),
        _ => None,
    };
    (point(info.begin), point(info.end))
}

// ---- the cut ----------------------------------------------------------------------------------------------------------------------------

/// A wye on a pipe drawn from the top down, the two pieces with their numbers, one undo step.
#[test]
fn a_wye_dropped_on_a_pipe_is_cut_into_it() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    let before = steps(&s);
    let answer = drop(&mut s, "wye", 96.0, 60.0);
    let wye = id(&answer);
    let (cut, added) = split(&answer);
    assert_eq!(cut, pipe, "{answer}");
    assert!(answer["notes"].is_null() && answer["fitted"].is_null(), "{answer}");
    assert_eq!(steps(&s), before + 1, "the drop and the cut are one step");
    near(pin(&s, wye), (98.0102, 60.0), "the pin");
    assert!(angle(&s, wye).abs() < NEAR, "{}", angle(&s, wye));
    assert_line(&s, pipe, (96.0, 108.0), (96.0, 64.8125), "the first piece");
    assert_line(&s, added, (96.0, 55.1875), (96.0, 12.0), "the second");
    assert!((long(&s, pipe) - 43.1875).abs() < NEAR && (long(&s, added) - 43.1875).abs() < NEAR);
    assert_eq!(glued(&s, pipe), (None, Some((wye, 1))), "the first piece holds on to the inlet");
    assert_eq!(glued(&s, added), (Some((wye, 0)), None), "the second to the outlet");
    assert!(meet(&s, (wye, 1), (pipe, 0)) && meet(&s, (wye, 0), (added, 1)));
    assert_eq!((data(&s, added, "Size").as_str(), data(&s, added, "Part")), ("3 in", data(&s, pipe, "Part")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shapes(&s), 1, "one undo takes the wye and the second piece away");
    assert_line(&s, pipe, (96.0, 108.0), (96.0, 12.0), "the pipe is whole again");
}

/// The way the pipe is drawn does not turn the part, which looks to the lower end of the pipe.
#[test]
fn the_same_pipe_drawn_from_the_bottom_up_gives_the_same_wye() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 12.0), (96.0, 108.0));
    let answer = drop(&mut s, "wye", 96.0, 60.0);
    let (wye, (cut, added)) = (id(&answer), split(&answer));
    assert_eq!(cut, pipe);
    near(pin(&s, wye), (98.0102, 60.0), "the pin");
    assert!(angle(&s, wye).abs() < NEAR, "{}", angle(&s, wye));
    assert_line(&s, pipe, (96.0, 12.0), (96.0, 55.1875), "the first piece");
    assert_line(&s, added, (96.0, 64.8125), (96.0, 108.0), "the second");
    assert_eq!((glued(&s, pipe), glued(&s, added)), ((None, Some((wye, 0))), (Some((wye, 1)), None)));
}

/// At one height the part looks to the end of the pipe, and its branch stays up.
#[test]
fn a_tee_in_a_level_pipe_looks_to_the_end_with_its_branch_up() {
    for (from, to, turned) in [((24.0, 60.0), (144.0, 60.0), 90.0), ((144.0, 60.0), (24.0, 60.0), -90.0)] {
        let mut s = us();
        let pipe = pipe(&mut s, from, to);
        let answer = drop(&mut s, "sanitary-tee", 84.0, 60.0);
        let tee = id(&answer);
        assert_eq!(split(&answer).0, pipe);
        assert!((angle(&s, tee) - turned).abs() < NEAR, "{}", angle(&s, tee));
        assert!(end(&s, tee, 2).1.1 > 0.9, "the branch looks up: {:?}", end(&s, tee, 2));
    }
}

/// The pointer's place on the axis is where the middle of the run goes, within half the pipe's width.
#[test]
fn the_part_stands_on_the_axis_under_the_pointer() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    // The pipe is 3.5 in thick: 1.7 in to the side of its axis is on it.
    let answer = drop(&mut s, "coupling", 97.7, 70.0);
    let coupling = id(&answer);
    assert_eq!(split(&answer).0, pipe, "{answer}");
    near(pin(&s, coupling), (96.0, 70.0), "the middle of the run");
    // 2 in from the axis is off it, and nothing is cut.
    let beside = drop(&mut s, "coupling", 98.0, 30.0);
    assert!(beside["split"].is_null() && beside["notes"].is_null(), "{beside}");
}

/// A coupling in a slanting pipe lies along it, and its two faces take the two pieces.
#[test]
fn a_coupling_lies_along_a_slanting_pipe() {
    let mut s = us();
    let pipe = pipe(&mut s, (60.0, 60.0), (108.0, 96.0));
    let answer = drop(&mut s, "coupling", 84.0, 78.0);
    let (coupling, (_, added)) = (id(&answer), split(&answer));
    near(pin(&s, coupling), (84.0, 78.0), "the middle of the run");
    assert!((angle(&s, coupling) + 143.130_102).abs() < 0.001, "{}", angle(&s, coupling));
    // Its run is 3.1875 in long, and the pipe goes 4 across to 3 up.
    let half = 1.59375;
    let face = |sign: f64| (84.0 + sign * 0.8 * half, 78.0 + sign * 0.6 * half);
    assert_line(&s, pipe, (60.0, 60.0), face(-1.0), "the first piece");
    assert_line(&s, added, face(1.0), (108.0, 96.0), "the second");
    assert!(meet(&s, (coupling, 0), (pipe, 0)) && meet(&s, (coupling, 1), (added, 1)));
}

/// The part takes the size, the material and the service of the pipe.
#[test]
fn the_part_takes_the_pipes_size_material_and_service() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    for (row, value) in [("Size", "4 in"), ("Material", "ABS"), ("Service", "Waste")] {
        choose(&mut s, pipe, row, value);
    }
    let answer = drop(&mut s, "sanitary-tee", 96.0, 60.0);
    let (tee, (_, added)) = (id(&answer), split(&answer));
    // The run takes the size; the branch keeps its own row, smaller than the run now.
    assert_eq!((data(&s, tee, "Size").as_str(), data(&s, tee, "Branch").as_str()), ("4 in", "3 in"));
    for part in [tee, added] {
        assert_eq!((data(&s, part, "Material").as_str(), data(&s, part, "Service").as_str()), ("ABS", "Waste"), "{part}");
    }
    assert_eq!(data(&s, added, "Size"), "4 in");
    assert_eq!(data(&s, tee, "Part"), "4 x 4 x 3 in Sanitary Tee, ABS");
    // The answer says the size the part has now.
    let frame = shape_frame(s.document().unwrap(), 1, tee).unwrap();
    near((answer["width"].as_f64().unwrap() * SCALE, answer["height"].as_f64().unwrap() * SCALE), (frame.width, frame.height), "the size");
}

/// What a person's glue holds stays glued after the cut.
#[test]
fn a_pipe_keeps_the_ends_that_were_glued() {
    let mut s = us();
    let (first, second) = (put(&mut s, "coupling", 20.0, 60.0), put(&mut s, "coupling", 160.0, 60.0));
    let pipe = put(&mut s, "pipe", 60.0, 100.0);
    for (which, target, point) in [("begin", first, 0), ("end", second, 1)] {
        let target = json!({"id": target, "point": point});
        run(&mut s, "connector.reconnect", json!({"id": pipe, "end": which, "page": 1, "target": target}));
    }
    assert_eq!(glued(&s, pipe), (Some((first, 0)), Some((second, 1))));
    let was = line(&s, pipe);
    let answer = drop(&mut s, "sanitary-tee", 90.0, 60.0);
    let (tee, (_, added)) = (id(&answer), split(&answer));
    assert_eq!(glued(&s, pipe).0, Some((first, 0)), "the begin as it was");
    assert_eq!(glued(&s, added).1, Some((second, 1)), "the end as it was");
    assert!(glued(&s, pipe).1.is_some_and(|(on, _)| on == tee) && glued(&s, added).0.is_some_and(|(on, _)| on == tee));
    near(line(&s, pipe).0, was.0, "the begin");
    near(line(&s, added).1, was.1, "the end");
}

/// A part that holds by formulas on the end of a pipe (one that was locked when it joined) keeps its place: the second piece has that end now.
#[test]
fn a_part_held_by_the_pipes_end_stays_there() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    write(&mut s, pipe, "LockEnd", "1");
    let coupling = put(&mut s, "coupling", 96.0, 12.0);
    assert!(formula(&s, coupling, "PinX").is_some_and(|text| text.contains(&format!("Sheet.{pipe}!"))), "it holds by formulas");
    write(&mut s, pipe, "LockEnd", "0");
    let at = pin(&s, coupling);
    let answer = drop(&mut s, "wye", 96.0, 60.0);
    let (_, added) = split(&answer);
    near(pin(&s, coupling), at, "it stays");
    assert!(formula(&s, coupling, "PinX").is_some_and(|text| text.contains(&format!("Sheet.{added}!"))), "it holds the second piece");
}

// ---- what stops a cut ---------------------------------------------------------------------------------------------------------------------

/// A run that does not fit is not cut in, and the part stays where it was dropped.
#[test]
fn a_part_that_does_not_fit_in_the_pipe_is_not_cut_in() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 64.5), (96.0, 55.5));
    let answer = drop(&mut s, "wye", 96.0, 60.0);
    let wye = id(&answer);
    assert_eq!(answer["notes"], json!(["The pipe is too short for this Wye. It was not cut."]), "{answer}");
    assert!(answer["split"].is_null() && answer["fitted"].is_null(), "{answer}");
    assert_eq!((shapes(&s), data(&s, wye, "Size").as_str()), (2, "3 in"));
    near(pin(&s, wye), (96.0, 60.0), "where it was dropped");
    assert_line(&s, pipe, (96.0, 64.5), (96.0, 55.5), "the pipe");
}

/// A part without the size of the pipe is not cut in.
#[test]
fn a_part_without_the_size_of_the_pipe_is_not_cut_in() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    choose(&mut s, pipe, "Size", "6 in");
    let answer = drop(&mut s, "vent-tee", 96.0, 60.0);
    let vent = id(&answer);
    assert_eq!(answer["notes"], json!(["Vent Tee has no 6 in size. The pipe was not cut."]), "{answer}");
    assert!(answer["split"].is_null() && answer["fitted"].is_null(), "{answer}");
    assert_eq!((shapes(&s), data(&s, vent, "Size").as_str()), (2, "2 in"));
    near(pin(&s, vent), (96.0, 60.0), "where it was dropped");
    assert_line(&s, pipe, (96.0, 108.0), (96.0, 12.0), "the pipe");
    assert_free(&s, vent);
}

/// A pipe with a locked end is not cut, and a note says so.
#[test]
fn a_locked_pipe_is_not_cut() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    write(&mut s, pipe, "LockBegin", "1");
    let answer = drop(&mut s, "wye", 96.0, 60.0);
    assert_eq!(answer["notes"], json!(["The pipe is locked. It was not cut."]), "{answer}");
    assert!(answer["split"].is_null() && shapes(&s) == 2, "{answer}");
}

/// A pointer on a free end joins and does not cut; a part that is none of the eight cuts nothing.
#[test]
fn only_a_part_of_the_list_is_cut_in_and_a_free_end_comes_first() {
    let mut s = us();
    let pipe = pipe(&mut s, (96.0, 108.0), (96.0, 12.0));
    let at_end = drop(&mut s, "wye", 96.0, 12.0);
    assert!(at_end["split"].is_null() && !at_end["fitted"].is_null(), "{at_end}");
    run(&mut s, "edit.undo", json!({}));
    for kind in ["quarter-bend", "eighth-bend", "reducer", "cleanout", "cap", "p-trap", "closet-flange"] {
        let answer = drop(&mut s, kind, 96.0, 60.0);
        assert!(answer["split"].is_null() && answer["notes"].is_null(), "{kind}: {answer}");
        run(&mut s, "edit.undo", json!({}));
    }
    assert_line(&s, pipe, (96.0, 108.0), (96.0, 12.0), "the pipe");
    for kind in ["sanitary-tee", "double-sanitary-tee", "vent-tee", "test-tee", "wye", "double-wye", "combination-wye-eighth-bend", "coupling"] {
        let answer = drop(&mut s, kind, 96.0, 60.0);
        assert_eq!(split(&answer).0, pipe, "{kind}: {answer}");
        run(&mut s, "edit.undo", json!({}));
    }
}
