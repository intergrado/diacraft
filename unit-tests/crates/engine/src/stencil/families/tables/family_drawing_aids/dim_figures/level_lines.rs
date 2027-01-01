//! A dimension that measures along an axis of the page, with its ends at two heights (S-R14, SV8, read by hand on 2026-12-29): its lines stay level, or plumb, at
//! their height over the begin, and an extension line of its own length goes to each end. The aligned dimensions turn with their ends, and [`super::ordinate_leaders`] has the ordinates.

use super::further_lines::{Number, numbers, place, uprights};
use super::*;
use crate::draw::Reader;

/// The masters that stay level, by their ids within their stencil: the straight ones, their outside forms and the baselines.
const LEVEL: [&str; 6] = ["horizontal", "vertical", "horizontal-outside", "vertical-outside", "horizontal-baseline", "vertical-baseline"];

const STENCILS: [&str; 2] = ["dimensioning-engineering", "dimensioning-architectural"];

/// Whether the dimension `short` measures up the page.
pub(super) fn upright(short: &str) -> bool {
    short.contains("vertical")
}

/// Whether its arrowheads and its number stand outside what it measures.
fn outside(short: &str) -> bool {
    short.ends_with("outside")
}

/// A place of the page as the dimension sees it, in millimetres from its begin: how far along the axis it measures, to the right or up, and how far to the side of its lines, up or to the left.
pub(super) fn seen(s: &Session, id: u32, short: &str, at: P) -> P {
    let (x, y) = ((at.0 - cell(s, id, "BeginX")) * MM, (at.1 - cell(s, id, "BeginY")) * MM);
    if upright(short) { (y, -x) } else { (x, y) }
}

/// The place of the page, in inches, that [`seen`] gives as (`along`, `side`).
pub(super) fn on_the_page(s: &Session, id: u32, short: &str, (along, side): P) -> P {
    let (x, y) = if upright(short) { (-side, along) } else { (along, side) };
    (cell(s, id, "BeginX") + x / MM, cell(s, id, "BeginY") + y / MM)
}

/// Puts an end of the dimension, `begin` or `end`, at (`along`, `side`) from where its begin is.
pub(super) fn put(s: &mut Session, id: u32, short: &str, end: &str, at: P) {
    let (x, y) = on_the_page(s, id, short, at);
    run(s, "shape.set_end", json!({"id": id, "page": 1, "end": end, "x": x, "y": y}));
}

/// Puts the end of the dimension at (`along`, `side`) from its begin.
pub(super) fn put_end(s: &mut Session, id: u32, short: &str, at: P) {
    put(s, id, short, "end", at);
}

/// The lines, arrowheads and strokes of the dimension where they are on the page, as [`seen`].
pub(super) fn lines(s: &Session, id: u32, short: &str) -> Vec<Mark> {
    let mut found = marks(s, id);
    for mark in &mut found {
        for point in &mut mark.points {
            *point = seen(s, id, short, further_lines::on_page(s, id, *point));
        }
    }
    found
}

/// The number that shows, its middle as [`seen`].
fn number_at(s: &Session, id: u32, short: &str) -> (Number, P) {
    let shown = numbers(s, id);
    assert_eq!(shown.len(), 1, "{shown:?}");
    let at = seen(s, id, short, further_lines::on_page(s, id, shown[0].at));
    (shown[0].clone(), at)
}

fn has_line(drawn: &[Mark], a: P, b: P) -> bool {
    of(drawn, Kind::Line).iter().any(|line| near(line[0], a) && near(line[1], b) || near(line[0], b) && near(line[1], a))
}

/// Whether a line goes from `at` along the axis to the other side than `away`.
fn has_tail(drawn: &[Mark], at: P, away: f64) -> bool {
    let is_tail = |from: P, to: P| near(from, at) && (to.1 - at.1).abs() < 0.01 && (to.0 - at.0) * away < -0.1;
    of(drawn, Kind::Line).iter().any(|line| is_tail(line[0], line[1]) || is_tail(line[1], line[0]))
}

/// Asserts that the dimension stands as a draughtsman draws it with its end at (`along`, `side`) from its begin: one line `high` over the begin along its whole length, or a tail outside each end at
/// that height, an extension line from each end to it, and a number at its middle, or before the left end, that says the length along the axis.
fn is_level(s: &Session, id: u32, short: &str, (along, side): P, high: f64, what: &str) {
    let drawn = lines(s, id, short);
    if outside(short) {
        assert!(
            has_tail(&drawn, (0.0, high), along) && has_tail(&drawn, (along, high), -along),
            "{what}: the tails {high} over the begin: {drawn:?}"
        );
    } else {
        assert!(has_line(&drawn, (0.0, high), (along, high)), "{what}: the line {high} over the begin: {drawn:?}");
    }
    assert!(has_line(&drawn, (0.0, 0.0), (0.0, high)), "{what}: the extension line of the begin: {drawn:?}");
    assert!((side - high).abs() < 0.01 || has_line(&drawn, (along, side), (along, high)), "{what}: the extension line of the end: {drawn:?}");
    let pose = Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(s, id)));
    let turn = if upright(short) { 90.0 } else { 0.0 };
    assert!((pose.angle.to_degrees() - turn).abs() < 1.0e-9 && pose.flip_x == (along < 0.0), "{what}: it does not turn: {pose:?}");
    let (number, at) = number_at(s, id, short);
    if outside(short) {
        let clear = at.0 + number.wide / 2.0 < along.min(0.0);
        assert!(clear && (at.1 - high).abs() < 0.01, "{what}: the number before the left end, or the lower one, as high as the tails: {at:?}");
    } else {
        assert!(
            (at.0 - along / 2.0).abs() < 0.01 && at.1 > high - 0.01 && at.1 < high * 1.6,
            "{what}: the number over the middle of the line: {at:?}"
        );
    }
    assert!((cell(s, id, "Width") * MM - along.abs()).abs() < 1.0e-6, "{what}: as wide as it measures");
    assert!(number.says.contains(|c: char| c.is_ascii_digit()), "{what}: {number:?}");
}

/// The reading: the end 20 mm across the line, to either side of the begin and to either side of the line; and between the begin and the line.
#[test]
fn a_dimension_between_two_heights_stays_level_on_both_kinds_of_page() {
    for (page, high) in [("metric", 7.0), ("us", 6.35)] {
        for stencil in STENCILS {
            for short in LEVEL {
                let mut s = drawing(page);
                let id = drop_at(&mut s, &format!("{stencil}.{short}"), AT);
                let says = numbers(&s, id)[0].says.clone();
                let long = cell(&s, id, "Width") * MM;
                for along in [long, -long] {
                    for side in [20.0, -20.0, 3.0, 0.0] {
                        put_end(&mut s, id, short, (along, side));
                        let what = format!("{stencil}.{short} on a {page} page, its end at ({along}, {side})");
                        is_level(&s, id, short, (along, side), high, &what);
                        assert_eq!(numbers(&s, id)[0].says, says, "{what}: the length along the axis");
                    }
                }
            }
        }
    }
}

/// The numbers of the reading, for one master of each kind.
#[test]
fn row_216_as_it_was_read() {
    for (short, side) in [("horizontal", 20.0), ("vertical", -20.0), ("horizontal-baseline", 20.16)] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (25.0, side));
        is_level(&s, id, short, (25.0, side), 7.0, short);
        let (number, at) = number_at(&s, id, short);
        assert_eq!(number.says, "25.00", "{short}");
        assert!(
            (number.turn - if upright(short) { 90.0 } else { 0.0 }).abs() < 0.01 && at.1 > 7.7,
            "{short}: over the line and along it: {number:?} at {at:?}"
        );
        if short == "horizontal-baseline" {
            let sheet = SheetRef::Shape(place(&s, id));
            let reader = Reader::new(s.document().unwrap());
            let length = |row: &str| reader.addr_number(&sheet, &CellAddr::in_row("User", None, diacraft_doc::RowKey::name(row), "Value")) * MM;
            assert!(["Length2", "Length3", "Length4"].iter().all(|row| (length(row) - 12.5).abs() < 0.01), "the three others stay at 12.50");
        }
    }
}

/// The second reading (2026-12-29): the line hangs on the begin, whichever end is the higher one and whichever end was moved, and goes with it; and the outside forms do the same.
#[test]
fn the_line_hangs_on_the_begin_whichever_end_is_the_higher_one() {
    // The end 20 lower, and the begin 20 higher instead: 7 over the begin, 27 over the end.
    for end in ["end", "begin"] {
        let (mut s, id) = dropped("horizontal");
        put(&mut s, id, "horizontal", end, if end == "end" { (25.0, -20.0) } else { (0.0, 20.0) });
        is_level(&s, id, "horizontal", (25.0, -20.0), 7.0, &format!("the {end} moved"));
    }
    // The end 20 higher and the line pulled to 15; then the begin goes 5 down, and the line with it.
    let (mut s, id) = dropped("horizontal");
    put_end(&mut s, id, "horizontal", (25.0, 20.0));
    let to = on_the_page(&s, id, "horizontal", (25.0, 15.0));
    run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": to.0, "y": to.1}));
    is_level(&s, id, "horizontal", (25.0, 20.0), 15.0, "the line pulled to 15");
    put(&mut s, id, "horizontal", "begin", (0.0, -5.0));
    is_level(&s, id, "horizontal", (25.0, 25.0), 15.0, "the begin 5 down");
    // The upper end of an upright one 20 to the left: 7 to the left of the begin, 13 to the right of the end.
    let (mut s, id) = dropped("vertical");
    put_end(&mut s, id, "vertical", (25.0, 20.0));
    is_level(&s, id, "vertical", (25.0, 20.0), 7.0, "the upper end to the left");
    for (short, side) in [("horizontal-outside", 20.0), ("vertical-outside", -20.0)] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (10.0, side));
        is_level(&s, id, short, (10.0, side), 7.0, short);
        let (number, at) = number_at(&s, id, short);
        assert_eq!(number.says, "10.00", "{short}");
        // 7.96 from the begin in the reading, where the block is 7.45 wide: 12 pt and half the block.
        assert!((at.0 + 12.0 / 72.0 * MM + number.wide / 2.0).abs() < 0.01, "{short}: the middle of the number before the begin: {at:?}");
    }
}

/// Two shapes at two heights, both ends glued to points of them, and one of the shapes moved: level before and after, and one Undo brings it back.
#[test]
fn a_dimension_glued_to_points_at_two_heights_stays_level_when_a_shape_moves() {
    for stencil in STENCILS {
        for short in LEVEL {
            let mut s = drawing("metric");
            let second = if upright(short) { (3.0, 8.0) } else { (6.5, 5.6) };
            let (a, b) = (drop_at(&mut s, "rectangle", (4.0, 5.0)), drop_at(&mut s, "rectangle", second));
            let id = drop_at(&mut s, &format!("{stencil}.{short}"), (5.0, 9.0));
            for (end, to) in [("begin", a), ("end", b)] {
                run(&mut s, "connector.reconnect", json!({"id": id, "end": end, "target": {"id": to, "point": 0}}));
            }
            let ends = |s: &Session| {
                let end = (cell(s, id, "EndX"), cell(s, id, "EndY"));
                seen(s, id, short, end)
            };
            let was = ends(&s);
            assert!(was.0.abs() > 10.0 && was.1.abs() > 10.0, "{stencil}.{short}: at two heights: {was:?}");
            is_level(&s, id, short, was, 7.0, &format!("{stencil}.{short}, glued"));
            let said = numbers(&s, id)[0].says.clone();
            let (dx, dy) = if upright(short) { (2.0, 0.0) } else { (0.0, -2.5) };
            run(&mut s, "shape.move", json!({"ids": [b], "dx": dx, "dy": dy}));
            let now = ends(&s);
            assert!((now.1 - was.1).abs() > 40.0, "{stencil}.{short}: the end went along: {now:?}");
            is_level(&s, id, short, now, 7.0, &format!("{stencil}.{short}, its end's shape moved"));
            assert_eq!(numbers(&s, id)[0].says, said, "{stencil}.{short}: a move across the axis changes no length");
            run(&mut s, "shape.move", json!({"ids": [a], "dx": dx, "dy": dy}));
            is_level(&s, id, short, ends(&s), 7.0, &format!("{stencil}.{short}, its begin's shape moved"));
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "edit.undo", json!({}));
            assert!(near(ends(&s), was), "{stencil}.{short}: undone");
            is_level(&s, id, short, was, 7.0, &format!("{stencil}.{short}, undone"));
        }
    }
}

/// The handles go on from there: the first sets how far the line is from the begin, and the one of the number moves the number alone.
#[test]
fn the_handles_of_a_dimension_between_two_heights_set_its_line_and_its_number() {
    for short in LEVEL {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (25.0, 20.0));
        let line = if short.ends_with("baseline") { "Row_4" } else { "Row_1" };
        let to = on_the_page(&s, id, short, (25.0, 30.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": line, "x": to.0, "y": to.1}));
        is_level(&s, id, short, (25.0, 20.0), 30.0, &format!("{short}, its line pulled past the higher end"));
        if short.ends_with("baseline") {
            continue;
        }
        let drawn = marks(&s, id);
        let was = number_at(&s, id, short).1;
        let to = on_the_page(&s, id, short, (4.0, 40.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_2", "x": to.0, "y": to.1}));
        let now = number_at(&s, id, short).1;
        assert!((now.0 - 4.0).abs() < 0.01 && (now.1 - was.1 - 10.0).abs() < 0.01, "{short}: the number at its handle: {now:?}, before {was:?}");
        assert!(same(&marks(&s, id), &drawn), "{short}: the lines stay");
        run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "ResetTextPosition"}));
        assert!(near(number_at(&s, id, short).1, was), "{short}: Reset Text Position");
    }
}

/// A further line of a baseline between two heights stands at its own level, as long as its handle says, and its foot is the handle.
#[test]
fn a_further_line_of_a_baseline_between_two_heights_is_level_too() {
    for short in ["horizontal-baseline", "vertical-baseline"] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (25.0, -20.0));
        let to = on_the_page(&s, id, short, (40.0, -12.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": to.0, "y": to.1}));
        let drawn = lines(&s, id, short);
        assert!(has_line(&drawn, (0.0, 7.0), (25.0, 7.0)) && has_line(&drawn, (0.0, 13.35), (40.0, 13.35)), "{short}: {drawn:?}");
        assert!(has_line(&drawn, (25.0, -20.0), (25.0, 7.0)) && has_line(&drawn, (40.0, -12.0), (40.0, 13.35)), "{short}: the feet: {drawn:?}");
        assert_eq!(numbers(&s, id).into_iter().map(|number| number.says).collect::<Vec<_>>(), ["25.00", "40.00"], "{short}");
    }
}

/// A dimension that holds a lock against turning is not flipped either. In a group that is turned it stays level in the frame of the group.
#[test]
fn a_dimension_between_two_heights_is_not_flipped_and_turns_with_its_group_alone() {
    for short in LEVEL {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (25.0, 20.0));
        let (drawn, turn) = (marks(&s, id), cell(&s, id, "Angle"));
        for axis in ["horizontal", "vertical"] {
            assert!(s.execute("shape.flip", &json!({"ids": [id], "axis": axis})).is_err(), "{short}, {axis}");
            is_level(&s, id, short, (25.0, 20.0), 7.0, &format!("{short}, not flipped {axis}"));
        }
        let other = drop_at(&mut s, "rectangle", (1.5, 1.5));
        let group = run(&mut s, "shape.group", json!({"ids": [id, other], "page": 1}))["id"].as_u64().unwrap();
        run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30.0}));
        let sheet = SheetRef::Shape(place(&s, id));
        let now = Reader::new(s.document().unwrap()).number(&sheet, "Angle");
        assert!((now - turn).abs() < 1.0e-9 && same(&marks(&s, id), &drawn), "{short}: in a turned group its own frame stays: {now}");
    }
}

/// Both ends over each other: no length, one upright piece from end to end and up to the line, and every place is a number.
#[test]
fn a_dimension_whose_ends_stand_over_each_other_says_0() {
    for short in LEVEL {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (0.0, -20.0));
        assert_eq!(numbers(&s, id)[0].says, "0.00", "{short}");
        let drawn = lines(&s, id, short);
        assert!(has_line(&drawn, (0.0, -20.0), (0.0, 7.0)), "{short}: {drawn:?}");
        assert!((cell(&s, id, "Angle").to_degrees() - if upright(short) { 90.0 } else { 0.0 }).abs() < 1.0e-9, "{short}");
    }
}

/// Extension Lines still leaves the line of one end away.
#[test]
fn extension_lines_of_a_dimension_between_two_heights_are_those_of_its_ends() {
    for short in &LEVEL[..4] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (25.0, 20.0));
        for (choice, begin, end) in [("Begin only", true, false), ("End only", false, true), ("Neither", false, false), ("Both", true, true)] {
            run(&mut s, "shapedata.set", json!({"page": 1, "id": id, "row": "ExtensionLines", "value": choice}));
            let drawn = lines(&s, id, short);
            let shows = (has_line(&drawn, (0.0, 0.0), (0.0, 7.0)), has_line(&drawn, (25.0, 20.0), (25.0, 7.0)));
            assert_eq!(shows, (begin, end), "{short}, {choice}: {drawn:?}");
        }
    }
}

/// On a page at 1:100 the line is as far from the begin on paper as at 1:1. The command takes places on paper.
#[test]
fn a_dimension_between_two_heights_is_level_at_a_drawing_scale() {
    // 7 mm, which the masters hold in inches to four places, a hundred times.
    let high = 0.2756 * MM * 100.0;
    for short in LEVEL {
        let mut s = drawing("metric");
        run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
        let to = on_the_page(&s, id, short, (2500.0, 1500.0));
        run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": to.0 / 100.0, "y": to.1 / 100.0}));
        is_level(&s, id, short, (2500.0, 1500.0), high, &format!("{short} at 1:100"));
        assert_eq!(numbers(&s, id)[0].says, "2500.00", "{short}");
    }
}

/// The aligned dimensions lean by their purpose.
#[test]
fn an_aligned_dimension_leans_with_its_ends() {
    for short in ["aligned-even", "aligned-out-even"] {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (20.0, 20.0));
        assert!((cell(&s, id, "Angle").to_degrees() - 45.0).abs() < 1.0e-6, "{short}: {}", cell(&s, id, "Angle").to_degrees());
        assert!(uprights(&marks(&s, id)).iter().all(|line| line.0.is_finite()), "{short}");
    }
}
