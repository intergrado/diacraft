//! The ordinates (S-R15, SV9; read by hand on 2026-12-29 and 2026-12-30): each number has a leader of its own, square to the set, from the height of the numbers to
//! 4 pt short of its point. Nothing leads to the begin, and nothing leans.

use super::further_lines::{Number, numbers, on_page, place};
use super::level_lines::{lines, on_the_page, put, put_end, seen, upright};
use super::*;
use crate::draw::Reader;

/// The four, by their ids within their stencil, and how long each drops on a metric page, in millimetres.
const FOUR: [(&str, f64); 4] =
    [("ordinate-horizontal", 10.0), ("ordinate-vertical", 10.0), ("ordinate-multi-horizontal", 25.0), ("ordinate-multi-vertical", 25.0)];

/// How far short of its point a leader stops, in millimetres: 4 pt.
const SHORT: f64 = 4.0 / 72.0 * MM;

/// What was read by hand on a metric page (asks 486 and 495, A1 to A4), in millimetres from the begin as they are on the page: the dimension, its end, the places of its leader, and the side of the number.
const READ: [(&str, P, &[P], Side); 11] = [
    ("ordinate-horizontal", (10.0, 0.0), &[(10.0, 5.0), (10.0, 2.5), (10.0, SHORT)], Side::Right),
    ("ordinate-horizontal", (10.0, 20.0), &[(10.0, 5.0), (10.0, 12.5), (10.0, 20.0 - SHORT)], Side::Left),
    ("ordinate-horizontal", (10.0, 5.0), &[(10.0, 5.0), (10.0, 5.0), (10.0, 5.0 + SHORT)], Side::Right),
    ("ordinate-horizontal", (10.0, 6.0), &[(10.0, 5.0), (10.0, 5.5), (10.0, 6.0 - SHORT)], Side::Left),
    ("ordinate-horizontal", (-10.0, 0.0), &[(-10.0, 5.0), (-10.0, 2.5), (-10.0, SHORT)], Side::Right),
    ("ordinate-vertical", (0.0, 10.0), &[(-5.0, 10.0), (-2.5, 10.0), (-SHORT, 10.0)], Side::Right),
    ("ordinate-vertical", (20.0, 10.0), &[(-5.0, 10.0), (7.5, 10.0), (20.0 - SHORT, 10.0)], Side::Right),
    ("ordinate-multi-horizontal", (25.0, 0.0), &[(25.0, 5.0), (25.0, SHORT)], Side::Right),
    ("ordinate-multi-horizontal", (25.0, 20.0), &[(25.0, 5.0), (25.0, 20.0 - SHORT)], Side::Left),
    ("ordinate-multi-vertical", (0.0, 25.0), &[(-5.0, 25.0), (-SHORT, 25.0)], Side::Right),
    ("ordinate-multi-vertical", (20.0, 25.0), &[(-5.0, 25.0), (20.0 - SHORT, 25.0)], Side::Right),
];

/// The side of its leader that a number stands on: on the page to the right of one that goes down and to the left of one that goes up; of the upright ones above and below.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Right,
    Left,
}

/// The leaders that show, in the order of the page: how far along each stands from the begin, the height where it begins, at its number, and the one where it stops.
fn leaders(s: &Session, id: u32, short: &str) -> Vec<(f64, f64, f64)> {
    let mut found = Vec::new();
    for mark in lines(s, id, short) {
        let (first, last) = (mark.points[0], mark.points[mark.points.len() - 1]);
        assert!(matches!(mark.kind, Kind::Line | Kind::Bent), "{short}: {mark:?}");
        assert!(mark.points.iter().all(|point| (point.0 - first.0).abs() < 0.01), "{short}: a leader does not lean: {mark:?}");
        found.push((first.0, first.1, last.1));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

fn are(got: &[(f64, f64, f64)], want: &[(f64, f64, f64)]) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    got.len() == want.len() && got.iter().zip(want).all(|(got, want)| near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2))
}

/// The corners of `leader`, two that lie in one place taken as one.
fn corners(leader: &Mark) -> Vec<P> {
    let mut points = leader.points.clone();
    points.dedup_by(|a, b| near(*a, *b));
    points
}

fn is_drawn(leader: &Mark, want: &[P]) -> bool {
    let got = corners(leader);
    got.len() == want.len() && got.iter().zip(want).all(|(got, want)| near(*got, *want))
}

/// The number that says `says`, and where its middle is, as [`seen`].
fn number(s: &Session, id: u32, short: &str, says: &str) -> (Number, P) {
    let found = numbers(s, id).into_iter().find(|number| number.says == says).unwrap_or_else(|| panic!("no {says} in {:?}", numbers(s, id)));
    let at = seen(s, id, short, on_page(s, id, found.at));
    (found, at)
}

/// Asserts that the number `says` stands beside the place (`along`, `high`), on the `side`, and reads level, or from below.
fn stands_beside(s: &Session, id: u32, short: &str, says: &str, (along, high): P, side: Side, what: &str) {
    let (found, at) = number(s, id, short, says);
    let edge = if side == Side::Right { at.0 - found.wide / 2.0 } else { at.0 + found.wide / 2.0 };
    assert!(near((edge, at.1), (along, high)), "{what}: {says} on the {side:?} of ({along}, {high}): its middle at {at:?}, {found:?}");
    let turn = if upright(short) { 90.0 } else { 0.0 };
    assert!((found.turn - turn).abs() < 0.01, "{what}: it reads level, or from below: {found:?}");
}

fn handle(s: &mut Session, id: u32, row: &str) -> P {
    let listed = run(s, "shape.controls", json!({"id": id, "page": 1}));
    let of = |handle: &serde_json::Value, name: &str| handle[name].as_f64().unwrap() * MM;
    listed["handles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|handle| handle["row"] == row)
        .map(|handle| (of(handle, "local_x"), of(handle, "local_y")))
        .unwrap()
}

/// The drawn paths as dropped, on both kinds of page: one leader, from the number down to 4 pt over the end, and nothing between it and the begin.
#[test]
fn an_ordinate_drops_with_one_short_leader_at_its_end_and_no_line_to_its_begin() {
    for (page, high) in [("metric", 5.0), ("us", 6.35)] {
        for (short, _) in FOUR {
            let mut s = drawing(page);
            let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), AT);
            let long = cell(&s, id, "Width") * MM;
            let what = format!("{short} on a {page} page");
            let drawn = lines(&s, id, short);
            let [leader] = drawn.as_slice() else { panic!("{what}: one path: {drawn:?}") };
            let want: &[P] =
                if short.contains("multi") { &[(long, high), (long, SHORT)] } else { &[(long, high), (long, high / 2.0), (long, SHORT)] };
            assert!(is_drawn(leader, want), "{what}: {leader:?}");
            // Half an inch or 10 mm of a single one (ask 495, A6).
            assert!(short.contains("multi") || (long - if page == "us" { 12.7 } else { 10.0 }).abs() < 0.01, "{what}: {long} long");
            let says = numbers(&s, id)[0].says.clone();
            stands_beside(&s, id, short, &says, (long, high), Side::Right, &what);
        }
    }
}

/// SV9: the end 20 higher, and the height of the number stays with the begin.
#[test]
fn a_leader_goes_up_to_an_end_that_is_higher_and_its_number_stands_on_the_other_side() {
    for (short, long) in FOUR {
        let (mut s, id) = dropped(short);
        let says = format!("{long:.2}");
        put_end(&mut s, id, short, (long, 20.0));
        assert!(are(&leaders(&s, id, short), &[(long, 5.0, 20.0 - SHORT)]), "{short}: {:?}", leaders(&s, id, short));
        stands_beside(&s, id, short, &says, (long, 5.0), Side::Left, short);
        if !short.contains("multi") {
            assert!(near(handle(&mut s, id, "Row_2"), (long, 12.5)), "{short}: the bend half way");
        }
        run(&mut s, "edit.undo", json!({}));
        // The begin 5 higher and the end where it was: the number goes along with the begin.
        put(&mut s, id, short, "begin", (0.0, 5.0));
        assert!(are(&leaders(&s, id, short), &[(long, 5.0, SHORT - 5.0)]), "{short}: {:?}", leaders(&s, id, short));
        stands_beside(&s, id, short, &says, (long, 5.0), Side::Right, &format!("{short}, its begin higher"));
    }
}

/// SV9: with its first handle pulled out and its end 20 higher, a set has one leader up and one down, each with its number on its own side, from one height. The further point does not follow the end.
#[test]
fn each_leader_of_a_set_runs_to_its_own_point() {
    for short in ["ordinate-multi-horizontal", "ordinate-multi-vertical"] {
        let (mut s, id) = dropped(short);
        let to = on_the_page(&s, id, short, (35.0, 0.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": to.0, "y": to.1}));
        assert!(are(&leaders(&s, id, short), &[(25.0, 5.0, SHORT), (35.0, 5.0, SHORT)]), "{short}: {:?}", leaders(&s, id, short));
        put_end(&mut s, id, short, (25.0, 20.0));
        assert!(are(&leaders(&s, id, short), &[(25.0, 5.0, 20.0 - SHORT), (35.0, 5.0, SHORT)]), "{short}: {:?}", leaders(&s, id, short));
        stands_beside(&s, id, short, "25.00", (25.0, 5.0), Side::Left, short);
        stands_beside(&s, id, short, "35.00", (35.0, 5.0), Side::Right, short);
        for row in ["Row_2", "Row_3"] {
            assert!(near(handle(&mut s, id, row), (12.5, 0.0)), "{short}: {row} half way along");
        }
        // The point of the handle over the numbers, and the end back under them: the other way round.
        let to = on_the_page(&s, id, short, (35.0, 12.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": to.0, "y": to.1}));
        put_end(&mut s, id, short, (25.0, -8.0));
        assert!(are(&leaders(&s, id, short), &[(25.0, 5.0, SHORT - 8.0), (35.0, 5.0, 12.0 - SHORT)]), "{short}: {:?}", leaders(&s, id, short));
        stands_beside(&s, id, short, "25.00", (25.0, 5.0), Side::Right, short);
        stands_beside(&s, id, short, "35.00", (35.0, 5.0), Side::Left, short);
        // The height of the numbers is that of the fourth handle.
        let to = on_the_page(&s, id, short, (25.0, 15.0));
        run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_4", "x": to.0, "y": to.1}));
        assert!(are(&leaders(&s, id, short), &[(25.0, 15.0, SHORT - 8.0), (35.0, 15.0, 12.0 + SHORT)]), "{short}: {:?}", leaders(&s, id, short));
        stands_beside(&s, id, short, "35.00", (35.0, 15.0), Side::Right, short);
    }
}

/// The places on the page that were read, one after the other: here nothing is turned back by a quarter.
#[test]
fn the_leaders_and_the_numbers_stand_where_they_were_read_on_the_page() {
    for (short, end, want, side) in READ {
        let (mut s, id) = dropped(short);
        let begin = (cell(&s, id, "BeginX"), cell(&s, id, "BeginY"));
        run(&mut s, "shape.set_end", json!({"id": id, "page": 1, "end": "end", "x": begin.0 + end.0 / MM, "y": begin.1 + end.1 / MM}));
        let from_begin = |at: P| {
            let at = on_page(&s, id, at);
            ((at.0 - begin.0) * MM, (at.1 - begin.1) * MM)
        };
        let what = format!("{short}, its end at {end:?}");
        let mut drawn: Vec<P> = marks(&s, id).iter().flat_map(|mark| mark.points.clone()).map(from_begin).collect();
        let mut want = want.to_vec();
        // Two places in one count once, whichever of the two lists holds them.
        for places in [&mut drawn, &mut want] {
            places.dedup_by(|a, b| near(*a, *b));
        }
        assert!(drawn.len() == want.len() && drawn.iter().zip(&want).all(|(got, want)| near(*got, *want)), "{what}: {drawn:?}");
        let found = &numbers(&s, id)[0];
        let half = if side == Side::Right { found.wide / 2.0 } else { -found.wide / 2.0 };
        let middle = if upright(short) { (want[0].0, want[0].1 + half) } else { (want[0].0 + half, want[0].1) };
        assert!(near(from_begin(found.at), middle), "{what}: the middle of its number at {:?}, not {middle:?}: {found:?}", from_begin(found.at));
    }
}

/// S-R15, ask 495: a point near the height of the numbers has its leader too. It stops 4 pt under a point that is higher than its number and 4 pt over any other, however near that is, and the number
/// changes its side at the height of the number itself.
#[test]
fn a_point_near_the_height_of_its_number_has_a_leader_too() {
    for (short, long) in FOUR {
        let (mut s, id) = dropped(short);
        let says = format!("{long:.2}");
        for (side, stops, stands) in [
            (3.7, 3.7 + SHORT, Side::Right),
            (4.99, 4.99 + SHORT, Side::Right),
            (5.0, 5.0 + SHORT, Side::Right),
            (5.01, 5.01 - SHORT, Side::Left),
            (6.0, 6.0 - SHORT, Side::Left),
            (7.0, 7.0 - SHORT, Side::Left),
        ] {
            put_end(&mut s, id, short, (long, side));
            assert!(are(&leaders(&s, id, short), &[(long, 5.0, stops)]), "{short}, its end at {side}: {:?}", leaders(&s, id, short));
            stands_beside(&s, id, short, &says, (long, 5.0), stands, &format!("{short}, its end at {side}"));
            if !short.contains("multi") {
                assert!(
                    near(handle(&mut s, id, "Row_2"), (long, f64::midpoint(5.0, side))),
                    "{short}, its end at {side}: the bend half way to the end"
                );
            }
        }
    }
}

/// A place that rounding puts beside the height of the number is at that height: the number does not jump to the other side, wherever on the page the dimension stands.
#[test]
fn a_leader_to_a_point_at_the_height_of_its_number_goes_one_way_anywhere_on_the_page() {
    for (short, long) in FOUR {
        let (mut s, id) = dropped(short);
        for step in 0..12_u32 {
            run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.137, "dy": 0.137 / 3.0}));
            put_end(&mut s, id, short, (long, 5.0));
            assert!(are(&leaders(&s, id, short), &[(long, 5.0, 5.0 + SHORT)]), "{short}, step {step}: {:?}", leaders(&s, id, short));
        }
    }
}

/// Ask 495, A4: an end on the other side of the begin takes its leader there, and its number stands on the same side of it on the page and has a sign. A turn and a flip do the same, and the figure
/// stays square to the page. A set and the upright ones go the same way (ours).
#[test]
fn an_end_on_the_other_side_of_the_begin_takes_its_leader_there_and_gives_its_number_a_sign() {
    for (short, long) in FOUR {
        let (mut s, id) = dropped(short);
        let says = format!("-{long:.2}");
        let was = cell(&s, id, "Angle");
        for (end, stops, side) in [(0.0, SHORT, Side::Right), (20.0, 20.0 - SHORT, Side::Left)] {
            put_end(&mut s, id, short, (-long, end));
            assert!(are(&leaders(&s, id, short), &[(-long, 5.0, stops)]), "{short}: {:?}", leaders(&s, id, short));
            stands_beside(&s, id, short, &says, (-long, 5.0), side, &format!("{short}, its end at ({}, {end})", -long));
            let pose = Reader::new(s.document().unwrap()).pose(&SheetRef::Shape(place(&s, id)));
            assert!((pose.angle - was).abs() < 1.0e-9 && pose.flip_x, "{short}: {pose:?}");
        }
        run(&mut s, "shape.rotate", json!({"ids": [id], "by": 45.0}));
        assert!((cell(&s, id, "Angle") - was).abs() < 1.0e-9, "{short}: a turn moves its ends, and it stays square to the page");
        assert_eq!(leaders(&s, id, short).len(), 1, "{short}");
    }
}

/// The sign stands before the whole number in every unit, and an end straight over its begin has none, wherever on the page it stands.
#[test]
fn the_sign_of_an_ordinate_stands_before_its_number_in_every_unit() {
    for (short, long) in FOUR {
        let (mut s, id) = dropped(short);
        put_end(&mut s, id, short, (-long, 0.0));
        for (unit, display, says) in [
            ("Centimeters", "Show Units", format!("-{:.2}cm.", long / 10.0)),
            ("Millimeters", "Don't Show Units", format!("-{long:.2}")),
            ("Feet-Inch (1'-0\")", "Don't Show Units", if long < 20.0 { "-3/8\"".to_owned() } else { "-1\"".to_owned() }),
        ] {
            let rows = json!([{"row": "Units", "value": unit}, {"row": "UnitsDisplay", "value": display}]);
            run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "values": rows}));
            assert_eq!(numbers(&s, id)[0].says, says, "{short} in {unit}");
        }
        let (mut s, id) = dropped(short);
        for step in 0..12_u32 {
            run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.137, "dy": 0.137 / 3.0}));
            put_end(&mut s, id, short, (0.0, 0.0));
            assert_eq!(numbers(&s, id)[0].says, "0.00", "{short}, step {step}");
        }
    }
}

/// Ask 495, A5, where the first handle was moved beside the end: the leader goes from the number square to the height of the second handle, along to the end, and square again. The second handle, half
/// way to the end until it is moved, moves that height alone. Reset Text Position puts the number back.
#[test]
fn the_leader_of_a_number_moved_sideways_has_two_corners_at_the_height_of_the_second_handle() {
    for short in ["ordinate-horizontal", "ordinate-vertical"] {
        let (mut s, id) = dropped(short);
        let first = marks(&s, id);
        for (number, bend) in [((-1.579, 4.579), 2.289), ((14.0, 9.0), 4.5)] {
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": format!("{} mm", number.0)}));
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1.Y", "formula": format!("{} mm", number.1)}));
            let drawn = lines(&s, id, short);
            let want = [number, (number.0, bend), (10.0, bend), (10.0, SHORT)];
            assert!(drawn.len() == 1 && is_drawn(&drawn[0], &want), "{short}: {drawn:?}");
            stands_beside(&s, id, short, "10.00", number, Side::Right, short);
        }
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_2.Y", "formula": "7 mm"}));
        let drawn = lines(&s, id, short);
        let want = [(14.0, 9.0), (14.0, 7.0), (10.0, 7.0), (10.0, SHORT)];
        assert!(drawn.len() == 1 && is_drawn(&drawn[0], &want), "{short}, the second handle moved: {drawn:?}");
        let (mut s, id) = dropped(short);
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1", "formula": "14 mm"}));
        run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Controls.Row_1.Y", "formula": "9 mm"}));
        run(&mut s, "shape.run_action", json!({"page": 1, "id": id, "row": "ResetTextPosition"}));
        assert!(same(&marks(&s, id), &first), "{short}: {:?}", marks(&s, id));
    }
}

/// Glued to points of two shapes at two heights, and one of them moved: the leader follows its point, and the number its begin.
#[test]
fn an_ordinate_glued_to_two_shapes_follows_them_and_stays_square_to_the_page() {
    for (short, _) in FOUR {
        let mut s = drawing("metric");
        let second = if upright(short) { (3.0, 8.0) } else { (6.5, 5.6) };
        let (a, b) = (drop_at(&mut s, "rectangle", (4.0, 5.0)), drop_at(&mut s, "rectangle", second));
        let id = drop_at(&mut s, &format!("dimensioning-engineering.{short}"), (5.0, 9.0));
        for (end, to) in [("begin", a), ("end", b)] {
            run(&mut s, "connector.reconnect", json!({"id": id, "end": end, "target": {"id": to, "point": 0}}));
        }
        let follows = |s: &Session, what: &str| {
            let (along, side) = seen(s, id, short, (cell(s, id, "EndX"), cell(s, id, "EndY")));
            let stops = if side > 5.0 { side - SHORT } else { side + SHORT };
            assert!(
                are(&leaders(s, id, short), &[(along, 5.0, stops)]),
                "{short}, {what}: {:?}, its end at ({along}, {side})",
                leaders(s, id, short)
            );
        };
        follows(&s, "glued");
        let (dx, dy) = if upright(short) { (2.0, 0.0) } else { (0.0, -2.5) };
        run(&mut s, "shape.move", json!({"ids": [b], "dx": dx, "dy": dy}));
        follows(&s, "its end's shape moved");
        run(&mut s, "shape.move", json!({"ids": [a], "dx": dx, "dy": dy}));
        follows(&s, "its begin's shape moved");
    }
}
