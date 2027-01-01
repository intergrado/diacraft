//! A straight dimension whose end passes its begin (S-R11, SV5: Horizontal, Vertical and their outside forms): it is mirrored and does not turn, so that its line and
//! its number stay on the side they were on. An aligned dimension follows its ends in every direction.

use super::further_lines::{Number, numbers, on_page, place, stretch, uprights};
use super::level_lines::{on_the_page, put_end, seen, upright};
use super::*;
use crate::draw::Reader;
use crate::stencil::flowchart_tests::Dir;

/// The four, how long each drops, in millimetres, and whether it measures up the page.
const FOUR: [(&str, f64, bool); 4] =
    [("horizontal", 25.0, false), ("vertical", 25.0, true), ("horizontal-outside", 10.0, false), ("vertical-outside", 10.0, true)];

/// What a person sees of a dimension: how far along its line and to the side of its ends, in millimetres of the page, the middle of its dimension line and the middle of its number stand from
/// its begin, how wide the block of its number is, how the number is turned on the page, and what it says. Along is to the right or up, and the side is above, or left of an upright one.
#[derive(Clone, Debug)]
struct Look {
    line: P,
    number: P,
    wide: f64,
    turn: f64,
    says: String,
    is_mirrored: bool,
}

fn look(s: &Session, id: u32, upright: bool) -> Look {
    let begin = (cell(s, id, "BeginX"), cell(s, id, "BeginY"));
    let seen = |local: P| {
        let at = on_page(s, id, local);
        let (x, y) = ((at.0 - begin.0) * MM, (at.1 - begin.1) * MM);
        if upright { (y, -x) } else { (x, y) }
    };
    let found = numbers(s, id);
    let [Number { says, at, wide, turn, .. }] = found.as_slice() else { panic!("one number: {found:?}") };
    let reader = Reader::new(s.document().unwrap());
    let sheet = SheetRef::Shape(place(s, id));
    let line = (reader.number(&sheet, "Width") * MM / 2.0, 7.0);
    Look { line: seen(line), number: seen(*at), wide: *wide, turn: *turn, says: says.clone(), is_mirrored: reader.pose(&sheet).flip_x }
}

/// Asserts that `now` is `was` with its end on the other side of the begin and `share` times as long. The number of an inside dimension is at the middle of the line again. That of an outside one
/// stands as far beyond the end that is the left one now, or the lower one, as it stood beyond the begin (ask 495, A4).
fn is_mirror_image(now: &Look, was: &Look, share: f64, what: &str) {
    assert!(near(now.line, (-was.line.0 * share, was.line.1)), "{what}: the line on its side: {now:?}, before {was:?}");
    assert!((now.number.1 - was.number.1).abs() < 0.01, "{what}: the number on its side: {now:?}, before {was:?}");
    if was.number.0 < 0.0 {
        // The middle of the line is half its length from the begin, on the side of the end.
        let gap = |look: &Look| (2.0 * look.line.0).min(0.0) - look.number.0 - look.wide / 2.0;
        assert!(gap(was) > 1.0 && (gap(now) - gap(was)).abs() < 0.01, "{what}: the number beyond the left end: {now:?}, before {was:?}");
    } else {
        assert!((now.number.0 - now.line.0).abs() < 0.01, "{what}: the number at the middle of its line: {now:?}, before {was:?}");
    }
    assert!((now.turn - was.turn).abs() < 0.01, "{what}: the number upright: {now:?}, before {was:?}");
    assert!(now.is_mirrored && !was.is_mirrored, "{what}: {now:?}, before {was:?}");
}

/// Ask 495, A4: the middles of the numbers as they were read with the end at (-25, 0), in millimetres from the begin; the upright ones the same turned (ours). That of an outside form was read at
/// -32.958, half of a block 7.45 wide and 12 pt before the end; how wide the block is goes by the font.
#[test]
fn the_numbers_of_dimensions_with_the_end_on_the_other_side_stand_where_they_were_read() {
    for (short, outside) in [("horizontal", false), ("vertical", false), ("horizontal-outside", true), ("vertical-outside", true)] {
        for side in [0.0, 20.0] {
            let (mut s, id) = dropped(short);
            put_end(&mut s, id, short, (-25.0, side));
            let now = look(&s, id, upright(short));
            let want = if outside { -25.0 - 12.0 / 72.0 * MM - now.wide / 2.0 } else { -12.5 };
            assert!((now.number.0 - want).abs() < 0.01 && now.number.1 > 6.99, "{short}, its end {side} to the side: {now:?}");
            assert_eq!(now.says, "25.00", "{short}: a length has no sign");
        }
    }
    for short in ["horizontal-baseline", "vertical-baseline"] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (-25.0, 0.0));
        let to = on_the_page(&s, id, short, (-39.658, 0.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": to.0, "y": to.1}));
        let read = [("25.00", (-12.5, 7.0)), ("39.66", (-19.829, 13.35))];
        let found = numbers(&s, id);
        assert_eq!(found.len(), 2, "{short}: {found:?}");
        for (number, (says, (along, high))) in found.iter().zip(read) {
            let at = seen(&s, id, short, on_page(&s, id, number.at));
            assert!(number.says == says && (at.0 - along).abs() < 0.01, "{short}: {number:?} at {at:?}");
            assert!(at.1 > high - 0.01 && at.1 < high + 3.0, "{short}: over its line: {number:?} at {at:?}");
        }
    }
}

fn is_as_before(now: &Look, was: &Look, what: &str) {
    let same = near(now.line, was.line) && near(now.number, was.number) && (now.turn - was.turn).abs() < 0.01;
    assert!(same && now.says == was.says && now.is_mirrored == was.is_mirrored, "{what}: {now:?}, before {was:?}");
}

#[test]
fn an_end_dragged_past_the_begin_mirrors_a_straight_dimension_and_dragged_back_restores_it() {
    for (short, long, upright) in FOUR {
        let (mut s, id) = dropped(short);
        let (was, drawn) = (look(&s, id, upright), marks(&s, id));
        assert!(was.line.1 > 0.0, "{short}: above the ends, or left of them: {was:?}");
        stretch(&mut s, id, -long * 1.5);
        let past = look(&s, id, upright);
        is_mirror_image(&past, &was, 1.5, short);
        assert_eq!(past.says, format!("{:.2}", long * 1.5), "{short}");
        assert_eq!(counts(&marks(&s, id)), counts(&drawn), "{short}: the same lines and arrowheads");
        run(&mut s, "edit.undo", json!({}));
        is_as_before(&look(&s, id, upright), &was, &format!("{short}, after Undo"));
        run(&mut s, "edit.redo", json!({}));
        is_as_before(&look(&s, id, upright), &past, &format!("{short}, after Redo"));
        // The way is the one from the begin to the end, so back is less than 0 again.
        stretch(&mut s, id, -long);
        is_as_before(&look(&s, id, upright), &was, &format!("{short}, dragged back"));
        assert!(same(&marks(&s, id), &drawn), "{short}: the same figure");
    }
}

#[test]
fn a_dimension_glued_to_a_shape_that_goes_to_the_other_side_is_mirrored() {
    for (short, _, upright) in FOUR {
        let mut s = drawing("metric");
        let second = if upright { (4.0, 7.0) } else { (6.5, 5.0) };
        let (a, b) = (drop_at(&mut s, "rectangle", (4.0, 5.0)), drop_at(&mut s, "rectangle", second));
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), (5.0, 8.0));
        for (end, to) in [("begin", a), ("end", b)] {
            run(&mut s, "connector.reconnect", json!({"id": id, "end": end, "target": {"id": to, "point": 0}}));
        }
        let was = look(&s, id, upright);
        let (dx, dy) = if upright { (0.0, -4.0) } else { (-5.0, 0.0) };
        run(&mut s, "shape.move", json!({"ids": [b], "dx": dx, "dy": dy}));
        // It was 2 or 2.5 inches long, and is as long on the other side.
        is_mirror_image(&look(&s, id, upright), &was, 1.0, &format!("{short}, its end's shape moved"));
        assert_eq!(look(&s, id, upright).says, was.says, "{short}");
        run(&mut s, "edit.undo", json!({}));
        is_as_before(&look(&s, id, upright), &was, &format!("{short}, after Undo"));
        // The begin's shape past the end's is the same.
        run(&mut s, "shape.move", json!({"ids": [a], "dx": -dx, "dy": -dy}));
        is_mirror_image(&look(&s, id, upright), &was, 1.0, &format!("{short}, its begin's shape moved"));
    }
}

/// SV5: an end typed as a cell does the same, handle 1 stays at the end and lifts the line, and Begin only leaves the extension line at the begin, wherever that is now.
#[test]
fn a_mirrored_dimension_keeps_its_first_handle_and_the_choice_of_its_extension_lines() {
    for (short, long, upright) in FOUR {
        let (mut s, id) = dropped(short);
        let was = look(&s, id, upright);
        let (end, begin) = if upright { ("EndY", "BeginY") } else { ("EndX", "BeginX") };
        let typed = format!("{} in", cell(&s, id, begin) - long / MM);
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": end, "formula": typed}));
        is_mirror_image(&look(&s, id, upright), &was, 1.0, &format!("{short}, its end typed"));
        let (x, y) = on_page(&s, id, (long, 10.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": x, "y": y}));
        let heights: Vec<f64> = stack(&marks(&s, id)).iter().map(|line| line.1).collect();
        assert!(!heights.is_empty() && heights.iter().all(|height| (height - 10.0).abs() < 0.01), "{short}: 3 mm higher: {heights:?}");
        run(&mut s, "shapedata.set", json!({"page": 1, "id": id, "row": "ExtensionLines", "value": "Begin only"}));
        let left = uprights(&marks(&s, id));
        assert!(left.len() == 1 && left[0].0.abs() < 0.01, "{short}: the line at the begin alone: {left:?}");
    }
}

#[test]
fn a_mirrored_dimension_is_the_same_in_a_file_and_goes_back_from_there() {
    let dir = Dir::new();
    for (short, long, upright) in FOUR {
        let (mut s, id) = dropped(short);
        let was = look(&s, id, upright);
        stretch(&mut s, id, -long);
        let past = look(&s, id, upright);
        for extension in ["vsdx", "diacraft"] {
            let path = dir.path(&format!("{short}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::new();
            run(&mut back, "file.open", json!({"path": path}));
            is_as_before(&look(&back, id, upright), &past, &format!("{short}.{extension}"));
            stretch(&mut back, id, -long);
            is_as_before(&look(&back, id, upright), &was, &format!("{short}.{extension}, dragged back"));
        }
    }
}

/// A flip and a turn of a group are the group's: the dimension in it keeps its cells, whichever way its ends then run on the page.
#[test]
fn a_dimension_in_a_flipped_or_a_turned_group_keeps_its_own_frame() {
    const HELD: [&str; 7] = ["FlipX", "FlipY", "Angle", "BeginX", "BeginY", "EndX", "EndY"];
    for (short, _, upright) in FOUR {
        let (mut s, id) = dropped(short);
        let other = drop_at(&mut s, "rectangle", (1.5, 1.5));
        let group = run(&mut s, "shape.group", json!({"ids": [id, other], "page": 1}))["id"].as_u64().unwrap();
        let read = |s: &Session| {
            let reader = Reader::new(s.document().unwrap());
            let sheet = SheetRef::Shape(place(s, id));
            HELD.map(|name| reader.number(&sheet, name))
        };
        let (was, drawn) = (read(&s), marks(&s, id));
        for (command, how) in [
            ("shape.flip", json!({"ids": [group], "axis": "horizontal"})),
            ("shape.flip", json!({"ids": [group], "axis": "vertical"})),
            ("shape.rotate", json!({"ids": [group], "angle": 180.0})),
        ] {
            run(&mut s, command, how.clone());
            let now = read(&s);
            assert!(now.iter().zip(was).all(|(now, was)| (now - was).abs() < 1.0e-9), "{short} (up: {upright}), {how}: {now:?}, before {was:?}");
            assert!(same(&marks(&s, id), &drawn), "{short}, {how}");
        }
    }
}

/// The aligned dimensions turn with their ends, as they did.
#[test]
fn an_aligned_dimension_turns_with_its_ends() {
    for short in ["aligned-even", "aligned-out-even"] {
        let (mut s, id) = dropped(short);
        let turned = |s: &Session| {
            let pose = Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(s, id)));
            assert!(!pose.flip_x && !pose.flip_y, "{short}: not mirrored");
            pose.angle.to_degrees().rem_euclid(360.0)
        };
        let was = turned(&s);
        stretch(&mut s, id, -20.0);
        assert!((turned(&s) - (was + 180.0).rem_euclid(360.0)).abs() < 0.01, "{short}: {} from {was}", turned(&s));
    }
}
