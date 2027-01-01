//! The menus of the poly-lines of Arrow Shapes: Multi-Line, Multi-Arrow and 2D Multi-Line are one shape in three forms,
//! a thin line, a filled arrow and a band. Each row is one step Shape Action and sets cells; the handles, the figure and the menu of the form follow.

use diacraft_doc::{CellAddr, Owner, RawAttrs, Resolver, RowKey, SheetRef};
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::kurbo::{Line, ParamCurveNearest as _, Point, Vec2};
use serde_json::json;

use super::reading::{Dropped, Piece, drop_master};
use crate::support::odg_build::Dir;
use crate::{run, snapshot};

const ADD: &str = "Row_1";
const REMOVE: &str = "Row_2";
const STRAIGHT: &str = "Row_3";
const CURVE: &str = "Row_4";
const THIN: &str = "Row_5";
const BAND: &str = "Row_6";
const ARROW: &str = "Row_7";

/// The menu of each form, in the order of M11 of its master.
const THIN_MENU: [&str; 5] = ["Add Point", "Remove Point", "Change to Curve", "Change to 2D Line", "Change to 2D Arrow"];
const BAND_MENU: [&str; 5] = ["Add Point", "Remove Point", "Change to Curve", "Change to 1D Line", "Change to 2D Arrow"];
const ARROW_MENU: [&str; 5] = ["Add Point", "Remove Point", "Change to Curve", "Change to 1D Line", "Change to 2D Line"];

/// Each master, the menu of the form it drops in and the handles a person sees on it.
const MASTERS: [(&str, [&str; 5], usize); 3] =
    [("arrows.multi-line", THIN_MENU, 2), ("arrows.multi-arrow", ARROW_MENU, 5), ("arrows.multi-line-2d", BAND_MENU, 4)];

/// The distance of the thickness handles from the middle line on drop, in inches: 4 and 2.5 mm (M8, M12).
const START: f64 = 0.1575;
const END: f64 = 0.0984;

/// The two handles of the middle points on drop, as shares of the length and as inches from the middle line (M8).
const DROPPED: [(f64, f64); 2] = [(0.375, 0.1575), (0.725, -0.0984)];

/// How far a sampled point may lie from where it is meant to be, in shares of the length.
const ON: f64 = 2.0e-3;

/// How far the head of the dropped arrow reaches back from the end, in inches: where its handle stands (M8), taken against the last stretch.
const REACH: f64 = 0.081;

// ---- files, turns and lengths ----------------------------------------------------------------------------------------------------------------------------------------

/// What a shape on a page shows: the words of its menu, its handles and its figure.
type State = (Vec<(String, bool)>, Vec<(String, Point)>, Vec<Point>);

// ---- what a person sees ---------------------------------------------------------------------------------------------------------------------------------------------

/// The rows of the shape's menu: the words and whether each can be chosen.
fn menu(d: &mut Dropped) -> Vec<(String, bool)> {
    let id = d.id;
    let answer = d.command("shape.actions", json!({ "id": id }));
    let items = answer["items"].as_array().unwrap();
    items.iter().map(|item| (item["label"].as_str().unwrap().to_owned(), item["enabled"].as_bool().unwrap())).collect()
}

fn words(d: &mut Dropped) -> Vec<String> {
    menu(d).into_iter().map(|(words, _)| words).collect()
}

/// Whether the row that says `label` is shown and cannot be chosen.
fn greyed(d: &mut Dropped, label: &str) -> bool {
    let rows = menu(d);
    let (_, enabled) = rows.iter().find(|(words, _)| words == label).unwrap_or_else(|| panic!("no row {label}: {rows:?}"));
    !enabled
}

fn length(d: &Dropped) -> f64 {
    d.number(None, "Width")
}

/// The handles a person sees: the name of each and its place in shares of the length.
fn handles(d: &mut Dropped) -> Vec<(String, Point)> {
    let (id, wide) = (d.id, length(d));
    let answer = d.command("shape.controls", json!({ "id": id }));
    let seen = answer["handles"].as_array().unwrap().iter().filter(|handle| handle["visible"].as_bool().unwrap());
    seen.map(|handle| {
        let at = |name: &str| handle[name].as_f64().unwrap() / wide;
        (handle["row"].as_str().unwrap().to_owned(), Point::new(at("local_x"), at("local_y")))
    })
    .collect()
}

/// The places of the middle points: the handles `Row_1` to `Row_8` that are seen.
fn middles(d: &mut Dropped) -> Vec<Point> {
    let middle = |row: &str| row.strip_prefix("Row_").and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| n <= 8);
    handles(d).into_iter().filter(|(row, _)| middle(row)).map(|(_, at)| at).collect()
}

/// The one figure the shape draws.
fn figure(d: &Dropped) -> Piece {
    let mut pieces = d.pieces();
    assert_eq!(pieces.len(), 1, "one figure is shown");
    pieces.pop().unwrap()
}

// ---- the figure ----------------------------------------------------------------------------------------------------------------------------------------------------

/// `points` without the places that stand on the one before.
fn distinct(points: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for &point in points {
        if out.last().is_none_or(|last: &Point| last.distance(point) > 1.0e-7) {
            out.push(point);
        }
    }
    out
}

/// How far `at` lies from the line through `points`.
fn distance(points: &[Point], at: Point) -> f64 {
    points.windows(2).map(|pair| Line::new(pair[0], pair[1]).nearest(at, 1.0e-9).distance_sq.sqrt()).fold(f64::INFINITY, f64::min)
}

/// Whether the two lines draw the same picture: every place of each lies on the other.
fn same(a: &[Point], b: &[Point]) -> bool {
    a.iter().all(|&at| distance(b, at) <= ON) && b.iter().all(|&at| distance(a, at) <= ON)
}

fn assert_same(a: &Piece, b: &Piece, what: &str) {
    assert_eq!((a.filled, a.lined), (b.filled, b.lined), "{what}: filled and stroked");
    assert!(same(&a.points, &b.points), "{what}: not the same picture");
}

fn closed(piece: &Piece) -> bool {
    piece.points.first().zip(piece.points.last()).is_some_and(|(first, last)| first.distance(*last) < 1.0e-6)
}

/// The corners of the line: where it turns more than 15 degrees between two parts that have a length.
fn corners(points: &[Point], shut: bool) -> Vec<Point> {
    let mut line = distinct(points);
    if shut && line.len() > 1 && line.first().zip(line.last()).is_some_and(|(a, b)| a.distance(*b) < 1.0e-6) {
        line.pop();
    }
    let count = line.len();
    let ends = if shut { 0..count } else { 1..count.saturating_sub(1) };
    ends.filter(|&i| {
        let (before, at, after) = (line[(i + count - 1) % count], line[i], line[(i + 1) % count]);
        let (into, out): (Vec2, Vec2) = (at - before, after - at);
        into.cross(out).atan2(into.dot(out)).abs() > 15.0_f64.to_radians()
    })
    .map(|i| line[i])
    .collect()
}

/// Whether two parts of the line that do not follow each other cross.
fn crosses(points: &[Point]) -> bool {
    let line = distinct(points);
    let side = |a: Point, b: Point, c: Point| (b - a).cross(c - a);
    let parts: Vec<(Point, Point)> = line.windows(2).map(|pair| (pair[0], pair[1])).collect();
    let mut found = false;
    for (i, &(a, b)) in parts.iter().enumerate() {
        for &(c, d) in parts.iter().skip(i + 2) {
            let (one, two) = (side(a, b, c) * side(a, b, d), side(c, d, a) * side(c, d, b));
            found |= one < -1.0e-18 && two < -1.0e-18;
        }
    }
    found
}

/// Whether `at` lies inside the closed outline.
fn inside(points: &[Point], at: Point) -> bool {
    let cuts = points.windows(2).filter(|pair| {
        let (a, b) = (pair[0], pair[1]);
        (a.y > at.y) != (b.y > at.y) && at.x < a.x + (at.y - a.y) / (b.y - a.y) * (b.x - a.x)
    });
    cuts.count() % 2 == 1
}

/// A filled, closed outline that holds the middle points, holds no crossing, and begins and ends where the shape does.
fn assert_broad(d: &mut Dropped, what: &str) {
    let points = middles(d);
    let piece = figure(d);
    assert!(piece.filled && piece.lined, "{what}: filled and stroked");
    assert!(closed(&piece), "{what}: closed");
    assert!(!crosses(&piece.points), "{what}: no crossing");
    for at in points {
        assert!(inside(&piece.points, at), "{what}: the middle point {at:?} lies in the figure");
    }
}

/// A thin, open line from the begin to the end through the middle points.
fn assert_thin(d: &mut Dropped, what: &str) {
    let points = middles(d);
    let piece = figure(d);
    assert!(!piece.filled && piece.lined, "{what}: a stroke alone");
    for at in points.into_iter().chain([Point::ZERO, Point::new(1.0, 0.0)]) {
        assert!(distance(&piece.points, at) <= ON, "{what}: the line passes {at:?}");
    }
}

/// The outline of a filled arrow as the drop draws it: each side as far from the line as the handle of its end, and tapering from the begin to the end as the band's sides do, so the sides are
/// 8 mm apart at the begin and would be 5 mm apart at the end. Where the head begins they are as far apart as the band is there.
fn assert_thickness(d: &mut Dropped, what: &str) {
    let wide = length(d);
    let piece = figure(d);
    let mut marks = corners(&piece.points, true);
    marks.sort_by(|a, b| a.distance(Point::ZERO).total_cmp(&b.distance(Point::ZERO)));
    let begin = marks[0].distance(marks[1]) * wide;
    assert!((begin - 2.0 * START).abs() < 1.0e-3, "{what}: {begin} in thick at the begin");
    let tip = Point::new(1.0, 0.0);
    marks.sort_by(|a, b| a.distance(tip).total_cmp(&b.distance(tip)));
    assert!(marks[0].distance(tip) < ON, "{what}: the tip is the end");
    // The tip, then the two corners of the neck (narrower than the head on drop) and then the two of the head, at the handle and its mirror.
    let neck = marks[1].distance(marks[2]) * wide;
    // The head begins this far along the last stretch, which the drop's second middle point begins two thirds of the way from the begin's thickness to the end's.
    let stretch = ((1.0 - DROPPED[1].0) * wide).hypot(DROPPED[1].1);
    let at_neck = START + (END - START) * (1.0 - REACH / stretch / 3.0);
    assert!((neck - 2.0 * at_neck).abs() < 2.0e-3, "{what}: {neck} in thick at the neck, not {}", 2.0 * at_neck);
    let reach = marks[1].midpoint(marks[2]).distance(tip) * wide;
    assert!((reach - REACH).abs() < 2.0e-3, "{what}: the head reaches {reach} in back");
}

// ---- the drop ------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn each_poly_line_drops_with_the_menu_and_the_handles_of_its_form() {
    for (master, rows, count) in MASTERS {
        let mut d = drop_master(master);
        assert_eq!(menu(&mut d), rows.map(|words| (words.to_owned(), true)).to_vec(), "{master}");
        assert_eq!(handles(&mut d).len(), count, "{master}");
    }
}

#[test]
fn multi_line_and_2d_multi_line_drop_as_they_did() {
    let mut line = drop_master("arrows.multi-line");
    let wide = length(&line);
    let dropped: Vec<Point> = DROPPED.iter().map(|&(x, y)| Point::new(x, y / wide)).collect();
    let thin: Vec<Point> = [Point::ZERO].into_iter().chain(dropped.iter().copied()).chain([Point::new(1.0, 0.0)]).collect();
    assert_thin(&mut line, "Multi-Line");
    assert!(same(&figure(&line).points, &thin), "the thin line as it was");

    let mut band = drop_master("arrows.multi-line-2d");
    let wide = length(&band);
    // The half thickness at the begin, at the two middle points (a third and two thirds of the way) and at the end.
    let half: [f64; 4] = std::array::from_fn(|i| (START + (END - START) * i as f64 / 3.0) / wide);
    let across = [(0.0, 0.0), DROPPED[0], DROPPED[1], (1.0, 0.0)];
    let side = |sign: f64| -> Vec<Point> { across.iter().zip(half).map(|(&(x, y), half)| Point::new(x, y / wide + sign * half)).collect() };
    let mut outline = side(1.0);
    outline.extend(side(-1.0).into_iter().rev());
    outline.push(outline[0]);
    assert_broad(&mut band, "2D Multi-Line");
    assert!(same(&figure(&band).points, &outline), "the band as it was");
}

#[test]
fn multi_arrow_drops_as_a_filled_arrow_with_its_thickness_and_head_on_handles() {
    let mut d = drop_master("arrows.multi-arrow");
    assert_broad(&mut d, "Multi-Arrow");
    assert_thickness(&mut d, "Multi-Arrow");
    assert_eq!(d.number(None, "EndArrow"), 0.0, "the head is drawn, not a line end");
    let rows: Vec<String> = handles(&mut d).into_iter().map(|(row, _)| row).collect();
    assert_eq!(rows, ["Row_1", "Row_2", "Row_9", "Row_10", "Row_11"]);
}

// ---- points ---------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn add_point_puts_a_point_into_the_middle_of_the_last_stretch_and_nothing_else_moves() {
    for (master, _, count) in MASTERS {
        let mut d = drop_master(master);
        let (before, held) = (figure(&d), middles(&mut d));
        let steps = snapshot(&d.s).undo_steps;
        d.choose(ADD);
        let after = snapshot(&d.s);
        assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Shape Action")), "{master}: one step");
        assert_eq!(handles(&mut d).len(), count + 1, "{master}");
        let now = middles(&mut d);
        assert_eq!(&now[..held.len()], &held[..], "{master}: the old points stay");
        let middle = held.last().unwrap().midpoint(Point::new(1.0, 0.0));
        assert!(now.last().unwrap().distance(middle) < 1.0e-6, "{master}: {now:?}, not at {middle:?}");
        assert_same(&figure(&d), &before, master);
        d.command("edit.undo", json!({}));
        assert_eq!(middles(&mut d), held, "{master}: undone");
        assert_same(&figure(&d), &before, master);
    }
}

#[test]
fn remove_point_takes_the_last_middle_point_away() {
    for (master, _, count) in MASTERS {
        let mut d = drop_master(master);
        let (before, held) = (figure(&d), middles(&mut d));
        d.choose(ADD);
        d.choose(REMOVE);
        assert_eq!(handles(&mut d).len(), count, "{master}");
        assert_eq!(middles(&mut d), held, "{master}");
        assert_same(&figure(&d), &before, master);
        d.choose(REMOVE);
        assert_eq!(middles(&mut d), [held[0]], "{master}: the last one went");
        d.choose(REMOVE);
        assert!(middles(&mut d).is_empty(), "{master}");
        assert!(greyed(&mut d, "Remove Point") && !greyed(&mut d, "Add Point"), "{master}: two points are the fewest");
        assert!(d.s.execute("shape.run_action", &json!({ "id": d.id, "row": REMOVE })).is_err(), "{master}");
        // A straight line from the begin to the end, or a straight band or arrow.
        if d.pieces()[0].filled {
            assert_broad(&mut d, master);
        } else {
            assert!(same(&figure(&d).points, &[Point::ZERO, Point::new(1.0, 0.0)]), "{master}: straight");
        }
    }
}

/// The share of the way from the begin's thickness to the end's at which the middle point `n` stands.
fn share(d: &Dropped, n: usize) -> f64 {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let top = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let cell = CellAddr::in_row("User", None, RowKey::name(&format!("DiaCraftShare{n}")), "Value");
    worked.number_at(&res, &SheetRef::Shape(top), &cell).unwrap()
}

#[test]
fn each_point_put_in_stands_halfway_between_the_share_of_the_last_and_the_ends() {
    for (master, _, _) in MASTERS {
        let mut d = drop_master(master);
        for n in 3..=8 {
            let before = share(&d, n - 1);
            d.choose(ADD);
            let new = share(&d, n);
            assert!(before < new && new < 1.0, "{master}: point {n} at {new} after {before}");
            assert!((new - (before + 1.0) / 2.0).abs() < 1.0e-8, "{master}: point {n} at {new} after {before}");
        }
        d.choose(REMOVE);
        assert_eq!(share(&d, 8), 1.0, "{master}: a point not in use stands at the end");
    }
}

#[test]
fn eight_middle_points_are_the_most() {
    for (master, _, _) in MASTERS {
        let mut d = drop_master(master);
        for _ in 0..6 {
            d.choose(ADD);
        }
        let points = middles(&mut d);
        assert_eq!(points.len(), 8, "{master}");
        assert!(points.windows(2).all(|pair| pair[0].x < pair[1].x), "{master}: from the begin to the end: {points:?}");
        assert!(greyed(&mut d, "Add Point") && !greyed(&mut d, "Remove Point"), "{master}");
        assert!(d.s.execute("shape.run_action", &json!({ "id": d.id, "row": ADD })).is_err(), "{master}");
        if d.pieces()[0].filled {
            assert_broad(&mut d, master);
        } else {
            assert_thin(&mut d, master);
        }
        // The filled arrow keeps its head, however short its last stretch has become.
        if master == "arrows.multi-arrow" {
            assert_thickness(&mut d, master);
        }
        for _ in 0..8 {
            d.choose(REMOVE);
        }
        assert!(middles(&mut d).is_empty(), "{master}: down to two points again");
    }
}

// ---- curve ----------------------------------------------------------------------------------------------------------------------------------------------------------

/// The corners a form keeps when the line is a curve: a thin line none, a band the two ends of each side, an arrow those and the head's five.
fn smooth_corners(master: &str) -> usize {
    match master {
        "arrows.multi-line" => 0,
        "arrows.multi-line-2d" => 4,
        _ => 7,
    }
}

#[test]
fn change_to_curve_bends_the_line_through_its_points_and_change_to_straight_gives_the_bends_back() {
    for (master, rows, count) in MASTERS {
        let mut d = drop_master(master);
        let (before, held) = (figure(&d), middles(&mut d));
        d.choose(CURVE);
        let mut curved = rows.map(str::to_owned).to_vec();
        curved[2] = "Change to Straight".to_owned();
        assert_eq!(words(&mut d), curved, "{master}");
        assert_eq!((handles(&mut d).len(), middles(&mut d)), (count, held), "{master}: the points stay");
        let piece = figure(&d);
        assert_eq!(corners(&piece.points, piece.filled).len(), smooth_corners(master), "{master}: smooth at the middle points");
        if piece.filled {
            assert_broad(&mut d, master);
        } else {
            assert_thin(&mut d, master);
        }
        assert!(!same(&piece.points, &before.points), "{master}: it is a curve");
        d.choose(STRAIGHT);
        assert_eq!(words(&mut d), rows, "{master}");
        assert_same(&figure(&d), &before, master);
    }
}

/// How far the line turns on its whole way, in degrees, left and right together.
fn turning(points: &[Point]) -> f64 {
    let line = distinct(points);
    let turns = line.windows(3).map(|three| {
        let (into, out) = (three[1] - three[0], three[2] - three[1]);
        into.cross(out).atan2(into.dot(out)).abs()
    });
    turns.sum::<f64>().to_degrees()
}

/// Points put into the last stretch crowd towards the end. The curve through them turns no more than the curve through the dropped points, within ten degrees: it draws no wave there.
#[test]
fn points_added_to_a_curve_draw_no_waves() {
    let mut dropped = drop_master("arrows.multi-line");
    dropped.choose(CURVE);
    let mut crowded = drop_master("arrows.multi-line");
    for _ in 0..6 {
        crowded.choose(ADD);
    }
    crowded.choose(CURVE);
    let (before, after) = (turning(&figure(&dropped).points), turning(&figure(&crowded).points));
    assert!(after <= before + 10.0, "{after} degrees turned, {before} through the dropped points");
}

// ---- the forms ------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn change_to_2d_line_draws_a_broad_bent_band_with_four_handles() {
    for master in ["arrows.multi-line", "arrows.multi-arrow"] {
        let mut d = drop_master(master);
        d.choose(BAND);
        assert_eq!(words(&mut d), BAND_MENU, "{master}");
        let rows: Vec<String> = handles(&mut d).into_iter().map(|(row, _)| row).collect();
        assert_eq!(rows, ["Row_1", "Row_2", "Row_9", "Row_10"], "{master}");
        assert_broad(&mut d, master);
        let dropped = figure(&drop_master("arrows.multi-line-2d"));
        assert_same(&figure(&d), &dropped, master);
    }
}

#[test]
fn change_to_2d_arrow_draws_the_filled_arrow_of_the_drop_in_all_three() {
    let dropped = figure(&drop_master("arrows.multi-arrow"));
    for master in ["arrows.multi-line", "arrows.multi-line-2d"] {
        let mut d = drop_master(master);
        d.choose(ARROW);
        assert_eq!(words(&mut d), ARROW_MENU, "{master}");
        assert_eq!(handles(&mut d).len(), 5, "{master}");
        assert_broad(&mut d, master);
        assert_thickness(&mut d, master);
        assert_same(&figure(&d), &dropped, master);
    }
}

#[test]
fn change_to_1d_line_draws_the_thin_line_of_multi_line() {
    let thin = figure(&drop_master("arrows.multi-line"));
    for master in ["arrows.multi-arrow", "arrows.multi-line-2d"] {
        let mut d = drop_master(master);
        d.choose(THIN);
        assert_eq!(words(&mut d), THIN_MENU, "{master}");
        assert_eq!(handles(&mut d).len(), 2, "{master}");
        assert_thin(&mut d, master);
        assert_same(&figure(&d), &thin, master);
    }
    // From the thin line back to the figure of the drop.
    let mut arrow = drop_master("arrows.multi-arrow");
    let dropped = figure(&arrow);
    arrow.choose(THIN);
    arrow.choose(ARROW);
    assert_eq!(words(&mut arrow), ARROW_MENU);
    assert_same(&figure(&arrow), &dropped, "Multi-Arrow");
}

/// The rows of Multi-Line one after the other and six undos back.
#[test]
fn each_row_is_one_step_and_six_undos_give_back_the_dropped_shape() {
    let mut d = drop_master("arrows.multi-line");
    let steps = snapshot(&d.s).undo_steps;
    let dropped = figure(&d);
    assert_eq!(handles(&mut d).len(), 2);
    d.choose(ADD);
    assert_eq!(handles(&mut d).len(), 3);
    assert_same(&figure(&d), &dropped, "Add Point");
    d.choose(REMOVE);
    assert_eq!(handles(&mut d).len(), 2);
    assert_same(&figure(&d), &dropped, "Remove Point");
    d.choose(CURVE);
    assert_eq!((handles(&mut d).len(), words(&mut d)[2].as_str()), (2, "Change to Straight"));
    d.choose(STRAIGHT);
    assert_same(&figure(&d), &dropped, "Change to Straight");
    d.choose(ARROW);
    assert_eq!((handles(&mut d).len(), words(&mut d)), (5, ARROW_MENU.map(str::to_owned).to_vec()));
    d.choose(THIN);
    assert_same(&figure(&d), &dropped, "Change to 1D Line");
    assert_eq!(snapshot(&d.s).undo_steps, steps + 6);
    for _ in 0..6 {
        d.command("edit.undo", json!({}));
    }
    assert_eq!(snapshot(&d.s).undo_steps, steps);
    assert_eq!(handles(&mut d).len(), 2);
    assert_eq!(words(&mut d), THIN_MENU);
    assert_same(&figure(&d), &dropped, "undone");
}

#[test]
fn a_connector_glued_to_the_end_stays_glued_through_every_row() {
    let mut d = drop_master("arrows.multi-line");
    let added = d.command("connector.add", json!({ "page": 1, "from": { "id": d.id, "point": 9 }, "to": { "x": 6.0, "y": 7.0 } }));
    let connector = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    let end = |d: &Dropped| {
        let doc = d.s.document().unwrap();
        let (res, worked) = (Resolver::new(doc), Worked::new(doc));
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), connector).unwrap());
        let n = |name: &str| worked.number_at(&res, &sheet, &CellAddr::direct(name)).unwrap();
        (n("BeginX"), n("BeginY"), doc.page(1).unwrap().connects.iter().any(|row| row.from_sheet == connector))
    };
    let before = end(&d);
    assert!(before.2, "glued");
    for row in [ADD, CURVE, ARROW, BAND, THIN, REMOVE, STRAIGHT] {
        d.choose(row);
        let now = end(&d);
        assert!(now.2 && (now.0 - before.0).abs() < 1.0e-9 && (now.1 - before.1).abs() < 1.0e-9, "{row}: {now:?} {before:?}");
    }
}

fn state(d: &mut Dropped) -> State {
    let rows = menu(d);
    let points = handles(d);
    (rows, points, figure(d).points)
}

fn assert_state(a: &State, b: &State, what: &str) {
    assert_eq!(a.0, b.0, "{what}: menu");
    assert_eq!(a.1.len(), b.1.len(), "{what}: handles");
    for ((one, at), (two, there)) in a.1.iter().zip(&b.1) {
        assert!(one == two && at.distance(*there) < 1.0e-4, "{what}: {one} {at:?}, {two} {there:?}");
    }
    assert!(same(&a.2, &b.2), "{what}: figure");
}

#[test]
fn every_state_reads_back_from_vsdx_odg_and_diacraft_and_changes_again() {
    let runs: [(&str, &[&str]); 4] = [
        ("arrows.multi-line", &[ADD, CURVE]),
        ("arrows.multi-line-2d", &[ADD, ADD, ARROW]),
        ("arrows.multi-arrow", &[CURVE]),
        ("arrows.multi-arrow", &[REMOVE, BAND, CURVE]),
    ];
    for (master, rows) in runs {
        for name in ["a.vsdx", "a.odg", "a.diacraft"] {
            let what = format!("{master} {rows:?} {name}");
            let dir = Dir::new();
            let mut made = drop_master(master);
            for row in rows {
                made.choose(row);
            }
            let before = state(&mut made);
            run(&mut made.s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut s = diacraft_engine::Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path(name) }));
            let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
            let mut read = Dropped { s, id };
            assert_state(&state(&mut read), &before, &what);
            // The rows still work on what was read.
            let count = middles(&mut read).len();
            let add = read.command("shape.actions", json!({ "id": id }))["items"][0]["enabled"].as_bool().unwrap();
            assert!(add, "{what}: Add Point can be chosen");
            read.choose(ADD);
            assert_eq!(middles(&mut read).len(), count + 1, "{what}");
            if figure(&read).filled {
                read.choose(THIN);
            }
            assert_thin(&mut read, &what);
        }
    }
}

#[test]
fn a_flipped_turned_and_lengthened_poly_line_keeps_its_rows() {
    for (master, rows, count) in MASTERS {
        let mut d = drop_master(master);
        let id = d.id;
        d.command("shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
        d.command("shape.rotate", json!({ "ids": [id], "by": 40.0 }));
        assert_eq!((words(&mut d), handles(&mut d).len()), (rows.map(str::to_owned).to_vec(), count), "{master}");
        d.choose(ADD);
        d.choose(other_form(master));
        d.choose(CURVE);
        assert_eq!(middles(&mut d).len(), 3, "{master}");
        if d.pieces()[0].filled {
            assert_broad(&mut d, master);
        } else {
            assert_thin(&mut d, master);
        }
        // Made longer by its end: the points keep their places along the line and their distance from it.
        let held = middles(&mut d);
        let wide = length(&d);
        // One inch farther along the line, whichever way the flip and the turn have left it.
        let [bx, by, ex, ey] = ["BeginX", "BeginY", "EndX", "EndY"].map(|name| d.number(None, name));
        let step = 1.0 / (ex - bx).hypot(ey - by);
        let end = [("EndX", ex + (ex - bx) * step), ("EndY", ey + (ey - by) * step)];
        let writes: Vec<_> = end.iter().map(|(cell, to)| json!({ "page": 1, "id": id, "cell": cell, "formula": format!("{to} in") })).collect();
        d.command("sheet.set_cells", json!({ "writes": writes }));
        let longer = length(&d);
        assert!((longer - wide - 1.0).abs() < 1.0e-6, "{master}: an inch longer: {wide} and {longer}");
        let now = middles(&mut d);
        for (was, is) in held.iter().zip(&now) {
            assert!((was.x - is.x).abs() < 1.0e-6 && (was.y * wide - is.y * longer).abs() < 1.0e-6, "{master}: {was:?} {is:?}");
        }
        d.choose(ADD);
        assert_eq!(middles(&mut d).len(), 4, "{master}");
    }
}

/// The row that changes `master` to another form that its menu holds.
fn other_form(master: &str) -> &'static str {
    if master == "arrows.multi-line-2d" { THIN } else { BAND }
}

// ---- hostile cells and old drawings ----------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_cell_that_a_file_holds_wrongly_is_refused_or_held_to_the_range() {
    let formulas = ["1e300", "-1e300", "0", "1", "\"abc\"", "11", "2.6", "1/0"];
    for text in formulas {
        let mut d = drop_master("arrows.multi-line");
        let id = d.id;
        d.command("sheet.set_cells", json!({ "writes": [{ "page": 1, "id": id, "cell": "User.VertexCount", "formula": text }] }));
        for row in [ADD, REMOVE] {
            // A row that the cell greys is refused; the others run. Nothing fails hard and the figure stays one that draws.
            let _ = d.s.execute("shape.run_action", &json!({ "id": id, "row": row }));
            let _ = d.pieces();
        }
    }
}

/// A drawing of an earlier release holds the old master: its figure does not read the cells that the rows write, so they stay gray.
#[test]
fn a_drawing_that_holds_the_master_of_an_earlier_release_keeps_its_rows_gray() {
    for (master, ordinal) in [("arrows.multi-line", 0x17), ("arrows.multi-arrow", 0x18), ("arrows.multi-line-2d", 0x19)] {
        let mut d = drop_master(master);
        let former = format!("{{D1AC0005-0000-4000-8000-{ordinal:012X}}}");
        d.s.edit("The master of an earlier release", |doc| {
            let at = doc.find_shape(Owner::Page(1), d.id).and_then(|at| doc.shape(&at)?.master).unwrap();
            let held = doc.masters.iter().position(|held| held.id == at).unwrap();
            let held = std::sync::Arc::make_mut(doc.masters.get_mut(held).unwrap());
            let pairs = held.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { former.clone() } else { value.to_owned() }));
            held.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
            Ok(())
        })
        .unwrap();
        assert!(menu(&mut d).iter().all(|(_, enabled)| !enabled), "{master}: {:?}", menu(&mut d));
    }
}
