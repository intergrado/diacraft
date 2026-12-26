//! A dragged shape goes to a guide in reach before anything else, and passes the connection points, vertices and crossings of other shapes (vector V26).
//!
//! The drawing is the vector's, at 120 pixels to an inch: a square U, 1 by 1 inch at (5, 5), an upright guide at x 4.375, which is 15 pixels left of U's left side, and a square T, 1 by 1
//! inch, that is let go about 2 pixels short of U. What pulls is named by each test. Lengths are paper inches, y up.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::snap::{
    Axis, MAX_LIBRARY_QUERIES, Query, Rect, SnapMark, SnapPage, SnapSettings, Snapped, Strength, Subject, Target, Use, box_of, snap,
};
use serde_json::{Value, json};

use crate::{blank_session, check_session, run};

/// One pixel of the vector's screen, in inches.
const PX: f64 = 1.0 / 120.0;

/// Where the guide stands.
const GUIDE: f64 = 4.375;

/// The kinds of target of the Snap & Glue dialog, each turned off by [`only`] but for the ones it is given.
const KINDS: [&str; 10] = [
    "ruler",
    "grid",
    "guides",
    "snap_handles",
    "snap_vertices",
    "snap_connection_points",
    "snap_geometry",
    "alignment_box",
    "intersections",
    "dynamic_grid",
];

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// A stock rectangle 1 inch square with its middle at (`x`, `y`): it draws its sides, and has a connection point in the middle of each and one in its own middle.
fn square(s: &mut Session, x: f64, y: f64) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})));
    run(s, "shape.size", json!({"ids": [id], "width": 1.0, "height": 1.0}));
    id
}

/// Only the kinds `on` pull, with the points at `points` pixels and the guides at `guides`.
fn only(s: &mut Session, on: &[&str], points: u16, guides: u16) {
    let mut settings = json!({"strength_points": points, "strength_guides": guides});
    for kind in KINDS {
        settings[kind] = json!(on.contains(&kind));
    }
    run(s, "snap.set", settings);
}

/// The vector's drawing with U or, for the crossings, two squares whose outlines cross where U's top left corner would be: the left side of one and the top of the other (a line is no
/// target of the snap, so two lines give no crossing). → T, far from everything.
fn drawing(crossing: bool) -> (Session, u32) {
    let mut s = blank_session();
    if crossing {
        square(&mut s, 5.0, 5.5);
        square(&mut s, 4.5, 5.0);
    } else {
        square(&mut s, 5.0, 5.0);
    }
    let t = square(&mut s, 9.0, 2.0);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": GUIDE}));
    (s, t)
}

/// Where T comes to when its right side and its bottom are let go at (`right`, `bottom`): its right side and its bottom, as `snap.at` says for its box and as `shape.move` puts it (undone).
fn let_go(s: &mut Session, t: u32, (right, bottom): (f64, f64)) -> ((f64, f64), Value) {
    let asked =
        run(s, "snap.at", json!({"page": 1, "ids": [t], "left": right - 1.0, "bottom": bottom, "right": right, "top": bottom + 1.0, "zoom": 120}));
    let said = (right + asked["dx"].as_f64().unwrap(), bottom + asked["dy"].as_f64().unwrap());
    let before = box_of(s.document().unwrap(), 1, &[t]).unwrap();
    let moved = run(s, "shape.move", json!({"ids": [t], "dx": right - before.x1, "dy": bottom - before.y0, "snap": {"zoom": 120}}));
    let after = box_of(s.document().unwrap(), 1, &[t]).unwrap();
    assert!((after.x1 - said.0).abs() < 1e-5 && (after.y0 - said.1).abs() < 1e-5, "the move and `snap.at` agree: {after:?} and {said:?}");
    assert_eq!(check_session(s), Ok(()));
    run(s, "edit.undo", json!({}));
    ((after.x1, after.y0), moved["snap"].clone())
}

fn near(got: (f64, f64), want: (f64, f64)) -> bool {
    (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9
}

/// The targets of a command's hits, in order.
fn targets(told: &Value) -> Vec<&str> {
    told["hits"].as_array().unwrap().iter().map(|h| h["target"].as_str().unwrap()).collect()
}

// ---- the vector ------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_goes_to_a_guide_past_a_connection_point_a_vertex_and_a_crossing_and_none_of_them_pulls_it_without_the_guide() {
    let side = 4.5 - 2.0 * PX;
    for (kind, bottom) in [("snap_connection_points", 4.5), ("snap_vertices", 5.5 + 2.0 * PX), ("intersections", 5.5 + 2.0 * PX)] {
        let (mut s, t) = drawing(kind == "intersections");
        only(&mut s, &[kind, "guides"], 30, 30);
        let (at, told) = let_go(&mut s, t, (side, bottom));
        assert!(near(at, (GUIDE, bottom)), "{kind}, Guides 30: the right side on the guide and the height where it was let go: {at:?} {told}");
        assert_eq!((targets(&told), &told["holds"][0]["cell"]), (vec!["guide"], &json!("AlignRight")), "{kind}: {told}");
        only(&mut s, &[kind, "guides"], 30, 3);
        let (at, told) = let_go(&mut s, t, (side, bottom));
        assert!(near(at, (side, bottom)) && targets(&told).is_empty(), "{kind}, Guides 3: where it was let go: {at:?} {told}");
    }
}

#[test]
fn a_guide_wins_across_and_a_handle_in_reach_gives_the_height() {
    let (mut s, t) = drawing(false);
    let short = (4.5 - 2.0 * PX, 5.5 + 2.0 * PX);
    for points in [3, 30] {
        only(&mut s, &["snap_handles", "guides"], points, 30);
        let (at, told) = let_go(&mut s, t, short);
        assert!(near(at, (GUIDE, 5.5)), "Points {points}: the right side on the guide and the bottom at U's top: {at:?} {told}");
        assert_eq!(targets(&told), ["guide", "handle"], "{told}");
        let handle = &told["hits"][1];
        assert_eq!(
            (&handle["axis"], &handle["line"], &handle["anchor"]),
            (&json!("y"), &json!(5.5), &json!("low")),
            "a handle beside a guide: {told}"
        );
        assert_eq!(told["holds"].as_array().map(Vec::len), Some(1), "the guide alone holds it: {told}");
        // The line it landed on is drawn from the shape to U's corner.
        let drawn = told["marks"].as_array().unwrap().iter().find(|m| m["targets"] == json!(["handle"])).unwrap_or_else(|| panic!("{told}"));
        assert_eq!((&drawn["from"], &drawn["to"], &drawn["hit"]), (&json!([GUIDE - 1.0, 5.5]), &json!([4.5, 5.5]), &json!(true)), "{told}");
    }
    // The guide, 13 pixels off, is out of the reach of 3: the corner pulls both ways.
    only(&mut s, &["snap_handles", "guides"], 30, 3);
    let (at, told) = let_go(&mut s, t, short);
    assert!(near(at, (4.5, 5.5)) && targets(&told) == ["handle"], "{at:?} {told}");
}

#[test]
fn an_outline_comes_after_a_guide_and_gives_nothing_beside_one() {
    let (mut s, t) = drawing(false);
    let short = (4.5 - 2.0 * PX, 4.7);
    only(&mut s, &["snap_geometry", "guides"], 30, 30);
    let (at, told) = let_go(&mut s, t, short);
    assert!(near(at, (GUIDE, 4.7)) && targets(&told) == ["guide"], "{at:?} {told}");
    only(&mut s, &["snap_geometry", "guides"], 30, 3);
    let (at, told) = let_go(&mut s, t, short);
    assert!(near(at, (4.5, 4.7)) && targets(&told) == ["outline"], "{at:?} {told}");
}

// ---- two guides, a guide point, a lock, a turned shape, a drop and a scaled page -----------------------------------------------------------------------------

#[test]
fn an_upright_and_a_level_guide_both_win_over_the_corner_between_them_however_far_they_are_together() {
    // The upright guide is 13 pixels off and the level one 10, which is 16.4 together: past the 14 that each is within.
    let (mut s, t) = drawing(false);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 5.6}));
    let short = (4.5 - 2.0 * PX, 5.5 + 2.0 * PX);
    for guides in [30, 14] {
        only(&mut s, &["snap_handles", "guides"], 30, guides);
        let (at, told) = let_go(&mut s, t, short);
        assert!(near(at, (GUIDE, 5.6)) && targets(&told) == ["guide", "guide"], "Guides {guides}: {at:?} {told}");
        // The box alone, with no connection points of its own.
        let (left, top) = (short.0 - 1.0, short.1 + 1.0);
        let bare = run(&mut s, "snap.at", json!({"page": 1, "left": left, "bottom": short.1, "right": short.0, "top": top, "zoom": 120}));
        assert_eq!(targets(&bare), ["guide", "guide"], "Guides {guides}: {bare}");
    }
}

#[test]
fn a_guide_point_takes_both_axes_before_a_corner_and_before_a_line_guide() {
    let (mut s, t) = drawing(false);
    run(&mut s, "guide.add", json!({"page": 1, "x": 4.4, "y": 5.6}));
    only(&mut s, &["snap_handles", "guides"], 30, 30);
    let (at, told) = let_go(&mut s, t, (4.48, 5.52));
    assert!(near(at, (4.4, 5.6)) && targets(&told) == ["guide"], "{at:?} {told}");
    assert_eq!(told["holds"].as_array().map(Vec::len), Some(2), "held to the point on both axes: {told}");
    // Out of its reach, the corner again.
    only(&mut s, &["snap_handles", "guides"], 30, 3);
    let (at, told) = let_go(&mut s, t, (4.48, 5.52));
    assert!(near(at, (4.5, 5.5)) && targets(&told) == ["handle"], "{at:?} {told}");
}

#[test]
fn a_move_held_to_one_axis_goes_to_the_guide_before_the_corner_on_its_way() {
    let (mut s, t) = drawing(false);
    run(&mut s, "shape.move", json!({"ids": [t], "dx": 0.0, "dy": 4.0}));
    let before = box_of(s.document().unwrap(), 1, &[t]).unwrap();
    assert!((before.y0 - 5.5).abs() < 1e-9, "T's bottom travels along U's top: {before:?}");
    for (guides, right, target) in [(30, GUIDE, "guide"), (3, 4.5, "handle")] {
        only(&mut s, &["snap_handles", "guides"], 30, guides);
        let dx = 4.5 - 2.0 * PX - before.x1;
        let moved = run(&mut s, "shape.move", json!({"ids": [t], "dx": dx, "dy": 0.3, "snap": {"zoom": 120, "lock": "x"}}));
        let after = box_of(s.document().unwrap(), 1, &[t]).unwrap();
        assert!(near((after.x1, after.y0), (right, before.y0)) && targets(&moved["snap"]) == [target], "Guides {guides}: {after:?} {moved}");
        run(&mut s, "edit.undo", json!({}));
    }
}

#[test]
fn a_turned_shape_goes_to_the_guide_by_its_box_and_takes_its_height_from_a_handle() {
    // T turned an eighth of a turn: its right corner is let go 2 pixels short of the middle of U's left side, both ways.
    let (mut s, t) = drawing(false);
    run(&mut s, "shape.rotate", json!({"ids": [t], "angle": 45.0}));
    only(&mut s, &["snap_handles", "guides"], 30, 30);
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let (dx, dy) = (4.5 - 2.0 * PX - half - 9.0, 5.0 + 2.0 * PX - 2.0);
    let moved = run(&mut s, "shape.move", json!({"ids": [t], "dx": dx, "dy": dy, "snap": {"zoom": 120}}));
    let after = box_of(s.document().unwrap(), 1, &[t]).unwrap();
    assert!((after.x1 - GUIDE).abs() < 1e-6 && ((after.y0 + after.y1) / 2.0 - 5.0).abs() < 1e-6, "{after:?} {moved}");
    assert_eq!(targets(&moved["snap"]), ["guide", "handle"], "{moved}");
}

#[test]
fn a_drop_lands_by_the_guide_and_the_handle_too() {
    let (mut s, _) = drawing(false);
    only(&mut s, &["snap_handles", "guides"], 30, 30);
    // The stock rectangle is 1.5 by 1 inch.
    let at = (4.5 - 2.0 * PX - 0.75, 5.5 + 2.0 * PX + 0.5);
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": at.0, "y": at.1, "snap": {"zoom": 120}}));
    let made = box_of(s.document().unwrap(), 1, &[id_of(&dropped)]).unwrap();
    assert!(near((made.x1, made.y0), (GUIDE, 5.5)), "{made:?} {dropped}");
    assert_eq!(dropped["snap"]["held"], json!([id_of(&dropped)]), "{dropped}");
}

#[test]
fn a_page_drawn_to_a_scale_has_the_same_places_on_paper() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 12.0}));
    square(&mut s, 5.0, 5.0);
    let t = square(&mut s, 9.0, 2.0);
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": GUIDE}));
    let short = (4.5 - 2.0 * PX, 5.5 + 2.0 * PX);
    for (kinds, want) in [(["snap_handles", "guides"], (GUIDE, 5.5)), (["snap_vertices", "guides"], (GUIDE, short.1))] {
        only(&mut s, &kinds, 30, 30);
        let (at, told) = let_go(&mut s, t, short);
        assert!(near(at, want), "{kinds:?}: {at:?} {told}");
    }
}

// ---- what keeps its order, and what the order costs ----------------------------------------------------------------------------------------------------------

#[test]
fn a_connectors_end_and_a_drawing_tools_point_go_to_the_places_of_other_shapes_before_a_guide() {
    let strength = Strength { guides: 30, points: 30, geometry: 30, ..Strength::default() };
    for (kind, target, place) in [
        ("snap_connection_points", Target::ConnectionPoint, (4.5, 5.0)),
        ("snap_vertices", Target::Vertex, (4.5, 5.5)),
        ("snap_handles", Target::Handle, (4.5, 5.5)),
        ("intersections", Target::Intersection, (4.5, 5.5)),
    ] {
        let (s, _) = drawing(kind == "intersections");
        let doc = s.document().unwrap();
        let page = SnapPage::read(doc, 1).unwrap();
        let mut settings = SnapSettings { snap: true, glue: true, guides: true, glue_guides: true, strength, ..SnapSettings::none() };
        let glued = kind.replace("snap_", "glue_");
        for name in [kind, glued.as_str()] {
            if let Some(at) = SnapSettings::index_of(name) {
                settings.put(at, true);
            }
        }
        let from = (place.0 - 2.0 * PX, place.1 + 2.0 * PX);
        for using in [Use::Place, Use::Connect] {
            let out = snap(doc, &page, &settings, &Query { subject: Subject::Point(from), using, moving: &[], zoom: 120.0, own_points: &[] });
            assert!((out.dx - 2.0 * PX).abs() < 1e-12 && (out.dy + 2.0 * PX).abs() < 1e-12, "{kind}, {using:?}: {out:?}");
            assert_eq!(out.hits.iter().map(|h| (h.target, h.axis)).collect::<Vec<_>>(), [(target, None)], "{kind}, {using:?}");
        }
    }
}

/// What the box `r` with the connection points `own` is pulled to on the page `page` of `doc`, where the shape T moves.
fn asked((doc, page, t): (&Document, &SnapPage, u32), settings: &SnapSettings, r: Rect, own: &[(f64, f64)]) -> Snapped {
    snap(doc, page, settings, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[t], zoom: 120.0, own_points: own })
}

#[test]
fn a_guide_out_of_reach_costs_no_query_and_one_in_reach_no_more_than_a_call_may_make() {
    let (mut s, t) = drawing(false);
    let guided = s.document().unwrap().clone();
    run(&mut s, "edit.undo", json!({}));
    let bare = s.document().unwrap().clone();
    let (guided_page, bare_page) = (SnapPage::read(&guided, 1).unwrap(), SnapPage::read(&bare, 1).unwrap());
    assert_eq!((guided_page.guides.len(), bare_page.guides.len()), (1, 0));
    let settings = SnapSettings { snap: true, guides: true, snap_handles: true, snap_geometry: true, alignment_box: true, ..SnapSettings::none() };
    let own = [(12.0, 9.0)];
    let far = Rect { x0: 8.0, y0: 7.0, x1: 9.0, y1: 8.0 };
    // Its left side is 0.03 inch from the line of U's left side, and nothing is in reach of its height.
    let aligned = Rect { x0: 4.53, y0: 7.0, x1: 5.73, y1: 7.7 };
    for (r, own, queries) in [(far, &[][..], 1), (far, &own[..], 2), (aligned, &own[..], 3)] {
        let (without, with) = (asked((&bare, &bare_page, t), &settings, r, own), asked((&guided, &guided_page, t), &settings, r, own));
        assert_eq!((without.queries, with.queries), (queries, queries), "{r:?}, {} points of its own", own.len());
        assert_eq!((without.dx, without.dy, &without.hits), (with.dx, with.dy, &with.hits));
        assert_eq!(without.guide_pairs, 0, "with no guide nothing is weighed");
    }
    // Beside the guide, wherever the box is let go and whatever pulls, a call keeps to its bound, and the guide takes the box from its own reach (10 pixels) and no farther.
    for step in 0..40 {
        let x = 4.2 + f64::from(step) * 0.01;
        let reached = (x - GUIDE).abs() * 120.0 <= 10.0;
        for (handles, dynamic_grid) in [(false, false), (true, false), (false, true), (true, true)] {
            let settings = SnapSettings { snap_handles: handles, dynamic_grid, grid: true, ..settings };
            for own in [&[][..], &own[..]] {
                let out = asked((&guided, &guided_page, t), &settings, Rect { x0: x - 1.0, y0: 5.52, x1: x, y1: 6.52 }, own);
                assert!(out.queries <= MAX_LIBRARY_QUERIES, "{x}: {out:?}");
                assert_eq!(out.hits.iter().any(|h| h.target == Target::Guide && h.axis == Some(Axis::X)), reached, "{x}: {out:?}");
                let drawn = |m: &SnapMark| matches!(m, SnapMark::Line { axis: Axis::X, at, hit: true, .. } if (at - GUIDE).abs() < 1e-9);
                assert!(!reached || out.marks.iter().any(drawn), "{x}: {out:?}");
            }
        }
    }
}
