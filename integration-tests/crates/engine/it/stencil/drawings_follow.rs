//! **The drawn masters of arrows, flowcharts, business, notation and software follow their handles, data and menus**, their words stand clear of their lines, and their size,
//! points, data, menus, handles and words are those `same_look/facts.tsv` holds. Every place is read from a real drop, in the shape's own frame, in inches.

mod figure;

use std::collections::BTreeSet;

use diacraft_doc::{Member, Resolver};
use diacraft_engine::stencil::builtin_stencil;
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::same_look::{AlikeList, FactLines, check_stencil};
use crate::run;
use crate::support::native_common::Dir;
use figure::*;

/// How far a place may be out, in inches.
const NEAR: f64 = 0.004;

/// The masters these drawings are of.
const MINE: [&str; 28] = [
    "annotations.reference-callout-1",
    "arrows.circular",
    "arrows.flexible",
    "arrows.quad-block",
    "audit.divided-event",
    "charting.graph-scale",
    "com-ole.com-object",
    "com-ole.interface",
    "connectors.single-arrowhead",
    "cycle.6-step-arrow-circle",
    "dimensioning-engineering.ordinate-multi-horizontal",
    "dimensioning-engineering.ordinate-multi-vertical",
    "drawing-tools.right-triangle-angle-hypotenuse",
    "drawing-tools.sector-numeric",
    "enterprise-application.laptops",
    "enterprise-application.workstations",
    "house-of-quality.complete",
    "house-of-quality.rows-and-columns",
    "marketing.divided-3-d-box",
    "marketing.position-map",
    "memory-objects.range-label",
    "process-steps.bending-arrow",
    "tqm.effect",
    "tqm.multi-in-out-decision",
    "uml-component.required-interface",
    "uml-deployment.required-interface",
    "uml-sequence.actor-lifeline",
    "uml-sequence.lifeline",
];

/// The words of a line that the approved drawing sets clear of it: its stencil, its master, and the side of the line in the shape's own frame: `1.0` over it, `-1.0` under it,
/// `0.0` on the middle of the mark its figure stands about.
const WORDED: [(&str, &str, f64); 7] = [
    ("annotations", "annotations.reference-callout-1", 0.0),
    ("charting", "charting.graph-scale", -1.0),
    ("dimensioning-engineering", "dimensioning-engineering.ordinate-multi-horizontal", 1.0),
    ("dimensioning-engineering", "dimensioning-engineering.ordinate-multi-vertical", 1.0),
    ("drawing-tools", "drawing-tools.right-triangle-angle-hypotenuse", 1.0),
    ("drawing-tools", "drawing-tools.sector-numeric", 1.0),
    ("memory-objects", "memory-objects.range-label", 1.0),
];

/// The masters drawn anew that have handles, and the handles that move their figure. The other handles of these masters moved nothing in 0.3.0 either: those of Pie Arc and of the Partial
/// layers, and the first and the last of the 3-D axis.
const HANDLED: [(&str, &str, &[&str]); 5] = [
    ("arrows", "arrows.block", &["Row_1"]),
    ("process-steps", "process-steps.bending-arrow", &["Row_1", "Row_2", "Row_3"]),
    ("process-steps", "process-steps.bending-chevron", &["Row_1", "Row_2"]),
    ("charting", "charting.3-d-axis", &["Row_2", "Row_3", "Row_4"]),
    ("drawing-tools", "drawing-tools.circle-tangent", &["Row_1"]),
];

fn box_of(s: &diacraft_engine::Session, id: u32) -> (f64, f64) {
    (number(s, id, "Width"), number(s, id, "Height"))
}

fn dropped(stencil: &str, master: &str) -> (diacraft_engine::Session, u32) {
    let mut s = drawing();
    let id = drop_at(&mut s, stencil, master);
    (s, id)
}

/// Asserts that a run of the figure turns at each of `places`, shares of a box `(w, h)`.
fn turns_at_shares(s: &diacraft_engine::Session, id: u32, places: &[(f64, f64)], what: &str) {
    let (w, h) = box_of(s, id);
    let found = figure(s, id);
    for (x, y) in places {
        assert!(turns_at(&found, x * w, y * h, NEAR), "{what}: nothing turns at {x} of the width, {y} of the height");
    }
}

#[test]
fn the_circular_arrow_keeps_its_head_on_its_band_as_its_handles_move() {
    let (mut s, id) = dropped("arrows", "arrows.circular");
    let (w, h) = box_of(&s, id);
    turns_at_shares(&s, id, &[(0.965, 0.18), (0.665, 0.016), (0.2, 0.46)], "on drop");
    // The third handle turns the head's base round the ring.
    handle_to(&mut s, id, 3, 0.75 * w, 0.8 * h);
    let turn = (0.34_f64).atan2(0.27) - (0.04_f64).atan2(0.27) - 30.0_f64.to_radians();
    turns_at_shares(
        &s,
        id,
        &[(0.48 + 0.56 * turn.cos(), 0.46 + 0.56 * turn.sin()), (0.48 + 0.47 * turn.cos(), 0.46 + 0.47 * turn.sin())],
        "head start",
    );
    // The first handle takes the head's point with it.
    handle_to(&mut s, id, 1, 0.9 * w, 0.2 * h);
    turns_at_shares(&s, id, &[(0.665 + 0.15, 0.016 - 0.05)], "head end");
    // The second makes the band wider inward.
    handle_to(&mut s, id, 2, 0.1 * w, 0.5 * h);
    turns_at_shares(&s, id, &[(0.48 - 0.23, 0.46)], "width");
}

#[test]
fn the_quad_arrow_block_has_broad_arrows_and_a_middle_square_its_handles_size() {
    let (s, id) = dropped("arrows", "arrows.quad-block");
    turns_at_shares(&s, id, &[(0.5, 0.994), (0.7, 0.795), (0.605, 0.605), (0.994, 0.5), (0.006, 0.5)], "on drop");
    let (mut s, id) = dropped("arrows", "arrows.quad-block");
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 1, 0.25 * w, 0.75 * h);
    turns_at_shares(&s, id, &[(0.5 + 0.283, 0.712), (0.5 - 0.283, 0.712)], "a wider, longer head");
    let (mut s, id) = dropped("arrows", "arrows.quad-block");
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 2, 0.2 * w, 0.417 * h);
    turns_at_shares(&s, id, &[(0.5 + 0.172, 0.5 + 0.172), (0.5 - 0.172, 0.5 - 0.172)], "wider arms, the square as wide");
    let (mut s, id) = dropped("arrows", "arrows.quad-block");
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 3, 0.85 * w, 0.733 * h);
    turns_at_shares(&s, id, &[(0.5 + 0.222, 0.5 + 0.222), (0.5 - 0.222, 0.5 - 0.222)], "a larger square");
}

#[test]
fn the_divider_of_a_divided_event_ends_on_the_sides_wherever_its_handle_stands() {
    let (mut s, id) = dropped("audit", "audit.divided-event");
    let (_, h) = box_of(&s, id);
    for share in [0.25, 0.9] {
        handle_to(&mut s, id, 1, 0.0, share * h);
        let left = 0.3 * (share - 0.5_f64).abs();
        turns_at_shares(&s, id, &[(left, share), (1.0 - left, share)], "the divider's ends");
    }
}

#[test]
fn the_bending_arrow_turns_twice_and_its_handles_shape_its_head_body_and_notch() {
    let (mut s, id) = dropped("process-steps", "process-steps.bending-arrow");
    turns_at_shares(
        &s,
        id,
        &[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.119, 0.907),
            (0.238, 1.0),
            (0.238, 0.294),
            (0.714, 0.294),
            (0.714, 0.901),
            (0.667, 0.901),
            (0.833, 1.0),
            (1.0, 0.901),
            (0.952, 0.901),
            (0.952, 0.0),
        ],
        "on drop",
    );
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 1, 0.6 * w, 0.95 * h);
    turns_at_shares(&s, id, &[(0.714, 0.95), (0.6, 0.95), (1.0, 0.95), (0.952, 0.95)], "the head's base moves with the first handle");
    let (mut s, id) = dropped("process-steps", "process-steps.bending-arrow");
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 2, 0.714 * w, 0.4 * h);
    let thick = 0.238 + (0.4 * h - 0.294 * h) / w;
    turns_at_shares(&s, id, &[(thick, 0.4), (0.714, 0.4), (0.714, 0.901), (0.714 + thick, 0.901), (0.714 + thick, 0.0)], "a wider body");
    let (mut s, id) = dropped("process-steps", "process-steps.bending-arrow");
    let (w, h) = box_of(&s, id);
    handle_to(&mut s, id, 3, 0.219 * w, 0.85 * h);
    turns_at_shares(&s, id, &[(0.219, 0.85)], "the notch moves with the third handle");
}

/// The places of the figure of the shape `id`, in the order they are drawn.
fn places_of(s: &diacraft_engine::Session, id: u32) -> Vec<Point> {
    figure(s, id).into_iter().flat_map(|stroke| stroke.points).collect()
}

#[test]
fn every_handle_that_acts_on_a_redrawn_figure_moves_what_is_drawn() {
    let mut dead = Vec::new();
    for (stencil, master, rows) in HANDLED {
        for row in rows {
            let (mut s, id) = dropped(stencil, master);
            let before = places_of(&s, id);
            run(&mut s, "shape.move_control", json!({"id": id, "row": row, "dx": 0.1, "dy": 0.07}));
            let after = places_of(&s, id);
            if before.len() == after.len() && before.iter().zip(&after).all(|(a, b)| a.distance(*b) < NEAR) {
                dead.push(format!("{master} {row}: nothing that is drawn moves"));
            }
        }
    }
    assert!(dead.is_empty(), "{}", dead.join("\n"));
}

#[test]
fn the_notch_handle_of_the_bending_chevron_deepens_its_notch_and_its_point() {
    let (mut s, id) = dropped("process-steps", "process-steps.bending-chevron");
    let (w, _) = box_of(&s, id);
    run(&mut s, "shape.move_control", json!({"id": id, "row": "Row_2", "dx": 0.47, "dy": 0.0}));
    let deep = 0.088 + 0.47 / w;
    turns_at_shares(&s, id, &[(deep, 0.0), (0.0, 0.165), (deep, 0.33), (0.592, 0.33), (0.592, 0.67), (deep, 0.835)], "a deeper notch and point");
}

#[test]
fn the_association_line_of_brainstorming_has_a_filled_arrowhead_at_both_ends() {
    let (s, id) = dropped("brainstorming", "brainstorming.association-line");
    let ends = [number(&s, id, "BeginArrow"), number(&s, id, "EndArrow")];
    assert!(ends.iter().all(|end| (end - 13.0).abs() < 0.5), "the arrowheads of the two ends: {ends:?}");
}

/// The upright run at the middle of the shape `id`: the highest place it reaches.
fn stem_top(s: &diacraft_engine::Session, id: u32) -> f64 {
    let (w, _) = box_of(s, id);
    figure(s, id)
        .iter()
        .filter(|stroke| stroke.lined && stroke.points.iter().all(|p| (p.x - w * 0.5).abs() < NEAR))
        .flat_map(|stroke| stroke.points.iter().map(|p| p.y))
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn a_required_interfaces_stem_meets_its_socket_and_a_provided_ones_its_ball() {
    for (stencil, required, provided) in [
        ("uml-component", "uml-component.required-interface", "uml-component.provided-interface"),
        ("uml-deployment", "uml-deployment.required-interface", "uml-deployment.provided-interface"),
    ] {
        for (master, under) in [(required, 0.5), (provided, 1.0)] {
            let (s, id) = dropped(stencil, master);
            let (w, h) = box_of(&s, id);
            let top = stem_top(&s, id);
            assert!((top - (h - under * w)).abs() < NEAR, "{master}: the stem ends at {top}, the head begins at {}", h - under * w);
        }
    }
}

#[test]
fn the_flexible_arrows_three_states_each_draw_and_its_handles_shape_it() {
    let (mut s, id) = dropped("arrows", "arrows.flexible");
    let (w, _) = box_of(&s, id);
    // The notch of "with Tail", the drop: inside a twentieth of the box of the straight edge.
    let notch = (0.029 + 0.7 * 0.035, 0.014 + 0.7 * 0.035);
    assert!(turns_at(&figure(&s, id), notch.0, notch.1, NEAR), "the drop has its notch");
    pick(&mut s, id, "Single Headed without Tail");
    let found = figure(&s, id);
    assert!(!turns_at(&found, notch.0, notch.1, NEAR), "without Tail has no notch");
    for (x, y) in [(0.051, -0.027), (0.007, 0.055), (w - 0.233, -0.160), (w - 0.0065, 0.0)] {
        assert!(turns_at(&found, x, y, NEAR), "without Tail: nothing turns at ({x}, {y})");
    }
    pick(&mut s, id, "Double Headed");
    let found = figure(&s, id);
    for (x, y) in [(0.0065, 0.0), (w - 0.0065, 0.0), (0.233, -0.160), (w - 0.233, -0.160)] {
        assert!(turns_at(&found, x, y, NEAR), "Double Headed: nothing turns at ({x}, {y})");
    }
    pick(&mut s, id, "Single Headed without Tail");
    let (x1, y1) = (number(&s, id, "Controls.Row_1"), number(&s, id, "Controls.Row_1.Y"));
    handle_to(&mut s, id, 1, x1 + 0.1, y1 + 0.05);
    assert!(turns_at(&figure(&s, id), w - 0.333, -0.21, NEAR), "the first handle: a longer, wider head");
    let (x2, y2) = (number(&s, id, "Controls.Row_2"), number(&s, id, "Controls.Row_2.Y"));
    handle_to(&mut s, id, 2, x2, y2 + 0.05);
    assert!(turns_at(&figure(&s, id), w - 0.333, -0.118, NEAR), "the second handle: a thicker body");
    let (x3, y3) = (number(&s, id, "Controls.Row_3"), number(&s, id, "Controls.Row_3.Y"));
    handle_to(&mut s, id, 3, x3, y3 + 0.05);
    assert!(turns_at(&figure(&s, id), 0.051, -0.127, NEAR), "the third handle: a wider tail");
}

#[test]
fn the_words_of_a_drawn_line_stand_level_and_clear_of_it() {
    let mut wrong = Vec::new();
    for (stencil, master, side) in WORDED {
        let (s, id) = dropped(stencil, master);
        let shape = at(&s, id);
        let corners = block(&s, &shape);
        let (width, height) = ((corners[1] - corners[0]).hypot(), (corners[3] - corners[0]).hypot());
        if width < 0.01 || height < 0.01 {
            wrong.push(format!("{master}: a block {width} by {height} holds no words"));
            continue;
        }
        // The numbers of the upright set of ordinates are turned with its line and read from below (S-R10); all other words are level.
        let turned = if master == "dimensioning-engineering.ordinate-multi-vertical" { QUARTER } else { 0.0 };
        let level = number_of(&s, &shape, "Angle") + number_of(&s, &shape, "TxtAngle") - turned;
        if level.abs() > 1e-6 && (level.abs() - 4.0 * QUARTER).abs() > 1e-6 {
            wrong.push(format!("{master}: the words lean by {level}"));
        }
        // The divider of the callout crosses the middle of the bubble, between the two values.
        if side != 0.0 && crosses(&figure(&s, id), corners, 0.005) {
            wrong.push(format!("{master}: a line passes through the words"));
        }
        let centre = corners.iter().fold(Point::ZERO, |a, p| Point::new(a.x + p.x / 4.0, a.y + p.y / 4.0));
        // The upright line of a range label or a graph scale lies along the shape's own x; the line through a shape of no height is at 0, and that of a range label at half.
        let line = if master == "memory-objects.range-label" { number(&s, id, "Height") * 0.5 } else { 0.0 };
        let off = centre.y - line;
        let lies = if side == 0.0 { centre.to_vec2().hypot() < NEAR } else { off * side > 0.0 };
        if !lies {
            wrong.push(format!("{master}: the words stand at ({:.3}, {:.3})", centre.x, centre.y));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_values_of_a_reference_callout_stand_one_over_the_divider_and_one_under_it() {
    let (s, id) = dropped("annotations", "annotations.reference-callout-1");
    let radius = number(&s, id, "Controls.Row_1").abs();
    // A run of its own across the circle: the circle turns at both sides too, so its corners prove nothing.
    let level = figure(&s, id).iter().any(|stroke| {
        let (left, right) = stroke.points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p.x), b.max(p.x)));
        stroke.points.iter().all(|p| p.y.abs() < NEAR) && (left + radius).abs() < NEAR && (right - radius).abs() < NEAR
    });
    assert!(level, "the divider runs level across the circle, {radius} to each side");
}

#[test]
fn a_further_leader_of_the_ordinates_shows_past_the_end_and_is_as_high_as_the_values() {
    let master = "dimensioning-engineering.ordinate-multi-horizontal";
    let (mut s, id) = dropped("dimensioning-engineering", master);
    let (w, _) = box_of(&s, id);
    let (x1, values) = (number(&s, id, "Controls.Row_1"), number(&s, id, "Controls.Row_4.Y"));
    assert!(!corners_at(&s, id, x1).is_finite(), "no leader at the middle, where the handle is after the drop");
    assert!(turns_at(&figure(&s, id), w, values, NEAR), "the end's leader is as high as the values");
    handle_to(&mut s, id, 1, 1.5 * w, 0.0);
    assert!((corners_at(&s, id, 1.5 * w) - values).abs() < NEAR, "and so is the one of a handle past the end");
    assert!(turns_at(&figure(&s, id), w, values, NEAR), "which leaves the end's as it was");
}

/// The highest corner of the figure at the place `x` of the shape `id`.
fn corners_at(s: &diacraft_engine::Session, id: u32, x: f64) -> f64 {
    figure(s, id).iter().flat_map(|stroke| stroke.corners.iter()).filter(|p| (p.x - x).abs() < NEAR).map(|p| p.y).fold(f64::NEG_INFINITY, f64::max)
}

/// The pieces of the stem of a lifeline: the upright runs at the middle below the head.
fn stem_pieces(s: &diacraft_engine::Session, id: u32) -> Vec<(f64, f64)> {
    let middle = number(s, id, "Width") * 0.5;
    figure(s, id)
        .iter()
        .filter(|stroke| stroke.lined && stroke.points.iter().all(|p| (p.x - middle).abs() < NEAR && p.y < NEAR))
        .map(|stroke| stroke.points.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| (low.min(p.y), high.max(p.y))))
        .filter(|(low, high)| high - low > 0.01)
        .collect()
}

#[test]
fn a_lifelines_stem_is_dashed_at_every_length() {
    for master in ["uml-sequence.lifeline", "uml-sequence.actor-lifeline"] {
        let (mut s, id) = dropped("uml-sequence", master);
        for foot in [number(&s, id, "Controls.Row_1.Y"), -6.0] {
            set(&mut s, id, "Controls.Row_1.Y", &format!("{foot} in"));
            let pieces = stem_pieces(&s, id);
            let covered: f64 = pieces.iter().map(|(low, high)| high - low).sum();
            let low = pieces.iter().map(|piece| piece.0).fold(0.0, f64::min);
            assert!(pieces.len() >= 10, "{master} at {foot}: {} pieces", pieces.len());
            assert!((low - foot).abs() < 0.2, "{master}: the stem reaches {low}, not {foot}");
            let share = covered / -low;
            assert!((0.55..0.8).contains(&share), "{master} at {foot}: the dashes cover {share} of the stem");
        }
    }
}

/// The places of the middles of the open arrowheads of the shape `id`.
fn heads(s: &diacraft_engine::Session, id: u32) -> Vec<f64> {
    figure(s, id).iter().filter(|stroke| stroke.lined && !stroke.filled && stroke.corners.len() == 4).map(|stroke| stroke.corners[1].x).collect()
}

#[test]
fn a_single_arrowhead_drops_with_one_head_and_its_three_menu_rows_still_work() {
    let (mut s, id) = dropped("connectors", "connectors.single-arrowhead");
    let (w, _) = box_of(&s, id);
    let near = |found: Vec<f64>, want: &[f64], what: &str| {
        assert_eq!(found.len(), want.len(), "{what}: {found:?}");
        assert!(found.iter().zip(want).all(|(x, y)| (x - y).abs() < NEAR), "{what}: {found:?}, not {want:?}");
    };
    near(heads(&s, id), &[w], "on drop");
    assert!(ticked(&mut s, id, "Points Right") && !ticked(&mut s, id, "Both Directions"), "the drop ticks Points Right");
    pick(&mut s, id, "Points Left");
    near(heads(&s, id), &[0.0], "Points Left");
    pick(&mut s, id, "Both Directions");
    near(heads(&s, id), &[0.0, w], "Both Directions");
}

#[test]
fn an_effect_line_has_a_head_at_its_end_as_long_as_its_drawings() {
    let (s, id) = dropped("tqm", "tqm.effect");
    // The head is the line's own end, so a person may change it: a filled triangle of the largest class, which is half an inch long.
    assert_eq!((number(&s, id, "EndArrow"), number(&s, id, "EndArrowSize")), (4.0, 6.0));
    assert_eq!(number(&s, id, "BeginArrow"), 0.0);
}

#[test]
fn a_divided_box_shows_its_divider_over_its_front_and_side_with_the_words_over_it() {
    let (s, id) = dropped("marketing", "marketing.divided-3-d-box");
    let (w, h) = box_of(&s, id);
    let found = figure(&s, id);
    let front = found.iter().position(|stroke| {
        stroke.filled && turns_at(std::slice::from_ref(stroke), 0.88 * w, 0.88 * h, NEAR) && turns_at(std::slice::from_ref(stroke), 0.0, 0.0, NEAR)
    });
    let divider = found.iter().position(|stroke| {
        stroke.lined
            && !stroke.filled
            && turns_at(std::slice::from_ref(stroke), 0.0, 0.44 * h, NEAR)
            && turns_at(std::slice::from_ref(stroke), 0.88 * w, 0.44 * h, NEAR)
    });
    assert!(divider.is_some_and(|at| front.is_some_and(|front| at > front)), "the divider is drawn over the front: {front:?}, {divider:?}");
    assert!(turns_at(&found, w, 0.56 * h, NEAR), "it goes on over the side");
    let shape = at(&s, id);
    let members = Resolver::new(s.document().unwrap()).effective_members(&shape).unwrap();
    let Some(Member::Local(front) | Member::Omitted(front)) = members.into_iter().last() else { panic!("the words' member") };
    let corners = block(&s, &front);
    let lower = corners.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    assert!(lower >= number_of(&s, &front, "Height") * 0.5 - NEAR, "the words stand over the divider: {lower}");
}

/// The figure of the shape `id` in shares of its box.
fn in_shares(s: &diacraft_engine::Session, id: u32) -> Vec<Stroke> {
    let (w, h) = box_of(s, id);
    let share = |points: Vec<Point>| points.into_iter().map(|p| Point::new(p.x / w, p.y / h)).collect::<Vec<_>>();
    figure(s, id).into_iter().map(|stroke| Stroke { points: share(stroke.points), corners: share(stroke.corners), ..stroke }).collect()
}

/// Makes the shape `id` twice as wide and half as high.
fn twice_as_wide_and_half_as_high(s: &mut diacraft_engine::Session, id: u32) {
    let (w, h) = box_of(s, id);
    set(s, id, "Width", &format!("{} in", w * 2.0));
    set(s, id, "Height", &format!("{} in", h * 0.5));
}

#[test]
fn a_figure_of_formulas_is_whole_twice_as_wide_and_half_as_high() {
    let kept_in_shares = [
        ("arrows", "arrows.circular"),
        ("arrows", "arrows.quad-block"),
        ("process-steps", "process-steps.bending-arrow"),
        ("marketing", "marketing.divided-3-d-box"),
    ];
    for (stencil, master) in kept_in_shares {
        let (mut s, id) = dropped(stencil, master);
        let before = in_shares(&s, id);
        twice_as_wide_and_half_as_high(&mut s, id);
        let after = in_shares(&s, id);
        assert!(!before.is_empty() && covered(&before, &after, 0.004) && covered(&after, &before, 0.004), "{master}: the figure is another one");
    }
    // The divider keeps to its handle and ends on the hexagon's sides.
    let (mut s, id) = dropped("audit", "audit.divided-event");
    twice_as_wide_and_half_as_high(&mut s, id);
    let (_, h) = box_of(&s, id);
    let share = number(&s, id, "Controls.Row_1.Y") / h;
    let left = 0.3 * (share - 0.5_f64).abs();
    turns_at_shares(&s, id, &[(left, share), (1.0 - left, share)], "the divider's ends");
    // The stem still meets the socket.
    let (mut s, id) = dropped("uml-component", "uml-component.required-interface");
    twice_as_wide_and_half_as_high(&mut s, id);
    let (w, h) = box_of(&s, id);
    assert!((stem_top(&s, id) - (h - 0.5 * w)).abs() < NEAR, "the stem ends at {}", stem_top(&s, id));
}

/// Every place of the figure of `a` lies within `near` of a line of `b`: an arc is cut into other pieces at another size, so the places are held against lines and not against places.
fn covered(a: &[Stroke], b: &[Stroke], near: f64) -> bool {
    let pieces: Vec<(Point, Point)> = b
        .iter()
        .flat_map(|stroke| stroke.points.windows(2).filter_map(|pair| if let [from, to] = pair { Some((*from, *to)) } else { None }))
        .collect();
    let off = |p: Point, (from, to): (Point, Point)| {
        let along = to - from;
        let share = if along.hypot2() > 0.0 { ((p - from).dot(along) / along.hypot2()).clamp(0.0, 1.0) } else { 0.0 };
        p.distance(from + along * share)
    };
    a.iter().flat_map(|stroke| stroke.points.iter()).all(|p| pieces.iter().any(|piece| off(*p, *piece) <= near))
}

#[test]
fn a_drawn_master_of_each_kind_keeps_its_figure_through_vsdx_and_odg_and_back() {
    let kinds = [
        ("arrows", "arrows.quad-block"),
        ("arrows", "arrows.flexible"),
        ("cycle", "cycle.6-step-arrow-circle"),
        ("enterprise-application", "enterprise-application.laptops"),
        ("uml-sequence", "uml-sequence.lifeline"),
        ("annotations", "annotations.reference-callout-1"),
    ];
    let dir = Dir::new();
    for (at, (stencil, master)) in kinds.into_iter().enumerate() {
        let (mut s, _) = dropped(stencil, master);
        let before = figure_on_the_page(&s);
        for ext in ["vsdx", "odg"] {
            let path = dir.path(&format!("kind-{at}.{ext}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut opened = diacraft_engine::Session::isolated();
            run(&mut opened, "file.open", json!({"path": path}));
            let after = figure_on_the_page(&opened);
            assert!(covered(&before, &after, 0.02) && covered(&after, &before, 0.02), "{master} through .{ext}");
        }
    }
}

#[test]
fn the_masters_of_these_drawings_keep_size_points_data_menus_handles_and_words() {
    let facts: FactLines = include_str!("same_look/facts.tsv")
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let (stencil, master) = (columns.next()?, columns.next()?);
            MINE.contains(&master).then(|| ((stencil.to_owned(), master.to_owned()), line.to_owned()))
        })
        .collect();
    assert_eq!(facts.len(), MINE.len(), "each master has its line");
    let list = AlikeList::parse(include_str!("same_look/alike.tsv"));
    let stencils: BTreeSet<&str> = facts.keys().map(|(stencil, _)| stencil.as_str()).collect();
    let wrong: Vec<String> = stencils
        .into_iter()
        .flat_map(|id| check_stencil(builtin_stencil(id).unwrap(), &list, &facts))
        .filter(|finding| MINE.iter().any(|master| finding.contains(master)))
        .collect();
    assert!(wrong.is_empty(), "{} findings:\n{}", wrong.len(), wrong.join("\n"));
}
