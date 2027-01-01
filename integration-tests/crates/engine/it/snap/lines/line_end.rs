//! The end of a line at another line or a connector: with Shape geometry ticked under Snap to it goes onto the path, and
//! is glued to nothing. `snap.at` with a place and no `connect` is asked, as the window asks for the Line tool; the places are paper inches at 96 screen points to one.

use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use diacraft_engine::snap::reads::seams::reset_counts;
use diacraft_engine::snap::{Extras, OPTIONS, P, Query, SnapPage, SnapSettings, Subject, Use, counts, snap_ext};
use serde_json::{Map, Value as Json, json};

use crate::draw::protect::protect::set;
use crate::draw::shapes::edit::{drop_shape, id_of, num, route};
use crate::{blank_session, run};

/// A screen point in paper inches.
const PIXEL: f64 = 1.0 / 96.0;

/// Snap and Glue on, and of the boxes under them those in `on` alone.
fn only(s: &mut Session, on: &[&str]) {
    let options: Map<String, Json> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || on.contains(&o.name)))).collect();
    run(s, "snap.set", Json::Object(options));
}

fn draw(s: &mut Session, tool: &str, points: &[P]) -> u32 {
    let points: Vec<Json> = points.iter().map(|p| json!([p.0, p.1])).collect();
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

fn connect(s: &mut Session, from: Json, to: Json) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to})))
}

/// A session with Shape geometry alone ticked, and in it a line from (1, 1) to (5, 1).
fn level() -> (Session, u32) {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    let line = draw(&mut s, "line", &[(1.0, 1.0), (5.0, 1.0)]);
    (s, line)
}

fn ask(s: &mut Session, (x, y): P, more: &Json) -> Json {
    let mut params = json!({"page": 1, "x": x, "y": y});
    params.as_object_mut().unwrap().extend(more.as_object().cloned().unwrap_or_default());
    run(s, "snap.at", params)
}

/// The shape whose path or outline a place let go at `p` goes onto, and where it lands; the place itself where nothing pulls it.
#[track_caller]
fn lands(s: &mut Session, p: P, more: &Json) -> (Option<u32>, P) {
    let answer = ask(s, p, more);
    let at = (answer["x"].as_f64().unwrap(), answer["y"].as_f64().unwrap());
    let Some(hit) = answer["hits"].as_array().unwrap().first() else { return (None, at) };
    assert_eq!((&hit["target"], &answer["glue"]), (&json!("outline"), &Json::Null), "{answer}");
    let mark = answer["marks"].as_array().unwrap().iter().find(|mark| mark["mark"] == "place").unwrap_or_else(|| panic!("{answer}"));
    assert_eq!((&mark["target"], &mark["shape"], &mark["hit"]), (&json!("outline"), &hit["shape"], &json!(true)), "{answer}");
    (hit["shape"].as_u64().map(|id| u32::try_from(id).unwrap()), at)
}

fn is_at(a: P, b: P) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) < 2.0e-6
}

#[track_caller]
fn assert_lands(s: &mut Session, p: P, id: u32, at: P) {
    let (on, found) = lands(s, p, &json!({}));
    assert!(on == Some(id) && is_at(found, at), "{p:?} goes to {found:?} on {on:?} for {at:?} on {id}");
}

/// [`assert_lands`] on a curve, which is drawn within a thousandth of an inch of its circle.
#[track_caller]
fn assert_lands_on_curve(s: &mut Session, p: P, id: u32, at: P) {
    let (on, found) = lands(s, p, &json!({}));
    assert!(on == Some(id) && (found.0 - at.0).hypot(found.1 - at.1) < 1.0e-3, "{p:?} goes to {found:?} on {on:?} for {at:?} on {id}");
}

#[track_caller]
fn assert_stays(s: &mut Session, p: P, more: &Json) {
    let (on, found) = lands(s, p, more);
    assert!(on.is_none() && is_at(found, p), "{more}: {p:?} goes to {found:?} on {on:?}");
}

/// The kind of target that a place at `p` goes to, and how high it lands.
fn target(s: &mut Session, p: P) -> (String, f64) {
    let answer = ask(s, p, &json!({}));
    (answer["hits"][0]["target"].as_str().unwrap_or_default().to_owned(), answer["y"].as_f64().unwrap())
}

#[test]
fn snap_line_v1_a_place_near_a_line_goes_onto_it_and_one_nineteen_pixels_off_stays() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    let line = draw(&mut s, "line", &[(2.0, 2.0), (6.0, 2.0)]);
    assert_lands(&mut s, (4.5, 2.04), line, (4.5, 2.0));
    assert_stays(&mut s, (4.5, 2.2), &json!({}));
}

#[test]
fn a_place_four_pixels_beside_a_line_goes_onto_it_and_one_nine_pixels_away_does_not() {
    let (mut s, line) = level();
    let before = s.document().unwrap().clone();
    assert_lands(&mut s, (3.0, 1.0 + 4.0 * PIXEL), line, (3.0, 1.0));
    assert_lands(&mut s, (3.0, 1.0 - 7.5 * PIXEL), line, (3.0, 1.0));
    assert_stays(&mut s, (3.0, 1.0 + 9.0 * PIXEL), &json!({}));
    // Past an end the nearest place is that end.
    assert_lands(&mut s, (5.0 + 3.0 * PIXEL, 1.0 + 4.0 * PIXEL), line, (5.0, 1.0));
    // The strength of Geometry and the zoom say how far.
    assert_stays(&mut s, (3.0, 1.0 + 4.0 * PIXEL), &json!({"zoom": 288.0}));
    run(&mut s, "snap.set", json!({"strength_geometry": 20}));
    assert_lands(&mut s, (3.0, 1.0 + 19.0 * PIXEL), line, (3.0, 1.0));
    assert_eq!(*s.document().unwrap(), before, "a question changes nothing");
}

#[test]
fn with_shape_geometry_or_snap_off_and_for_a_connectors_end_or_a_box_a_line_pulls_nothing() {
    let (mut s, _) = level();
    let near = (3.0, 1.0 + 4.0 * PIXEL);
    assert_stays(&mut s, near, &json!({"connect": true}));
    // A move that keeps to an axis is no end of a line.
    assert_stays(&mut s, near, &json!({"lock": "x"}));
    let boxed = run(&mut s, "snap.at", json!({"page": 1, "left": 3.0, "bottom": near.1, "right": 4.0, "top": near.1 + 1.0}));
    assert_eq!((&boxed["dx"], &boxed["dy"], &boxed["hits"]), (&json!(0.0), &json!(0.0), &json!([])), "a shape that is dragged");
    only(&mut s, &["snap_handles", "snap_connection_points", "intersections", "glue_geometry", "glue_vertices"]);
    assert_stays(&mut s, near, &json!({}));
    assert_stays(&mut s, (5.0, 1.0 + 4.0 * PIXEL), &json!({}));
    only(&mut s, &["snap_geometry"]);
    run(&mut s, "snap.set", json!({"snap": false}));
    assert_stays(&mut s, near, &json!({}));
}

#[test]
fn a_place_goes_onto_the_route_of_a_connector_at_every_leg() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 2.0), drop_shape(&mut s, "rectangle", 6.0, 5.0));
    let wire = connect(&mut s, json!({"id": a}), json!({"id": b}));
    let points = route(s.document().unwrap(), wire);
    assert!(points.len() >= 3, "{points:?}");
    for (from, to) in points.iter().zip(points.iter().skip(1)) {
        let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        // Beside the leg, square to it.
        let off = 4.0 * PIXEL;
        let beside = if (from.1 - to.1).abs() < 1.0e-9 { (middle.0, middle.1 + off) } else { (middle.0 + off, middle.1) };
        assert_lands(&mut s, beside, wire, middle);
    }
}

#[test]
fn an_arc_and_a_curve_count_as_they_are_drawn() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    let arc = draw(&mut s, "arc", &[(1.0, 1.0), (3.0, 3.0)]);
    let wave: Vec<P> = (0..=40).map(|i| f64::from(i) / 40.0).map(|t| (5.0 + 4.0 * t, 2.0 + 0.5 * (std::f64::consts::TAU * t).sin())).collect();
    let curve = draw(&mut s, "freeform", &wave);
    // A quarter of a circle round (3, 1) from (1, 1) to (3, 3): its middle stands two inches from the center.
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let (on, out) = ((3.0 - 2.0 * half, 1.0 + 2.0 * half), 4.0 * PIXEL * half);
    assert_lands_on_curve(&mut s, (on.0 - out, on.1 + out), arc, on);
    // The Freeform tool smooths the wave, whose crest is 0.03 inch lower than that of the stroke.
    let (id, at) = lands(&mut s, (6.0, 2.5), &json!({}));
    assert!(id == Some(curve) && (at.0 - 6.0).abs() < 0.01 && (at.1 - 2.469).abs() < 0.01, "the crest of the wave: {at:?} on {id:?}");
    assert_stays(&mut s, (6.0, 2.0), &json!({}));
}

#[test]
fn a_line_jump_is_no_part_of_the_path() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    let wire = connect(&mut s, json!({"x": 1.0, "y": 4.0}), json!({"x": 7.0, "y": 4.0}));
    connect(&mut s, json!({"x": 4.0, "y": 1.0}), json!({"x": 4.0, "y": 7.0}));
    // The long leg of the level one, 0.1875 in under its ends, jumps in an arc over that of the upright one, as far to the right of its own. Near the middle of the arc the straight leg is
    // what pulls, not the top of the arc.
    let crossing = (4.1875, 3.8125);
    let beside = (crossing.0 + 2.0 * PIXEL, crossing.1 + 1.0 * PIXEL);
    assert_lands(&mut s, beside, wire, (beside.0, crossing.1));
}

/// With Shape vertices ticked under Snap to an end and a bend of the path go before the nearest place of it, within the strength of Points. With that box clear the nearest place is all.
#[test]
fn an_end_and_a_bend_of_a_line_are_vertices_that_go_before_its_path() {
    let (mut s, line) = level();
    let wire = connect(&mut s, json!({"x": 1.0, "y": 3.0}), json!({"x": 5.0, "y": 6.0}));
    let points = route(s.document().unwrap(), wire);
    assert!(points.len() >= 3, "{points:?}");
    let bend = points[1];
    let by = 5.0 * PIXEL;
    for (id, corner) in [(line, (5.0, 1.0)), (line, (1.0, 1.0)), (wire, bend)] {
        for near in [(corner.0 - by, corner.1 + by), (corner.0 + by, corner.1 - by)] {
            only(&mut s, &["snap_geometry", "snap_vertices"]);
            let (kind, _) = target(&mut s, near);
            let answer = ask(&mut s, near, &json!({}));
            let at = (answer["x"].as_f64().unwrap(), answer["y"].as_f64().unwrap());
            assert!(kind == "vertex" && is_at(at, corner) && answer["hits"][0]["shape"] == json!(id), "{near:?}: {answer}");
            assert_eq!((&answer["marks"][0]["target"], &answer["glue"]), (&json!("vertex"), &Json::Null), "{answer}");
            // Shape vertices alone pulls there too, and Shape geometry alone to the path.
            only(&mut s, &["snap_vertices"]);
            assert_eq!(target(&mut s, near).0, "vertex", "{near:?}");
            only(&mut s, &["snap_geometry"]);
            let (on, at) = lands(&mut s, near, &json!({}));
            assert!(on == Some(id) && !is_at(at, near), "{near:?} goes to {at:?}");
        }
    }
    // Beside the very end the nearest place of the path is short of it.
    assert_lands(&mut s, (5.0 - by, 1.0 + by), line, (5.0 - by, 1.0));
    only(&mut s, &["snap_geometry", "snap_vertices"]);
    assert_lands(&mut s, (3.0, 1.0 + by), line, (3.0, 1.0));
    let far = 11.0 * PIXEL;
    assert_stays(&mut s, (5.0 + far, 1.0), &json!({}));
}

#[test]
fn an_arc_has_no_vertex_between_its_ends_and_a_connection_point_goes_before_the_vertex_of_a_line() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry", "snap_vertices", "snap_connection_points"]);
    let arc = draw(&mut s, "arc", &[(1.0, 1.0), (3.0, 3.0)]);
    for degrees in [100.0_f64, 112.5, 120.0, 135.0, 150.0, 157.5, 170.0] {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let near = |r: f64| (3.0 + r * cos, 1.0 + r * sin);
        assert_lands_on_curve(&mut s, near(2.0 + 3.0 * PIXEL), arc, near(2.0));
    }
    let shape = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let point = connection_points(s.document().unwrap(), 1, shape).first().map(|point| (point.x, point.y)).unwrap();
    draw(&mut s, "line", &[(point.0 + 2.0 * PIXEL, point.1), (point.0 + 2.0 * PIXEL, point.1 + 2.0)]);
    let (kind, y) = target(&mut s, (point.0 + 3.0 * PIXEL, point.1));
    assert!(kind == "connection_point" && (y - point.1).abs() < 2.0e-6, "{kind} at {y}");
}

/// A line is no target of its own end, nor is a connector that hangs on it, directly or through another.
#[test]
fn neither_the_line_whose_end_it_is_nor_one_that_hangs_on_it_pulls() {
    let (mut s, line) = level();
    let hangs = connect(&mut s, json!({"x": 3.0, "y": 4.0}), json!({"id": line, "x": 3.0, "y": 1.0}));
    let next = connect(&mut s, json!({"x": 6.0, "y": 3.0}), json!({"id": hangs, "x": 3.0, "y": 3.0}));
    let of_line = json!({"ids": [line]});
    assert_stays(&mut s, (2.0, 1.0 + 4.0 * PIXEL), &of_line);
    let beside = |s: &Session, id: u32| {
        let points = route(s.document().unwrap(), id);
        let (from, to) = (points[0], points[1]);
        let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        if (from.1 - to.1).abs() < 1.0e-9 { (middle.0, middle.1 + 4.0 * PIXEL) } else { (middle.0 + 4.0 * PIXEL, middle.1) }
    };
    for id in [hangs, next] {
        let near = beside(&s, id);
        assert_eq!(lands(&mut s, near, &json!({})).0, Some(id));
        assert_stays(&mut s, near, &of_line);
    }
    // The end of the one that hangs last goes onto the two that it hangs on.
    assert_eq!(lands(&mut s, (2.0, 1.0 + 4.0 * PIXEL), &json!({"ids": [next]})).0, Some(line));
}

/// The end of a line that is on the page goes there when it is dragged, as `connector.reconnect` with `snap` has it; the end of a connector does not, nor either one onto the outline of a shape.
#[test]
fn the_dragged_end_of_a_line_goes_onto_a_line_and_is_glued_to_nothing_and_that_of_a_connector_stays() {
    let (mut s, line) = level();
    let shape = drop_shape(&mut s, "rectangle", 7.0, 5.0);
    let top = shape_corners(s.document().unwrap(), 1, shape).unwrap()[2].1;
    let dragged = draw(&mut s, "line", &[(2.0, 4.0), (3.0, 4.0)]);
    let wire = connect(&mut s, json!({"x": 5.0, "y": 4.0}), json!({"x": 6.0, "y": 3.0}));
    let mut let_go = |id: u32, (x, y): P| {
        let snap = json!({"page": 1, "id": id, "end": "end", "target": {"x": x, "y": y}, "snap": {"zoom": 96.0}});
        assert_eq!(run(&mut s, "connector.reconnect", snap)["end"], Json::Null);
        let doc = s.document().unwrap();
        ((num(doc, id, "EndX"), num(doc, id, "EndY")), doc.page(1).unwrap().connects.len())
    };
    let near = (3.0, 1.0 + 4.0 * PIXEL);
    for (id, to, at) in [
        (dragged, near, (3.0, 1.0)),
        (wire, near, near),
        (dragged, (7.0, top + 4.0 * PIXEL), (7.0, top + 4.0 * PIXEL)),
        // Away from the last leg of the connector, which runs level to its end.
        (dragged, (2.0, 1.0 + 9.0 * PIXEL), (2.0, 1.0 + 9.0 * PIXEL)),
    ] {
        let (end, glued) = let_go(id, to);
        assert!(is_at(end, at) && glued == 0, "{id} let go at {to:?} is at {end:?} with {glued} rows");
    }
    let points = connection_points(s.document().unwrap(), 1, line).len();
    assert_eq!(points, 0, "no point is made on the line");
    // It stays there when the other line moves. The connector, whose end lies at that place too, is out of the way.
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [wire]}));
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": dragged, "end": "end", "target": {"x": near.0, "y": near.1}, "snap": true}));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [line], "dx": 0.0, "dy": -0.5}));
    let doc = s.document().unwrap();
    let end = (num(doc, dragged, "EndX"), num(doc, dragged, "EndY"));
    assert!(is_at(end, (3.0, 1.0)), "{end:?}");
}

#[test]
fn of_a_line_and_an_outline_the_nearer_wins_and_a_point_a_vertex_and_a_guide_point_go_before_both() {
    let (mut s, line) = level();
    let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 1.1], [4.0, 2.0]]})));
    assert_lands(&mut s, (3.0, 1.04), line, (3.0, 1.0));
    assert_lands(&mut s, (3.0, 1.06), shape, (3.0, 1.1));
    only(&mut s, &["snap_geometry", "snap_vertices"]);
    let (kind, y) = target(&mut s, (2.0, 1.02));
    assert!(kind == "vertex" && (y - 1.1).abs() < 1.0e-6, "{kind} at {y}");
    only(&mut s, &["snap_geometry", "guides"]);
    run(&mut s, "guide.add", json!({"page": 1, "x": 3.0, "y": 0.95}));
    let (kind, y) = target(&mut s, (3.02, 1.01));
    assert!(kind == "guide" && (y - 0.95).abs() < 1.0e-6, "{kind} at {y}");
}

#[test]
fn a_line_goes_before_a_guide_and_the_grid() {
    let (mut s, line) = level();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 1.05}));
    only(&mut s, &["snap_geometry", "guides", "grid", "ruler"]);
    assert_lands(&mut s, (3.03, 1.04), line, (3.03, 1.0));
}

#[test]
fn a_line_that_does_not_show_or_that_its_layer_lets_nothing_snap_to_pulls_nothing() {
    let near = (3.0, 1.0 + 4.0 * PIXEL);
    let (mut s, line) = level();
    set(&mut s, line, "LinePattern", "0");
    assert_stays(&mut s, near, &json!({}));
    let (mut s, line) = level();
    set(&mut s, line, "Geometry1.NoSnap", "1");
    assert_stays(&mut s, near, &json!({}));
    for off in ["snap", "visible"] {
        let (mut s, line) = level();
        run(&mut s, "layer.add", json!({"name": "Bare", off: false}));
        run(&mut s, "layer.assign", json!({"ids": [line], "layers": ["Bare"]}));
        assert_stays(&mut s, near, &json!({}));
    }
}

/// The lines in a group count as its other members do: unless Snap to member shapes is clear.
#[test]
fn a_line_in_a_group_pulls_as_the_other_members_do() {
    let (mut s, line) = level();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [line, shape]})));
    run(&mut s, "shape.move", json!({"page": 1, "ids": [group], "dx": 1.0, "dy": 0.5}));
    let near = (4.0, 1.5 + 4.0 * PIXEL);
    assert_lands(&mut s, near, line, (4.0, 1.5));
    assert_stays(&mut s, near, &json!({"ids": [group]}));
    run(&mut s, "shape.set_behavior", json!({"ids": [group], "snap_to_members": false}));
    assert_stays(&mut s, near, &json!({}));
}

#[test]
fn on_a_page_drawn_to_a_scale_the_places_are_those_on_paper() {
    let mut s = blank_session();
    only(&mut s, &["snap_geometry"]);
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1, "paper_unit": "in", "drawing": 4, "drawing_unit": "ft"}));
    let line = draw(&mut s, "line", &[(1.0, 1.0), (5.0, 1.0)]);
    let wire = connect(&mut s, json!({"x": 1.0, "y": 3.0}), json!({"x": 5.0, "y": 3.0}));
    assert_lands(&mut s, (3.0, 1.0 + 4.0 * PIXEL), line, (3.0, 1.0));
    // The long leg of the connector runs 0.1875 in on paper under its ends.
    assert_lands(&mut s, (3.0, 2.8125 + 4.0 * PIXEL), wire, (3.0, 2.8125));
}

/// The paths are read once for a page and for the end of a line alone, and a question on a page of many lines looks at those near the place.
#[test]
fn the_paths_are_read_once_and_a_question_looks_at_the_lines_near_the_place() {
    let mut s = blank_session();
    let steps: Vec<Json> = (0..400)
        .map(|i| {
            let (x, y) = (0.25 * f64::from(i % 40) + 0.5, f64::from(i / 40) * 0.75 + 0.5);
            json!({"command": "shape.draw", "params": {"page": 1, "tool": "line", "points": [[x, y], [x + 0.1, y + 0.5]]}})
        })
        .collect();
    for steps in steps.chunks(200) {
        run(&mut s, "command.batch", json!({"commands": steps}));
    }
    let doc = s.document().unwrap();
    let (page, settings) = (SnapPage::read(doc, 1).unwrap(), SnapSettings::default());
    let held = page.held_bytes();
    let at = |x: f64, line_end: bool| {
        let query = Query { subject: Subject::Point((x, 4.1)), using: Use::Place, moving: &[], zoom: 96.0, own_points: &[] };
        snap_ext(doc, &page, &settings, &query, Extras { line_end, ..Extras::default() })
    };
    reset_counts();
    for i in 0..20 {
        at(1.0 + 0.1 * f64::from(i), false);
    }
    assert_eq!(counts().line_reads, 0, "no other place reads them");
    let without = page.held_bytes();
    for i in 0..20 {
        let looked = at(1.0 + 0.1 * f64::from(i), true).examined - at(1.0 + 0.1 * f64::from(i), false).examined;
        assert!(looked <= 80, "{looked} of 400 lines are looked at");
    }
    assert_eq!(counts().line_reads, 1);
    assert!(without >= held && page.held_bytes() >= without + 400 * 2 * 16, "what is read is charged");
}
