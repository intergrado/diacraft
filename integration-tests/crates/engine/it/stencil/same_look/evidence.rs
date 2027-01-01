//! What the Evidence markers, the arm and the leg that drew like a neighbor show now, each as a drop makes it.
//!
//! Places are shares of the box from its lower left corner. A marker's box is square, so a share of its width is the same length as that share of its height. What a marker draws besides its
//! picture is left out: the square, the number tag at the upper right and the measuring line of a fresh marker, which runs out of the box.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_geom::kurbo::{BezPath, PathEl, Point, Rect, Shape as _, flatten};
use serde_json::json;

use super::shell_and_office::{Dropped, assert_mirrored, runs};

const STENCIL: &str = "crime-scene-evidence";

/// How far a length or place may lie from what is said, as a share of the box.
const NEAR: f64 = 0.015;

fn marker(master: &str) -> Dropped {
    Dropped::new(STENCIL, master)
}

/// The runs of the picture, in the order the section draws them.
fn picture(shape: &Dropped) -> Vec<BezPath> {
    let inside = |r: Rect| r.x0 > -NEAR && r.y0 > -NEAR && r.x1 < 1.0 + NEAR && r.y1 < 1.0 + NEAR;
    let square = |r: Rect| r.x0 < NEAR && r.y0 < NEAR && r.x1 > 1.0 - NEAR && r.y1 > 1.0 - NEAR;
    let tag = |r: Rect| r.x0 > 0.7 - NEAR && r.y0 > 0.75 - NEAR;
    let found: Vec<BezPath> = shape
        .lines()
        .iter()
        .flat_map(runs)
        .filter(|run| {
            let r = run.bounding_box();
            inside(r) && !square(r) && !tag(r)
        })
        .collect();
    assert!(!found.is_empty(), "{}: it draws no picture", shape.name);
    found
}

fn bounds(all: &[BezPath]) -> Rect {
    all.iter().map(|run| run.bounding_box()).reduce(|a, b| a.union(b)).unwrap()
}

/// Every point of the runs, ends and controls.
fn points(all: &[BezPath]) -> Vec<Point> {
    all.iter()
        .flat_map(|run| run.elements())
        .flat_map(|element| match *element {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => vec![p],
            PathEl::QuadTo(a, p) => vec![a, p],
            PathEl::CurveTo(a, b, p) => vec![a, b, p],
            PathEl::ClosePath => Vec::new(),
        })
        .collect()
}

/// The runs that have a curve in them.
fn curved(all: &[BezPath]) -> Vec<&BezPath> {
    all.iter().filter(|run| run.elements().iter().any(|e| matches!(e, PathEl::CurveTo(..)))).collect()
}

/// Whether the run is a ring: curves only, as wide as it is high.
fn is_ring(run: &BezPath) -> bool {
    let r = run.bounding_box();
    (r.width() - r.height()).abs() < NEAR && run.elements().iter().all(|e| matches!(e, PathEl::MoveTo(_) | PathEl::CurveTo(..) | PathEl::ClosePath))
}

/// Whether the picture holds a run of exactly the box from (`x0`, `y0`) to (`x1`, `y1`).
fn has_box(all: &[BezPath], x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
    all.iter().any(|run| {
        let r = run.bounding_box();
        [r.x0 - x0, r.y0 - y0, r.x1 - x1, r.y1 - y1].iter().all(|d| d.abs() < NEAR)
    })
}

fn cross(o: Point, a: Point, b: Point) -> f64 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

/// The convex hull of `all`, counter-clockwise (monotone chain).
fn hull(mut all: Vec<Point>) -> Vec<Point> {
    all.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut lower = half_hull(all.iter().copied());
    lower.extend(half_hull(all.iter().rev().copied()));
    lower
}

/// One side of a hull over places in order, without its last one, which begins the other side.
fn half_hull(places: impl Iterator<Item = Point>) -> Vec<Point> {
    let mut chain: Vec<Point> = Vec::new();
    for p in places {
        while chain.len() >= 2 && cross(chain[chain.len() - 2], chain[chain.len() - 1], p) <= 0.0 {
            chain.pop();
        }
        chain.push(p);
    }
    chain.pop();
    chain
}

/// The distance from `p` to the closed polygon `edges`.
fn to_edges(p: Point, edges: &[Point]) -> f64 {
    (0..edges.len())
        .map(|i| {
            let (a, b) = (edges[i], edges[(i + 1) % edges.len()]);
            let along = ((p - a).dot(b - a) / (b - a).hypot2()).clamp(0.0, 1.0);
            p.distance(a + (b - a) * along)
        })
        .fold(f64::INFINITY, f64::min)
}

/// How deep the outline goes in from its convex hull, and on which side of its middle the deepest place is (positive: the right).
fn hollow(outline: &BezPath) -> (f64, f64) {
    let mut samples = Vec::new();
    flatten(outline.elements().iter().copied(), 1.0e-4, |element| {
        if let PathEl::MoveTo(p) | PathEl::LineTo(p) = element {
            samples.push(p);
        }
    });
    let edges = hull(samples.clone());
    let middle = outline.bounding_box().center().x;
    let (depth, at) = samples.iter().map(|&p| (to_edges(p, &edges), p)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    (depth, at.x - middle)
}

/// The largest run of the picture: the sole of a shoe print.
fn largest(all: &[BezPath]) -> &BezPath {
    all.iter().max_by(|a, b| a.bounding_box().area().total_cmp(&b.bounding_box().area())).unwrap()
}

/// Every point of `a` is one of `b`'s mirrored about `x = 0.5`.
fn mirrors(a: &[Point], b: &[Point]) -> bool {
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| (p.x + q.x - 1.0).abs() < NEAR && (p.y - q.y).abs() < NEAR))
}

#[test]
fn the_small_pool_is_one_small_round_pool_a_quarter_wide() {
    let all = picture(&marker("blood-pool-small"));
    assert_eq!(all.len(), 1);
    let r = bounds(&all);
    assert!((r.width() - 0.25).abs() < NEAR && (r.height() - 0.23).abs() < 3.0 * NEAR, "{r:?}");
}

#[test]
fn the_blood_trail_is_five_drops_in_a_slanting_row_each_smaller() {
    let all = picture(&marker("blood-trail"));
    assert_eq!(all.len(), 5);
    let sizes: Vec<Rect> = all.iter().map(|run| run.bounding_box()).collect();
    for pair in sizes.windows(2) {
        assert!(pair[1].area() < pair[0].area() * 0.9, "smaller: {pair:?}");
        assert!(pair[1].center().x > pair[0].center().x && pair[1].center().y < pair[0].center().y, "a row slanting down to the right: {pair:?}");
    }
    // Each drop has a pointed tail: two straight runs that meet in its tip.
    assert!(all.iter().all(|run| run.elements().iter().filter(|e| matches!(e, PathEl::LineTo(_))).count() >= 2));
}

#[test]
fn the_exit_is_a_ragged_star_of_eight_points_round_a_hole_and_the_entrance_keeps_its_rings() {
    let exit = picture(&marker("bullet-exit"));
    assert_eq!(exit.len(), 2);
    let hole = exit.iter().find(|run| is_ring(run)).unwrap();
    let star = exit.iter().find(|run| !is_ring(run)).unwrap();
    assert_eq!(star.elements().iter().filter(|e| matches!(e, PathEl::LineTo(_))).count(), 16, "eight points and eight notches");
    let middle = hole.bounding_box().center();
    let reach: Vec<f64> = points(std::slice::from_ref(star)).iter().skip(1).map(|p| p.distance(middle)).collect();
    let (far, near): (Vec<f64>, Vec<f64>) = reach.iter().copied().partition(|d| *d > 0.19);
    assert!(far.len() == 8 && near.len() == 8, "{reach:?}");
    assert!(far.iter().any(|d| (d - far[0]).abs() > 0.02), "ragged: {far:?}");
    let entrance = picture(&marker("bullet-entrance"));
    assert!(entrance.len() == 2 && entrance.iter().all(is_ring), "two rings");
}

#[test]
fn the_shell_casing_is_a_long_case_with_a_rim_at_one_end_and_a_mouth_at_the_other() {
    let all = picture(&marker("shell-casing"));
    assert!(has_box(&all, 0.09, 0.27, 0.16, 0.57), "the rim: {all:?}");
    let mouth = curved(&all);
    assert_eq!(mouth.len(), 1);
    let r = mouth[0].bounding_box();
    assert!(r.x1 > 0.85 && r.height() > 2.0 * r.width(), "an open mouth: {r:?}");
    assert!(bounds(&all).width() > 0.75);
}

#[test]
fn the_crowbar_is_a_long_bar_with_a_hook_at_one_end_and_a_claw_at_the_other() {
    let all = picture(&marker("crowbar"));
    let r = bounds(&all);
    // The picture has the lower left of the frame, clear of the tag in the corner opposite.
    assert!(r.x0 > 0.05 && r.y0 > 0.05 && r.x1 < 0.72 && r.y1 < 0.72, "{r:?}");
    assert!(r.width() > 0.6 && r.height() > 0.6, "the bar goes from corner to corner: {r:?}");
    let ends = points(&all);
    let hook = ends.iter().filter(|p| p.x > 0.5 && p.y > 0.5).count();
    assert!(hook > 4, "the hook at the upper end is rounded: {ends:?}");
}

#[test]
fn the_hatchet_is_a_handle_with_a_wedge_blade_on_one_side() {
    let all = picture(&marker("hatchet"));
    assert_eq!(all.len(), 2);
    let handle = all.iter().find(|run| run.bounding_box().height() > 3.0 * run.bounding_box().width()).unwrap().bounding_box();
    let head = curved(&all);
    assert_eq!(head.len(), 1, "the edge is curved");
    let blade = head[0].bounding_box();
    assert!(blade.x1 - handle.x1 > 2.0 * (handle.x0 - blade.x0).max(0.0) + 0.2, "to one side: {blade:?} {handle:?}");
}

#[test]
fn the_cleaver_is_a_broad_blade_with_a_short_handle_and_a_hole_near_the_corner() {
    let all = picture(&marker("cleaver"));
    let blade = largest(&all).bounding_box();
    assert!((blade.height() - 0.35).abs() < NEAR, "{blade:?}");
    let hole = all.iter().find(|run| is_ring(run)).unwrap().bounding_box();
    assert!(hole.x1 < blade.x1 && hole.y1 < blade.y1 && blade.x1 - hole.center().x < 0.15 && blade.y1 - hole.center().y < 0.15, "{hole:?}");
    assert!(all.len() == 3 && bounds(&all).x0 < 0.1);
}

#[test]
fn the_ice_pick_is_a_round_handle_and_one_thin_long_spike() {
    let all = picture(&marker("ice-pick"));
    let handle = all.iter().find(|run| is_ring(run)).unwrap().bounding_box();
    let spike = all.iter().max_by(|a, b| a.bounding_box().width().total_cmp(&b.bounding_box().width())).unwrap().bounding_box();
    assert!(spike.width() > 0.5 && spike.height() < 0.07, "{spike:?}");
    assert!(handle.width() > 0.2 && handle.x1 < spike.x0 + NEAR);
}

#[test]
fn the_screwdriver_is_a_thick_ribbed_handle_a_thin_shaft_and_a_flat_tip() {
    let shape = marker("screwdriver");
    let all = picture(&shape);
    // Level lines inside the handle (its ribs) and past it (the shaft).
    let level: Vec<Rect> = all.iter().map(|run| run.bounding_box()).filter(|r| r.height() < NEAR).collect();
    let ribs = level.iter().filter(|r| r.x1 < 0.42).count();
    let shaft: Vec<&Rect> = level.iter().filter(|r| r.x0 > 0.42).collect();
    assert!(ribs == 2 && shaft.len() == 2 && (shaft[0].y0 - shaft[1].y0).abs() < 0.08, "{}: ribs and a thin shaft: {all:?}", shape.name);
    shape.line((0.92, 0.36), (0.92, 0.48));
}

#[test]
fn the_long_knife_has_a_narrow_blade_over_six_tenths_of_the_width() {
    let all = picture(&marker("long-knife"));
    let blade = all.iter().max_by(|a, b| a.bounding_box().width().total_cmp(&b.bounding_box().width())).unwrap().bounding_box();
    assert!(blade.width() > 0.6 - NEAR && blade.height() < 0.08, "{blade:?}");
    // The large knife keeps the broad one.
    let broad = picture(&marker("large-knife"));
    assert!(broad.iter().any(|run| run.bounding_box().height() > 0.09 && run.bounding_box().width() > 0.5));
}

#[test]
fn the_short_knife_has_a_blade_as_long_as_its_handle() {
    let mut all = picture(&marker("short-knife"));
    assert_eq!(all.len(), 2);
    all.sort_by(|a, b| a.bounding_box().x0.total_cmp(&b.bounding_box().x0));
    let (handle, blade) = (all[0].bounding_box(), all[1].bounding_box());
    assert!((handle.width() - blade.width()).abs() < 2.0 * NEAR, "{handle:?} {blade:?}");
    assert!(blade.height() > handle.height());
}

#[test]
fn the_numchuks_are_two_sticks_in_a_v_joined_at_the_top_by_three_links() {
    let all = picture(&marker("numchuks"));
    assert_eq!(all.len(), 5);
    let (links, sticks): (Vec<&BezPath>, Vec<&BezPath>) = all.iter().partition(|run| curved(std::slice::from_ref(*run)).len() == 1);
    assert_eq!((links.len(), sticks.len()), (3, 2));
    let (a, b) = (sticks[0].bounding_box(), sticks[1].bounding_box());
    assert!(mirrors(&points(&[sticks[0].clone()]), &points(&[sticks[1].clone()])), "a V");
    assert!((a.x1 - b.x0).abs() < 0.1 && a.height() > 0.4, "close at the foot: {a:?} {b:?}");
    let chain = bounds(&links.iter().map(|run| (*run).clone()).collect::<Vec<_>>());
    assert!(chain.y0 > a.y1 - 0.1 && chain.x0 < a.x0 + 0.1 && chain.x1 > b.x1 - 0.1, "across the top: {chain:?}");
}

#[test]
fn the_left_sole_is_hollow_on_its_inner_side_and_the_right_one_is_its_mirror_image() {
    let left = picture(&marker("men-s-left"));
    let right = picture(&marker("men-s-right"));
    let (depth, side) = hollow(largest(&left));
    assert!(depth > 0.03 && side > 0.0, "the left print's inner side is the right one: {depth} {side}");
    assert!(mirrors(&points(&left), &points(&right)), "one path, mirrored");
    assert!(!mirrors(&points(&left), &points(&left)), "a left print is not its own mirror image");
}

#[test]
fn a_womans_print_is_a_narrow_sole_and_a_small_round_heel_apart_from_it() {
    let man = bounds(&[largest(&picture(&marker("men-s-left"))).clone()]);
    for name in ["women-s-left", "women-s-right"] {
        let all = picture(&marker(name));
        assert_eq!(all.len(), 2, "{name}");
        let sole = largest(&all).bounding_box();
        let heel = all.iter().map(|run| run.bounding_box()).min_by(|a, b| a.area().total_cmp(&b.area())).unwrap();
        assert!(sole.width() < man.width() && sole.y0 - heel.y1 > 0.05, "{name}: {sole:?} {heel:?}");
        assert!((heel.width() - heel.height()).abs() < NEAR && heel.width() < 0.12, "{name}: a small round heel: {heel:?}");
    }
    let left = points(&picture(&marker("women-s-left")));
    assert!(mirrors(&left, &points(&picture(&marker("women-s-right")))) && !mirrors(&left, &left));
}

#[test]
fn a_pair_of_tracks_is_a_left_and_a_right_print_one_ahead_of_the_other() {
    for (name, runs_of_one) in [("men-s-tracks", 2), ("women-s-tracks", 2)] {
        let mut all = picture(&marker(name));
        assert_eq!(all.len(), 2 * runs_of_one, "{name}");
        all.sort_by(|a, b| a.bounding_box().center().x.total_cmp(&b.bounding_box().center().x));
        let (left, right) = all.split_at(runs_of_one);
        let (l, r) = (bounds(left), bounds(right));
        assert!(l.x1 < r.x0 && r.y0 - l.y0 > 0.08 && r.y1 - l.y1 > 0.08, "{name}: the right one ahead: {l:?} {r:?}");
        assert!((l.width() - r.width()).abs() < NEAR && (l.height() - r.height()).abs() < NEAR, "{name}: one path: {l:?} {r:?}");
    }
}

#[test]
fn the_pistol_clip_is_a_leaning_magazine_with_a_foot_plate_and_two_rounds_at_its_top() {
    let all = picture(&marker("pistol-clip"));
    assert_eq!(all.len(), 4);
    let magazine = all.iter().find(|run| run.bounding_box().height() > 0.3).unwrap();
    let corners = points(std::slice::from_ref(magazine));
    let lean = corners.iter().filter(|p| p.y > 0.5).map(|p| p.x).fold(f64::INFINITY, f64::min)
        - corners.iter().filter(|p| p.y < 0.25).map(|p| p.x).fold(f64::INFINITY, f64::min);
    assert!(lean > 0.08, "it leans: {lean}");
    assert_eq!(curved(&all).len(), 2, "two rounds");
    let plate = all.iter().map(|run| run.bounding_box()).min_by(|a, b| a.y0.total_cmp(&b.y0)).unwrap();
    assert!(plate.height() < 0.1 && plate.width() > magazine.bounding_box().width() * 0.6, "{plate:?}");
}

#[test]
fn the_revolver_is_a_barrel_a_round_drum_and_a_curved_grip() {
    let all = picture(&marker("revolver"));
    let drum = all.iter().find(|run| is_ring(run)).unwrap().bounding_box();
    let barrel = all.iter().map(|run| run.bounding_box()).max_by(|a, b| a.x1.total_cmp(&b.x1)).unwrap();
    assert!(drum.y1 > barrel.y1 + 0.02 && drum.y0 < barrel.y0 - 0.1, "it bulges above and below: {drum:?} {barrel:?}");
    assert!(curved(&all).iter().any(|run| run.bounding_box().x0 < drum.x0 && run.bounding_box().y0 < 0.2), "a grip curving down");
}

#[test]
fn the_long_guns_differ_by_their_barrels_and_the_sawed_off_one_is_half_as_long() {
    let shotgun = picture(&marker("shotgun"));
    let sawed = picture(&marker("sawed-off-shotgun"));
    let rifle = picture(&marker("rifle"));
    let (long, short) = (bounds(&shotgun).width(), bounds(&sawed).width());
    assert!((short - long / 2.0).abs() < 2.0 * NEAR, "{short} is half of {long}");
    // Two barrels under each other: two level runs that reach the muzzle, one above the other.
    let barrels = |all: &[BezPath]| all.iter().filter(|run| run.bounding_box().height() < 0.1 && run.bounding_box().x1 > 0.69).count();
    assert_eq!((barrels(&shotgun), barrels(&sawed), barrels(&rifle)), (2, 2, 1));
    // A pump under the barrels, and a scope on top of the rifle.
    assert!(has_box(&shotgun, 0.55, 0.3, 0.76, 0.405), "the pump");
    assert!(bounds(&rifle).y1 > 0.66, "the scope stands over the barrel");
}

/// The places of the outline of a limb.
fn outline(master: &str) -> Vec<Point> {
    let shape = Dropped::new(STENCIL, master);
    points(&shape.lines())
}

/// The lowest place of the outline between `from` and `to` along the box.
fn lowest(all: &[Point], from: f64, to: f64) -> f64 {
    all.iter().filter(|p| (from..=to).contains(&p.x)).map(|p| p.y).fold(f64::INFINITY, f64::min)
}

#[test]
fn the_arm_bends_a_little_at_the_elbow_and_ends_in_a_hand() {
    let arm = outline("arm");
    let elbow = lowest(&arm, 0.45, 0.55);
    assert!(elbow < lowest(&arm, 0.0, 0.1) - 0.15 && elbow < lowest(&arm, 0.75, 0.85) - 0.15, "bent");
    // The hand reaches past the narrow wrist: the thumb stands out above the forearm.
    let top = |from: f64, to: f64| arm.iter().filter(|p| (from..=to).contains(&p.x)).map(|p| p.y).fold(0.0, f64::max);
    assert!(top(0.82, 0.86) > top(0.78, 0.81) + 0.15, "a thumb");
}

#[test]
fn the_leg_is_a_thigh_a_lower_leg_and_a_foot_turned_out() {
    let leg = outline("leg");
    assert!(lowest(&leg, 0.0, 0.1) < 0.05, "the thick thigh fills the box");
    assert!(lowest(&leg, 0.45, 0.55) > 0.3, "the knee is drawn in");
    assert!(lowest(&leg, 0.88, 1.0) < 0.05, "the foot turns down at the end");
    assert!(lowest(&leg, 0.8, 0.87) > 0.35, "a narrow ankle before it");
}

/// The places on the page of what the shape draws within its own box: the measuring line's far end is left out.
fn in_the_box(shape: &Dropped) -> Vec<Point> {
    let (pin, half) = (Point::new(shape.cell("PinX"), shape.cell("PinY")), shape.cell("Width") / 2.0 + NEAR);
    shape.on_page().into_iter().filter(|p| (p.x - pin.x).abs() <= half && (p.y - pin.y).abs() <= half).collect()
}

#[test]
fn flip_horizontal_turns_a_markers_picture_and_leaves_its_words() {
    let mut left = marker("women-s-left");
    let block = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtAngle"].map(|name| left.cell(name));
    let pin = left.cell("PinX");
    let before = in_the_box(&left);
    left.run("shape.run_action", json!({"page": 1, "row": "FlipHorizontal"}));
    assert_mirrored(&before, &in_the_box(&left), pin, true, &left.name);
    // The words' block stays where it was, so the words stay upright and in place.
    assert_eq!(["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtAngle"].map(|name| left.cell(name)), block);
    // What turns is a picture that shows it: the print is not its own mirror image.
    let drawn = points(&picture(&left));
    assert!(!mirrors(&drawn, &drawn), "a picture that shows the turn");
}

#[test]
fn a_redrawn_marker_tied_to_a_reference_point_still_measures() {
    let mut s = crate::blank_session();
    crate::run(&mut s, "file.new", json!({"units": "us"}));
    let id = crate::run(&mut s, "shape.drop", json!({"master": "crime-scene-evidence.pistol-clip", "page": 1, "x": 2.0, "y": 2.0}))["id"].clone();
    crate::run(&mut s, "shape.drop", json!({"master": "crime-scene-evidence.reference-point", "page": 1, "x": 6.0, "y": 5.0}));
    crate::run(&mut s, "shape.move_control", json!({"id": id, "page": 1, "row": "Row_1", "x": 6.0, "y": 5.0}));
    let id = u32::try_from(id.as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let distance = Resolver::new(doc)
        .resolve(&at, &CellAddr::in_row("Property", None, RowKey::name("Distance"), "Value"))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap();
    assert!((distance - 5.0).abs() < 0.001, "{distance}");
}
