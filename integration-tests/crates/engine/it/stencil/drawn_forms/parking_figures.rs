//! What the figures of the car park and road masters are painted with:
//! the stripe and the ramp of the curbs, the lawn of the first centre island, the side of its line that the first end island stands
//! on and its hatch, the open ends of the curved road, and the thin lines of the older file.

use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::parking_points::{drop_in, frame, points};
use super::reading::{Dropped, Piece};

const CURRENT: &str = "parking-roads";
const OLDER: &str = "parking-roads-classic";
const STENCILS: [&str; 2] = [CURRENT, OLDER];
/// The side of the box of a curb on a metric page, in millimetres.
const CURB_BOX: f64 = 6096.0;
/// One less the cosine of 45 degrees.
const K: f64 = 0.292_893_218_813_452_5;
/// The masters of the older file that are thin lines and nothing else.
const THIN: [&str; 10] = [
    "center-island-1",
    "center-island-2",
    "end-island-1",
    "end-island-2",
    "corner-curb-1",
    "corner-curb-2",
    "curb-with-ramp",
    "intersection",
    "driveway-beveled",
    "driveway-rounded",
];

/// The pieces that the member `name` draws.
fn of<'a>(pieces: &'a [Piece], name: &str) -> Vec<&'a Piece> {
    pieces.iter().filter(|piece| piece.member == name).collect()
}

/// Whether some of `pieces` has a place within `by` of `(x, y)`, in shares of the box.
fn passes(pieces: &[&Piece], (x, y): (f64, f64), by: f64) -> bool {
    pieces.iter().any(|piece| {
        piece.points.windows(2).any(|pair| {
            let [a, b] = pair else { return false };
            let along = *b - *a;
            let t = if along.hypot2() > 0.0 { ((Point::new(x, y) - *a).dot(along) / along.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
            a.lerp(*b, t).distance(Point::new(x, y)) <= by
        })
    })
}

/// The lines of the ramp: what the shape itself draws with a line and no fill, the two longer lines and the one that joins them first, then the two short ones.
/// The line of the edge is one more such line: the last one on the current master, the first one on the older.
fn ramp(d: &Dropped, stencil: &str) -> Vec<Piece> {
    let mut lines: Vec<Piece> = d.pieces().into_iter().filter(|piece| piece.member.is_empty() && !piece.filled).collect();
    assert_eq!(lines.len(), 4, "{stencil}: the line of the edge and the three lines of the ramp");
    if stencil == CURRENT {
        lines.pop();
    } else {
        lines.remove(0);
    }
    lines
}

#[test]
fn the_ramp_of_a_curb_has_the_corners_and_the_outer_ends_the_page_has() {
    let pages = [
        (CURRENT, [(0.350, 0.487), (0.487, 0.350), (0.116, 0.399), (0.399, 0.116), (0.175, 0.312), (0.312, 0.175)], (0.4185, 0.4185)),
        (OLDER, [(0.367, 0.4835), (0.4835, 0.367), (0.137, 0.367), (0.367, 0.137), (0.194, 0.310), (0.310, 0.194)], (0.425, 0.425)),
    ];
    for (stencil, places, between) in pages {
        for units in ["metric", "us"] {
            let master = format!("{stencil}.curb-with-ramp");
            let d = drop_in(&master, units, true);
            let lines = ramp(&d, stencil);
            if units == "metric" {
                let pieces: Vec<&Piece> = lines.iter().collect();
                for place in places {
                    assert!(passes(&pieces, place, 0.002), "{master}: {place:?}");
                }
                assert!(passes(&pieces, between, 0.002), "{master}: the line between the inner corners");
            }
        }
    }
}

/// With another radius the ramp keeps its size and goes with the middle of the bend: its outer ends stay on the edge at the road, on the bend or, with a small
/// radius, on the leg; the short lines of the older file end on the straight piece between the two feet.
#[test]
fn the_ramp_of_a_curb_goes_with_the_bend_and_ends_on_the_edge_at_the_road() {
    for (stencil, along, up) in [(CURRENT, 669.0, 1504.0), (OLDER, 773.0, 1483.0)] {
        let mut d = drop_in(&format!("{stencil}.curb-with-ramp"), "metric", true);
        let id = d.id;
        for radius in [800.0, 3000.0, 5000.0, 8000.0_f64] {
            d.command("shapedata.set", serde_json::json!({ "id": id, "page": 1, "values": [{ "row": "Radius", "value": format!("{radius} mm") }] }));
            let lines = ramp(&d, stencil);
            let what = format!("{stencil} radius {radius}");
            let mm = |p: Option<&Point>| p.map_or((f64::NAN, f64::NAN), |p| (p.x * CURB_BOX, p.y * CURB_BOX));
            let feet = [mm(lines[0].points.first()), mm(lines[0].points.last())];
            let short = [mm(lines[1].points.last()), mm(lines[2].points.last())];
            let on_edge: Vec<(f64, f64)> = if stencil == CURRENT { feet.into_iter().chain(short).collect() } else { feet.to_vec() };
            for (x, y) in on_edge {
                let off = if y > radius + 1.0 {
                    x.abs()
                } else if x > radius + 1.0 {
                    y.abs()
                } else {
                    ((x - radius).hypot(y - radius) - radius).abs()
                };
                assert!(off < 2.0, "{what}: the end ({x:.0}, {y:.0}) is {off:.1} mm off the edge");
            }
            if stencil == OLDER {
                for (x, y) in short {
                    assert!((x + y - (feet[0].0 + feet[0].1)).abs() < 2.0, "{what}: ({x:.0}, {y:.0}) is off the straight piece");
                }
            }
            let corner = (radius * K + along, radius * K + up);
            let start = mm(lines[1].points.first());
            assert!((start.0 - corner.0).abs() < 1.0 && (start.1 - corner.1).abs() < 1.0, "{what}: the inner corner is at {start:?}, not {corner:?}");
        }
    }
}

/// The gray has no line round it, and the yellow of the stripe is twice as long as the black: `LinePattern` 23 with flat ends.
#[test]
fn a_curb_has_its_stripe_along_the_edge_at_the_road_and_not_along_the_inner_one() {
    for name in ["corner-curb-1", "curb-with-ramp"] {
        let master = format!("{CURRENT}.{name}");
        let d = drop_in(&master, "metric", true);
        let pieces = d.pieces();
        for member in ["Stripe", "Stripe dashes"] {
            let stripe = of(&pieces, member);
            for place in [(0.0, 1.0), (0.0, 0.820), (0.240, 0.240), (0.820, 0.0), (1.0, 0.0)] {
                assert!(passes(&stripe, place, 0.002), "{master} {member}: {place:?}");
            }
            assert!(!passes(&stripe, (0.468, 0.468), 0.02), "{master} {member}: the inner edge has no stripe");
        }
        assert!((d.number(Some("Stripe dashes"), "LinePattern") - 23.0).abs() < 1e-9, "{master}");
        let band = pieces.iter().find(|piece| piece.member.is_empty() && piece.filled).unwrap();
        assert!(band.fill.contains("RGB(191,191,191)") && !band.lined, "{master}: a gray band with no line round it: {}", band.fill);
        // Curb with ramp alone keeps a thin black line along its inner edge and across both ends.
        let lined: Vec<&Piece> = pieces.iter().filter(|piece| piece.member.is_empty() && piece.lined).collect();
        let ramp = name == "curb-with-ramp";
        for place in [(1.0, 0.161), (0.161, 1.0), (0.468, 0.468)] {
            assert_eq!(passes(&lined, place, 0.002), ramp, "{master}: a line at {place:?}");
        }
    }
}

#[test]
fn the_third_corner_curb_and_the_intersection_have_no_line_round_their_gray() {
    for name in ["corner-curb-3", "intersection"] {
        for units in ["metric", "us"] {
            let master = format!("{CURRENT}.{name}");
            let d = drop_in(&master, units, true);
            let pieces = d.pieces();
            let own: Vec<&Piece> = of(&pieces, "");
            assert!(!own.is_empty() && own.iter().all(|piece| piece.filled && !piece.lined), "{master} {units}");
            assert!(!of(&pieces, "Stripe").is_empty(), "{master} {units}: the stripe");
            assert!((d.number(Some("Stripe dashes"), "LinePattern") - 23.0).abs() < 1e-9, "{master} {units}");
        }
    }
}

#[test]
fn the_centre_islands_have_a_stripe_all_round_and_grass_inside() {
    type Places = &'static [(f64, f64)];
    // The first one has two round corners and the second four, so the corners of its box stay blank.
    let islands: [(&str, Places, Places); 2] = [
        ("center-island-1", &[(0.5, 0.0), (0.0, 0.0), (0.0, 0.4), (0.5, 1.0), (1.0, 0.4)], &[]),
        ("center-island-2", &[(0.5, 0.0), (0.0, 0.5), (0.5, 1.0), (1.0, 0.5)], &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)]),
    ];
    for (name, drawn, blank) in islands {
        let master = format!("{CURRENT}.{name}");
        let mut d = drop_in(&master, "metric", true);
        let pieces = d.pieces();
        let stripe = of(&pieces, "Stripe");
        for &place in drawn {
            assert!(passes(&stripe, place, 0.002), "{master}: the stripe at {place:?}");
        }
        for &place in blank {
            assert!(!passes(&stripe, place, 0.002), "{master}: a round corner at {place:?}");
        }
        let lawn = of(&pieces, "Lawn");
        assert!(lawn.iter().any(|piece| piece.filled && piece.fill == "RGB(112,173,71)"), "{master}: the lawn");
        assert!(!pieces.iter().any(|piece| piece.lined && piece.passes((0.1, 0.5))), "{master}: no line inside the edge");
        assert_eq!(of(&pieces, "").len(), 1, "{master}: the island itself is its outline alone");
        d.choose("WithoutGrassLawn");
        assert!(of(&d.pieces(), "Lawn").is_empty(), "{master}: no lawn when the menu says so");
    }
}

#[test]
fn the_second_end_island_is_hatched_and_keeps_its_thick_line() {
    for units in ["metric", "us"] {
        let master = format!("{CURRENT}.end-island-2");
        let d = drop_in(&master, units, true);
        assert_eq!(d.number(None, "FillPattern"), 2.0, "{master} {units}: the hatch");
        let pieces = d.pieces();
        let own: Vec<&Piece> = of(&pieces, "");
        assert!(own.iter().all(|piece| piece.lined && piece.fill.contains("RGB(0,0,0)")), "{master} {units}: black lines of the hatch");
        let points_of_weight = d.number(None, "LineWeight") * 72.0;
        assert!((points_of_weight - 3.75).abs() < 0.01, "{master} {units}: {points_of_weight} pt");
    }
}

/// The older curbs and the older intersection have no handles, where their namesakes have two.
#[test]
fn the_older_curbs_and_the_older_intersection_have_no_handle() {
    for name in ["corner-curb-1", "corner-curb-2", "curb-with-ramp", "intersection"] {
        for units in ["metric", "us"] {
            for (stencil, count) in [(CURRENT, 2), (OLDER, 0)] {
                let master = format!("{stencil}.{name}");
                let mut d = drop_in(&master, units, true);
                let listed = d.command("shape.controls", json!({ "page": 1, "id": d.id }));
                assert_eq!(listed["handles"].as_array().map_or(0, Vec::len), count, "{master} {units}: {listed}");
            }
        }
    }
}

/// The end island's line goes down from its begin, and all of it stands to the left of that line, with its point as far left of the end as it is high. The
/// current one is hatched; the older one has no fill and no slanted side.
#[test]
fn the_first_end_island_stands_to_the_left_of_its_line() {
    for stencil in STENCILS {
        for units in ["metric", "us"] {
            for scaled in [true, false] {
                let what = format!("{stencil}.end-island-1 {units} scaled {scaled}");
                let d = drop_in(&format!("{stencil}.end-island-1"), units, scaled);
                let n = |name: &str| d.number(None, name);
                assert_eq!((n("FlipY"), n("LocPinY")), (1.0, 0.0), "{what}");
                if stencil == CURRENT {
                    assert_eq!(n("FillPattern"), 2.0, "{what}: the hatch");
                }
                assert!(n("EndY") < n("BeginY") && (n("EndX") - n("BeginX")).abs() < 1e-9, "{what}: the line goes down");
                let to_page = d.to_page();
                let (_, height, count) = frame(&d);
                assert_eq!(count, 1, "{what}");
                let (x, y) = points(&d)[0];
                let point = to_page * Point::new(x, y);
                let want = Point::new(n("EndX") - height, n("EndY"));
                assert!(point.distance(want) < 1e-4, "{what}: the point is at {point:?}, not {want:?}");
                for piece in d.pieces() {
                    assert!(piece.points.iter().all(|&p| (to_page * p).x <= n("BeginX") + 1e-6), "{what}: ink to the right of the line");
                    assert!(!piece.passes((0.9, 0.2)), "{what}: the lower right corner of the box lies outside");
                }
            }
        }
    }
}

#[test]
fn the_curved_road_is_dark_with_white_lines_and_open_at_both_ends() {
    let mut d = drop_in("parking-roads.curved-road", "metric", true);
    let pieces = d.pieces();
    let road = pieces.iter().find(|piece| piece.member.is_empty()).unwrap();
    assert!(road.filled && !road.lined && road.fill.contains("RGB(89,89,89)"), "a filled road with no line: {}", road.fill);
    let lined: Vec<&Piece> = pieces.iter().filter(|piece| piece.lined).collect();
    for end in [(0.1, 1.0), (0.35, 1.0), (1.0, 0.1), (1.0, 0.35)] {
        assert!(!passes(&lined, end, 0.002), "no line closes the end at {end:?}");
    }
    for (member, places) in [("Edge lines", [(0.0, 0.6), (0.445, 0.9)]), ("Middle line", [(0.222, 0.9), (0.9, 0.222)])] {
        let drawn = of(&pieces, member);
        assert!(places.iter().all(|&place| passes(&drawn, place, 0.002)), "{member}: {places:?}");
    }
    for (member, millimetres) in [("Edge lines", 4.5), ("Middle line", 2.1)] {
        let wide = d.number(Some(member), "LineWeight") * 25.4;
        assert!((wide - millimetres).abs() < 0.01, "{member}: {wide} mm");
    }
    d.choose("Type2");
    let pieces = d.pieces();
    assert!(of(&pieces, "Middle line").is_empty() && !of(&pieces, "Edge lines").is_empty(), "the menu takes the middle line away");
}

/// The older file has no gray, no stripe, no grass and no hatching, and each of its lines is open but the outline of its second centre island.
#[test]
fn the_older_file_draws_its_curbs_islands_and_driveways_as_thin_lines() {
    for name in THIN {
        for units in ["metric", "us"] {
            let what = format!("{OLDER}.{name} {units}");
            let d = drop_in(&format!("{OLDER}.{name}"), units, true);
            let pieces = d.pieces();
            assert!(!pieces.is_empty(), "{what}");
            assert!(pieces.iter().all(|piece| piece.member.is_empty() && piece.lined && !piece.filled), "{what}: lines of its own with no fill");
            let points_of_weight = d.number(None, "LineWeight") * 72.0;
            assert!((points_of_weight - 0.24).abs() < 0.01, "{what}: {points_of_weight} pt");
            let closed = pieces.iter().any(|piece| piece.points.first().zip(piece.points.last()).is_some_and(|(a, b)| a.distance(*b) < 1e-6));
            assert_eq!(closed, name == "center-island-2", "{what}: an open line");
        }
    }
}

/// The corners of the older figures on a metric page of 1:500, and places of the current figures that they leave blank.
#[test]
fn the_older_figures_have_the_corners_of_the_page() {
    type Places = &'static [(f64, f64)];
    let pages: [(&str, Places, Places); 7] = [
        ("center-island-1", &[(0.0, 0.3), (1.0, 0.3), (0.5, 1.0)], &[(0.5, 0.0)]),
        ("end-island-1", &[(0.0, 0.0), (1.0, 1.0)], &[(0.5, 0.5)]),
        ("corner-curb-1", &[(0.0, 1.0), (0.240, 0.240), (1.0, 0.0)], &[(0.468, 0.468)]),
        ("corner-curb-2", &[(0.0, 1.820), (0.240, 1.240), (1.0, 1.0), (0.0, -0.820), (0.240, -0.240), (1.0, 0.0)], &[(0.468, 0.468)]),
        ("curb-with-ramp", &[(0.0, 1.0), (0.137, 0.367), (0.252, 0.252), (0.367, 0.137), (1.0, 0.0)], &[(0.240, 0.240), (0.468, 0.468)]),
        ("intersection", &[(1.240, 1.240), (-0.240, -0.240), (1.0, 1.820), (1.820, 1.0)], &[(1.469, 1.469)]),
        ("driveway-beveled", &[(-0.131, 1.0), (0.0, 0.606), (0.0, 0.0), (1.131, 1.0), (1.0, 0.606), (1.0, 0.0)], &[(0.5, 0.0), (0.5, 1.0)]),
    ];
    for (name, drawn, blank) in pages {
        let d = drop_in(&format!("{OLDER}.{name}"), "metric", true);
        let pieces = d.pieces();
        let all: Vec<&Piece> = pieces.iter().collect();
        for &place in drawn {
            assert!(passes(&all, place, 0.002), "{name}: ink at {place:?}");
        }
        for &place in blank {
            assert!(!passes(&all, place, 0.002), "{name}: no ink at {place:?}");
        }
    }
}
