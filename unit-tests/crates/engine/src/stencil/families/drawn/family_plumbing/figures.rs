//! The outlines: in every size, second size and view a part's outline is closed, does not cross itself and fills its box exactly.

use diacraft_doc::Owner;
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, Point, Shape as _};

use super::{METRIC, NEAR, PARTS, SMALL, US, branched, cell, choose, drop_part, page, plan, views_of, write};
use crate::Session;
use crate::draw::Reader;

/// A test for each part, so that they run side by side.
macro_rules! sweeps {
    ($($test:ident => $kind:literal),* $(,)?) => {
        $(
            #[test]
            fn $test() {
                sweep($kind);
            }
        )*

        #[test]
        fn every_part_has_a_sweep() {
            assert_eq!([$($kind),*], PARTS.map(|(id, ..)| id));
        }
    };
}

sweeps! {
    a_pipe_fills_its_box_in_every_size => "pipe",
    a_quarter_bend_fills_its_box_in_every_size => "quarter-bend",
    a_long_sweep_fills_its_box_in_every_size => "long-sweep-quarter-bend",
    a_vent_bend_fills_its_box_in_every_size => "vent-quarter-bend",
    a_sixth_bend_fills_its_box_in_every_size => "sixth-bend",
    an_eighth_bend_fills_its_box_in_every_size => "eighth-bend",
    a_sixteenth_bend_fills_its_box_in_every_size => "sixteenth-bend",
    a_sanitary_tee_fills_its_box_in_every_size => "sanitary-tee",
    a_double_sanitary_tee_fills_its_box_in_every_size => "double-sanitary-tee",
    a_vent_tee_fills_its_box_in_every_size => "vent-tee",
    a_test_tee_fills_its_box_in_every_size => "test-tee",
    a_wye_fills_its_box_in_every_size => "wye",
    a_double_wye_fills_its_box_in_every_size => "double-wye",
    a_combination_fills_its_box_in_every_size => "combination-wye-eighth-bend",
    a_coupling_fills_its_box_in_every_size => "coupling",
    a_reducer_fills_its_box_in_every_size => "reducer",
    a_cleanout_fills_its_box_in_every_size => "cleanout",
    a_cap_fills_its_box_in_every_size => "cap",
    a_p_trap_fills_its_box_in_every_size => "p-trap",
    a_closet_flange_fills_its_box_in_every_size => "closet-flange",
}

/// How many straight pieces a curve is cut into where the outline is held against itself.
const PIECES: u32 = 24;

/// The paths the shape draws on the page, the outline first.
fn paths(s: &Session, id: u32) -> Vec<BezPath> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page(s)), id).unwrap();
    crate::snap::outline_for(&Reader::new(doc), &at, 1.0, &mut crate::snap::Budget::new(), crate::snap::Purpose::Box).paths
}

/// The corners of the outline, its curves cut into pieces, with no place twice in a row; the last is the first again.
fn corners(path: &BezPath) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for segment in path.segments() {
        let pieces = if matches!(segment, kurbo::PathSeg::Line(_)) { 1 } else { PIECES };
        for at in 0..=pieces {
            let next = segment.eval(f64::from(at) / f64::from(pieces));
            if out.last().is_none_or(|last| last.distance(next) > 1e-7) {
                out.push(next);
            }
        }
    }
    out
}

/// Whether the pieces `a` and `b` share a place that is more than the end of one laid at the end of the other.
fn cross((a0, a1): (Point, Point), (b0, b1): (Point, Point)) -> bool {
    let side = |p: Point, q: Point, r: Point| (q - p).cross(r - p);
    let (c0, c1) = (side(a0, a1, b0), side(a0, a1, b1));
    let (d0, d1) = (side(b0, b1, a0), side(b0, b1, a1));
    c0 * c1 < -1e-18 && d0 * d1 < -1e-18
}

/// What is wrong with the outline of the shape `id`, in words; empty for one that is closed, does not cross itself and fills its box.
fn problems(s: &Session, id: u32) -> Vec<String> {
    let mut wrong = Vec::new();
    let paths = paths(s, id);
    assert_eq!(paths.first().map(|p| p.segments().count() > 3), Some(true), "the shape has an outline");
    let outline = &paths[0];
    let corners = corners(outline);
    if corners[0].distance(corners[corners.len() - 1]) > 1e-9 {
        wrong.push("it is open".to_owned());
    }
    let pieces: Vec<(Point, Point)> = corners.windows(2).map(|pair| (pair[0], pair[1])).collect();
    for (at, piece) in pieces.iter().enumerate() {
        if let Some(other) = pieces.iter().skip(at + 2).find(|other| cross(*piece, **other)) {
            wrong.push(format!("it crosses itself at {piece:?} and {other:?}"));
            break;
        }
    }
    let corner = (cell(s, id, "PinX") - cell(s, id, "LocPinX"), cell(s, id, "PinY") - cell(s, id, "LocPinY"));
    let size = (cell(s, id, "Width"), cell(s, id, "Height"));
    let reached = outline.bounding_box();
    for (side, got, want) in [
        ("left", reached.x0, corner.0),
        ("lower", reached.y0, corner.1),
        ("right", reached.x1, corner.0 + size.0),
        ("upper", reached.y1, corner.1 + size.1),
    ] {
        if (got - want).abs() >= NEAR {
            wrong.push(format!("its {side} side is at {got}, and the box's at {want}"));
        }
    }
    // The strokes lie within the outline's box, on or inside the part.
    for stroke in &paths[1..] {
        let within = stroke.bounding_box();
        if within.x0 < reached.x0 - NEAR || within.x1 > reached.x1 + NEAR || within.y0 < reached.y0 - NEAR || within.y1 > reached.y1 + NEAR {
            wrong.push(format!("a stroke leaves the box: {within:?}"));
        }
        if stroke.segments().any(|segment| segment.arclen(1e-6) < 1e-6) {
            wrong.push("a stroke has no length".to_owned());
        }
    }
    wrong
}

/// Holds the part `kind` in every size of its list, with every branch up to the size (a reducer with every small end), plain and swapped, seen from
/// the side and from each of its views, to the rules of an outline.
fn sweep(kind: &str) {
    let (_, _, from, to, _) = *PARTS.iter().find(|(id, ..)| *id == kind).unwrap();
    let mut wrong = Vec::new();
    let mut held = 0;
    for (units, scale, names) in [("us", 12.0, US), ("metric", 20.0, METRIC)] {
        let mut s = plan(units, scale);
        let id = drop_part(&mut s, kind);
        for size in from..=to {
            choose(&mut s, id, "Size", names[size]);
            let (row, others) = match kind {
                "reducer" => (Some("Small"), SMALL.0..=SMALL.1),
                _ if branched(kind) => (Some("Branch"), from..=size),
                _ => (None, size..=size),
            };
            for other in others {
                if let Some(row) = row {
                    choose(&mut s, id, row, names[other]);
                }
                for swap in if kind == "pipe" { &["0"][..] } else { &["0", "1"] } {
                    write(&mut s, id, "User.Swap", swap);
                    for view in 0..=views_of(kind).len() {
                        if kind != "pipe" {
                            write(&mut s, id, "User.View", &view.to_string());
                        }
                        held += 1;
                        let what = format!("{} x {}, swap {swap}, view {view}", names[size], names[other]);
                        wrong.extend(problems(&s, id).into_iter().map(|problem| format!("{what}: {problem}")));
                    }
                }
            }
        }
    }
    assert!(held >= 2 * (to - from + 1), "{kind}: {held} figures");
    assert!(wrong.is_empty(), "{kind}: {} of {held} figures:\n{}", wrong.len(), wrong.join("\n"));
}

/// The arcs of the 3 in 1/4 Bend lie about one centre, the inner one a pipe's width nearer to it, on the side of the turn: a bow of the wrong sign
/// bulges the other way, and is no crossing.
#[test]
fn the_two_sides_of_a_bend_turn_about_one_centre() {
    for swap in ["0", "1"] {
        let mut s = super::us();
        let id = drop_part(&mut s, "quarter-bend");
        write(&mut s, id, "User.Swap", swap);
        let j = (cell(&s, id, "PinX") - cell(&s, id, "LocPinX") + super::user(&s, id, "JX"), cell(&s, id, "PinY") - 6.5285 / 2.0 + 1.966);
        let across = if swap == "0" { 3.0625 } else { -3.0625 };
        let centre = Point::new(j.0 + across, j.1 + 3.0625);
        let outline = &paths(&s, id)[0];
        let mut radii: Vec<f64> = Vec::new();
        for segment in outline.segments().filter(|segment| !matches!(segment, kurbo::PathSeg::Line(_))) {
            for at in [0.0, 0.25, 0.5, 0.75, 1.0] {
                radii.push(segment.eval(at).distance(centre));
            }
        }
        assert!(radii.len() >= 10, "two arcs: {radii:?}");
        let (inner, outer) = (3.0625 - 1.75, 3.0625 + 1.75);
        assert!(radii.iter().all(|r| (r - inner).abs() < 0.002 || (r - outer).abs() < 0.002), "swap {swap}: {radii:?}");
        assert!(radii.iter().any(|r| (r - inner).abs() < 0.002) && radii.iter().any(|r| (r - outer).abs() < 0.002), "both sides: {radii:?}");
    }
}

/// The corner under a sanitary tee's branch is hollow, and so is the long arc over the branch of the combination: the part lies outside the corner's
/// own curve.
#[test]
fn a_tee_is_hollow_under_its_branch_and_the_combination_sweeps_down_from_it() {
    let mut s = super::us();
    let tee = drop_part(&mut s, "sanitary-tee");
    let at = |s: &Session, id: u32, x: f64, y: f64| {
        let left = (cell(s, id, "PinX") - cell(s, id, "LocPinX"), cell(s, id, "PinY") - cell(s, id, "LocPinY"));
        Point::new(left.0 + super::user(s, id, "JX") + x, left.1 + super::user(s, id, "JY") + y)
    };
    // The corner of the run and the branch is at (1.75, -1.75), and the radius the 1.3125 inches between it and the branch's socket.
    let outline = paths(&s, tee).swap_remove(0);
    assert_ne!(outline.winding(at(&s, tee, 1.80, -1.80)), 0, "the corner is filled");
    assert_eq!(outline.winding(at(&s, tee, 2.40, -2.40)), 0, "and round");
    // From the branch's upper side at (7.5625, 1.75) down to the run's socket at (1.966, -1.0625).
    let combination = drop_part(&mut s, "combination-wye-eighth-bend");
    let outline = paths(&s, combination).swap_remove(0);
    assert_ne!(outline.winding(at(&s, combination, 4.7, 0.9)), 0, "the arc bulges up from the straight line between them");
    assert_eq!(outline.winding(at(&s, combination, 3.0, 1.6)), 0, "and comes down to the run");
}
